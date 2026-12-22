//! Plataforma usada pelos mouses VXE/ATK. Relatório 0x08 de 17 bytes; a soma de todos vale 0x55.
//! Mapa de memória conferido com dkbednarczyk/madr (Apache-2.0).
use crate::{Driver, HidIo, HidOpener, help, param_u64, pick, rate_choices};
use chico_core::control::{Choice, Control, ControlType, DpiConfig, DpiStage, Rgb};
use chico_core::model::{Battery, HidIface};
use chico_core::{Error, Result, tr};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const READ: u8 = 0x08;
const WRITE: u8 = 0x07;
const STATUS: u8 = 0x04;

mod addr {
    pub const RATE: u8 = 0x00;
    pub const STAGES: u8 = 0x02;
    pub const ACTIVE: u8 = 0x04;
    pub const DPI: u8 = 0x0C;
    pub const COLOR: u8 = 0x2C;
    pub const DEBOUNCE: u8 = 0xA9;
    pub const MOTION_SYNC: u8 = 0xAB;
    pub const SLEEP: u8 = 0xAD;
    pub const SNAP: u8 = 0xAF;
    pub const RIPPLE: u8 = 0xB1;
    pub const SLEEP2: u8 = 0xB7;
    pub const SENSOR: u8 = 0xB9;
}

const RATES: [(u32, u8); 7] =
    [(125, 0x08), (250, 0x04), (500, 0x02), (1000, 0x01), (2000, 0x10), (4000, 0x20), (8000, 0x40)];

pub fn seal(mut m: [u8; 17]) -> [u8; 17] {
    let sum = m[..16].iter().fold(0u8, |a, b| a.wrapping_add(*b));
    m[16] = 0x55u8.wrapping_sub(sum);
    m
}

pub struct Compx {
    io: Box<dyn HidIo>,
    dpi_max: u16,
    rates: Vec<u32>,
}

impl Compx {
    pub fn open(p: &BTreeMap<String, Value>, ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Compx> {
        let i = pick(ifaces, "Compx", |i| i.interface == 1 && i.usage_page >= 0xFF00)
            .or_else(|_| pick(ifaces, "Compx", |i| i.interface == 1))?;
        let rates = p.get("rates").and_then(|r| serde_json::from_value(r.clone()).ok());
        Ok(Compx {
            io: opener.open(i)?,
            dpi_max: param_u64(p, "dpi_max").unwrap_or(26000).min(51200) as u16,
            rates: rates.unwrap_or_else(|| vec![125, 250, 500, 1000]),
        })
    }

    fn wait(&mut self, cmd: u8, address: Option<u8>) -> Result<[u8; 17]> {
        let end = Instant::now() + Duration::from_millis(400);
        let mut b = [0u8; 64];
        loop {
            let left = end.saturating_duration_since(Instant::now()).as_millis() as i32;
            if left <= 0 {
                return Err(Error::Timeout);
            }
            let n = self.io.read(&mut b, left)?;
            if n >= 17 && b[0] == 0x08 && b[1] == cmd && address.is_none_or(|a| b[4] == a) {
                return Ok(b[..17].try_into().unwrap());
            }
        }
    }

    fn read_mem(&mut self, a: u8, len: u8) -> Result<Vec<u8>> {
        let mut m = [0u8; 17];
        (m[0], m[1], m[4], m[5]) = (0x08, READ, a, len);
        self.io.write(&seal(m))?;
        let r = self.wait(READ, Some(a))?;
        Ok(r[6..6 + len as usize].to_vec())
    }

    fn write_mem(&mut self, a: u8, data: &[u8]) -> Result<()> {
        debug_assert!(data.len() <= 10);
        let mut m = [0u8; 17];
        (m[0], m[1], m[4], m[5]) = (0x08, WRITE, a, data.len() as u8);
        m[6..6 + data.len()].copy_from_slice(data);
        self.io.send_feature(&seal(m))?;
        // A confirmação é opcional em alguns firmwares; a conferência real é a releitura feita pelo motor.
        match self.wait(WRITE, Some(a)) {
            Ok(_) | Err(Error::Timeout) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Campo de um byte protegido por complemento. Recusa o valor se a proteção não bate.
    fn field(&mut self, a: u8) -> Result<u8> {
        let r = self.read_mem(a, 2)?;
        if r[0].wrapping_add(r[1]) != 0x55 {
            return Err(Error::unsupported(tr("este firmware não expõe o recurso no formato conhecido")));
        }
        Ok(r[0])
    }

    /// Só grava em um campo que já provou ter o formato esperado.
    fn set_field(&mut self, a: u8, v: u8) -> Result<()> {
        self.field(a)?;
        self.write_mem(a, &[v, 0x55u8.wrapping_sub(v)])
    }

    fn stage_count(&mut self) -> Result<u8> {
        let n = self.field(addr::STAGES)?;
        if !(1..=8).contains(&n) {
            return Err(Error::Device(tr("configuração de DPI ilegível").into()));
        }
        Ok(n)
    }

    fn read_dpi(&mut self) -> Result<DpiConfig> {
        let n = self.stage_count()?;
        let active = self.field(addr::ACTIVE)?.min(n - 1);
        let mut stages = vec![];
        for i in 0..n {
            let d = self.read_mem(addr::DPI + i * 4, 4)?;
            if d.iter().fold(0u8, |a, b| a.wrapping_add(*b)) != 0x55 {
                return Err(Error::Device(tr("configuração de DPI ilegível").into()));
            }
            let x = ((((d[2] >> 2) & 3) as u32) << 8 | d[0] as u32) * 50 + 50;
            let y = ((((d[2] >> 6) & 3) as u32) << 8 | d[1] as u32) * 50 + 50;
            let c = self.read_mem(addr::COLOR + i * 4, 4)?;
            stages.push(DpiStage { x: x as u16, y: y as u16, color: Some(Rgb(c[0], c[1], c[2])) });
        }
        Ok(DpiConfig { active, stages })
    }
}

pub fn encode_dpi(x: u16, y: u16) -> [u8; 4] {
    let (a, b) = (x / 50 - 1, y / 50 - 1);
    let hi = ((b >> 8) as u8) << 6 | ((a >> 8) as u8) << 2;
    let sum = (a as u8).wrapping_add(b as u8).wrapping_add(hi);
    [a as u8, b as u8, hi, 0x55u8.wrapping_sub(sum)]
}

impl Driver for Compx {
    fn family(&self) -> &'static str {
        "compx"
    }
    fn battery(&mut self) -> Result<Option<Battery>> {
        let mut m = [0u8; 17];
        (m[0], m[1]) = (0x08, STATUS);
        self.io.write(&seal(m))?;
        let r = self.wait(STATUS, None)?;
        if r[6] > 100 {
            return Err(Error::Device(tr("resposta corrompida do dispositivo").into()));
        }
        Ok(Some(Battery {
            percent: Some(r[6]),
            charging: r[7] == 1,
            millivolts: Some(u16::from_be_bytes([r[8], r[9]])),
            from_voltage: false,
        }))
    }
    fn controls(&mut self) -> Result<Vec<Control>> {
        let dpi = self.read_dpi()?;
        let n = dpi.stages.len() as u8;
        let ty = ControlType::DpiStages {
            min: 100,
            max: self.dpi_max,
            step: 50,
            max_stages: n,
            min_stages: n,
            xy: true,
            colors: true,
        };
        let mut out = vec![Control::new("dpi", "sensor", "DPI", help::DPI, ty, json!(dpi))];
        let code = self.field(addr::RATE)?;
        let v = RATES.iter().find(|r| r.1 == code).map(|r| json!(r.0)).unwrap_or(Value::Null);
        out.push(
            Control::new(
                "polling_rate",
                "sensor",
                tr("Taxa de resposta"),
                help::RATE,
                ControlType::Choice { options: rate_choices(&self.rates.clone()) },
                v,
            )
            .note(tr("Taxas acima de 1000 Hz dependem do receptor ou cabo compatível. O valor é conferido depois de aplicado.")),
        );
        if let Ok(v) = self.field(addr::SENSOR) {
            let options =
                vec![Choice::new(0, tr("Básico")), Choice::new(1, tr("Competitivo")), Choice::new(2, tr("Máximo"))];
            out.push(Control::new(
                "sensor_mode",
                "sensor",
                tr("Modo do sensor"),
                tr("Taxa interna de leitura do sensor. Modos altos rastreiam melhor e consomem mais bateria."),
                ControlType::Choice { options },
                json!(v),
            ));
        }
        if let Ok(v) = self.field(addr::DEBOUNCE) {
            let options = [0u8, 1, 2, 4, 8, 15, 20].iter().map(|m| Choice::new(*m, format!("{m} ms"))).collect();
            let ty = ControlType::Choice { options };
            out.push(Control::new("debounce", "buttons", tr("Tempo de debounce"), help::DEBOUNCE, ty, json!(v)));
        }
        for (id, a, label, h) in [
            ("motion_sync", addr::MOTION_SYNC, "Motion Sync", help::MOTION_SYNC),
            ("angle_snap", addr::SNAP, tr("Correção de ângulo"), help::SNAP),
            ("ripple", addr::RIPPLE, "Ripple Control", help::RIPPLE),
        ] {
            if let Ok(v @ 0..=1) = self.field(a) {
                out.push(Control::new(id, "sensor", label, h, ControlType::Toggle, json!(v == 1)).experimental());
            }
        }
        if let Ok(v) = self.field(addr::SLEEP) {
            let ty = ControlType::Range { min: 30, max: 900, step: 10, unit: "s".into() };
            out.push(Control::new("sleep", "power", tr("Suspensão"), help::SLEEP, ty, json!(v as u32 * 10)));
        }
        Ok(out)
    }
    fn set(&mut self, id: &str, v: &Value) -> Result<()> {
        let bit = || v.as_bool().unwrap_or(false) as u8;
        match id {
            "dpi" => {
                let c: DpiConfig = serde_json::from_value(v.clone())?;
                let old = self.read_dpi()?;
                for (i, s) in c.stages.iter().enumerate() {
                    let i8 = i as u8 * 4;
                    if old.stages.get(i).is_none_or(|o| (o.x, o.y) != (s.x, s.y)) {
                        self.write_mem(addr::DPI + i8, &encode_dpi(s.x, s.y))?;
                    }
                    if let Some(Rgb(r, g, b)) = s.color
                        && old.stages.get(i).and_then(|o| o.color) != s.color
                    {
                        let ck = 0x55u8.wrapping_sub(r).wrapping_sub(g).wrapping_sub(b);
                        self.write_mem(addr::COLOR + i8, &[r, g, b, ck])?;
                    }
                }
                self.set_field(addr::ACTIVE, c.active)
            }
            "polling_rate" => {
                let hz = v.as_u64().unwrap_or(0) as u32;
                let code = RATES.iter().find(|r| r.0 == hz).map(|r| r.1).ok_or_else(|| Error::invalid("Hz"))?;
                self.set_field(addr::RATE, code)
            }
            "sensor_mode" => self.set_field(addr::SENSOR, v.as_u64().unwrap_or(0) as u8),
            "debounce" => self.set_field(addr::DEBOUNCE, v.as_u64().unwrap_or(8) as u8),
            "motion_sync" => self.set_field(addr::MOTION_SYNC, bit()),
            "angle_snap" => self.set_field(addr::SNAP, bit()),
            "ripple" => self.set_field(addr::RIPPLE, bit()),
            "sleep" => {
                let t = (v.as_u64().unwrap_or(60) / 10) as u8;
                self.set_field(addr::SLEEP, t)?;
                self.set_field(addr::SLEEP2, t)
            }
            _ => Err(Error::Unsupported(id.into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;

    #[test]
    fn frames_match_reference_captures() {
        let mut m = [0u8; 17];
        (m[0], m[1]) = (0x08, 0x04);
        assert_eq!(seal(m)[16], 0x49);
        (m[1], m[5]) = (0x08, 0x06);
        assert_eq!(seal(m)[16], 0x3F);
        // Debounce de 8 ms no quadro completo documentado: termina em 0xEA.
        let mut w = [8, 7, 0, 0, 0xA9, 0x0A, 8, 0x4D, 1, 0x54, 6, 0x4F, 0, 0x55, 0, 0x55, 0];
        w = seal(w);
        assert_eq!(w[16], 0xEA);
        assert_eq!(encode_dpi(800, 800), [15, 15, 0, 0x55 - 30]);
        assert_eq!(encode_dpi(30000, 100)[2], 2 << 2);
    }

    #[test]
    fn full_cycle_against_simulator() {
        let (o, i, p, _) = sim::compx();
        let mut d = Compx::open(&p, &i, &o).unwrap();
        let b = d.battery().unwrap().unwrap();
        assert_eq!((b.percent, b.charging, b.millivolts), (Some(64), false, Some(3870)));
        let mut c = d.read_dpi().unwrap();
        assert_eq!(c.stages.len(), 4);
        c.stages[2].x = 26000;
        c.stages[2].y = 3200;
        c.stages[0].color = Some(Rgb(1, 2, 3));
        c.active = 2;
        d.set("dpi", &json!(c)).unwrap();
        assert_eq!(d.read_dpi().unwrap(), c);
        for (id, v) in [("polling_rate", json!(4000)), ("debounce", json!(2)), ("sleep", json!(120)), ("sensor_mode", json!(1)), ("motion_sync", json!(false))] {
            d.set(id, &v).unwrap();
            let all = d.controls().unwrap();
            assert_eq!(all.iter().find(|x| x.id == id).unwrap().value, v, "{id}");
        }
    }

    #[test]
    fn unknown_layout_is_never_written() {
        let (o, i, p, st) = sim::compx();
        st.lock().mem[0xA9] = 0xFF; // proteção quebrada: outro firmware
        let mut d = Compx::open(&p, &i, &o).unwrap();
        assert!(!d.controls().unwrap().iter().any(|c| c.id == "debounce"));
        assert!(d.set("debounce", &json!(1)).is_err());
        assert_eq!(st.lock().mem[0xA9], 0xFF);
    }
}
