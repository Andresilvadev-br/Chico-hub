//! Attack Shark X11 (BK3633 + PAW3311). Fonte: HarukaYamamoto0/attack-shark-x11-driver (MIT).
use crate::{Driver, HidIo, HidOpener, help, param_u64, pick, rate_choices};
use chico_core::control::{Control, ControlType, DpiConfig, DpiStage, Rgb};
use chico_core::model::{Battery, HidIface};
use chico_core::{Error, Result, tr};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;

const DPI: u8 = 0x04;
const RATE: u8 = 0x06;
const PROFILE: u8 = 0x0C;
const PERMISSION: u8 = 0xA0;

/// Código do PAW3311 para cada degrau: 50–10000 (de 50 em 50) e 10100–12000 (de 100 em 100).
const TABLE: [u8; 220] = [
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x15, 0x16,
    0x17, 0x18, 0x19, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x29, 0x2a, 0x2b, 0x2c,
    0x2d, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x43,
    0x44, 0x45, 0x46, 0x47, 0x48, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x51, 0x52, 0x53, 0x54, 0x55, 0x57, 0x58, 0x59,
    0x5a, 0x5b, 0x5c, 0x5e, 0x5f, 0x60, 0x61, 0x62, 0x63, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f,
    0x70, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7f, 0x80, 0x81, 0x82, 0x83, 0x84, 0x86,
    0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x9a, 0x9b, 0x9c,
    0x9d, 0x9e, 0x9f, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xae, 0xaf, 0xb0, 0xb1, 0xb2,
    0xb3, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc9,
    0xca, 0xcb, 0xcc, 0xcd, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdd, 0xde, 0xdf,
    0xe0, 0xe1, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xea, 0xeb, 0x76, 0x77, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7f, 0x80,
    0x81, 0x82, 0x83, 0x84, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8d,
];

/// (código, byte alto, dobro)
pub fn encode(dpi: u16) -> Option<(u8, u8, bool)> {
    let (base, double) = if dpi > 12_000 { (dpi / 2, true) } else { (dpi, false) };
    if dpi == 0 || (double && !dpi.is_multiple_of(100)) {
        return None;
    }
    let idx = if base <= 10_000 {
        base.is_multiple_of(50).then(|| (base / 50) as usize - 1)?
    } else {
        base.is_multiple_of(100).then(|| 200 + (base - 10_100) as usize / 100)?
    };
    Some((*TABLE.get(idx)?, (idx >= 200) as u8, double))
}

pub fn decode(code: u8, high: u8, double: bool) -> Option<u16> {
    let base = if high == 0 {
        TABLE[..200].iter().position(|c| *c == code)? as u16 * 50 + 50
    } else {
        TABLE[200..].iter().position(|c| *c == code)? as u16 * 100 + 10_100
    };
    Some(if double { base * 2 } else { base })
}

pub struct AttackShark {
    cmd: Box<dyn HidIo>,
    events: Option<Box<dyn HidIo>>,
    dpi_max: u16,
    last: Option<Battery>,
    listened: bool,
}

impl AttackShark {
    pub fn open(p: &BTreeMap<String, Value>, ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<AttackShark> {
        let c = pick(ifaces, "Attack Shark", |i| i.interface == 2 && i.usage_page == 0x0B)?;
        let e = ifaces.iter().find(|i| i.interface == 2 && i.usage_page == 0x0A);
        Ok(AttackShark {
            cmd: opener.open(c)?,
            events: e.and_then(|e| opener.open(e).ok()),
            dpi_max: param_u64(p, "dpi_max").unwrap_or(12_000) as u16,
            last: None,
            listened: false,
        })
    }

    /// O firmware só libera uma leitura depois de um pedido explícito.
    fn read(&mut self, id: u8, len: u8, param: u8) -> Result<Vec<u8>> {
        for _ in 0..3 {
            self.cmd.send_feature(&[PERMISSION, id, len, 0, param, 0, 0, 0])?;
            std::thread::sleep(Duration::from_millis(if cfg!(test) { 1 } else { 250 }));
            if self.cmd.get_feature(PERMISSION, 8)?.get(1) != Some(&1) {
                continue;
            }
            let r = self.cmd.get_feature(id, len as usize)?;
            if r.len() == len as usize && r[0] == id {
                return Ok(r);
            }
        }
        Err(Error::Timeout)
    }

    fn profile(&mut self) -> Result<u8> {
        let p = self.read(PROFILE, 0x0A, 0)?[2];
        Ok(if (1..=5).contains(&p) { p } else { 1 })
    }

    fn dpi_report(&mut self) -> Result<Vec<u8>> {
        let p = self.profile()?;
        let r = self.read(DPI, 0x38, p)?;
        if sum(&r) != u16::from_be_bytes([r[50], r[51]]) {
            return Err(Error::Device(tr("resposta corrompida do dispositivo").into()));
        }
        Ok(r)
    }

    fn write_dpi(&mut self, mut r: Vec<u8>) -> Result<()> {
        let s = sum(&r).to_be_bytes();
        (r[50], r[51]) = (s[0], s[1]);
        self.cmd.send_feature(&r)?;
        std::thread::sleep(Duration::from_millis(if cfg!(test) { 1 } else { 120 }));
        Ok(())
    }
}

fn sum(r: &[u8]) -> u16 {
    r[3..50].iter().map(|b| *b as u16).sum()
}

fn parse_dpi(r: &[u8]) -> DpiConfig {
    let mut stages = vec![];
    let mut active = 0;
    for i in 0..8usize {
        if r[5] & (1 << i) == 0 {
            continue;
        }
        if r[24] as usize == i + 1 {
            active = stages.len() as u8;
        }
        let d = decode(r[8 + i], r[16 + i], r[6] & (1 << i) != 0).unwrap_or(0);
        let c = 25 + i * 3;
        stages.push(DpiStage { x: d, y: d, color: Some(Rgb(r[c], r[c + 1], r[c + 2])) });
    }
    DpiConfig { active, stages }
}

impl Driver for AttackShark {
    fn family(&self) -> &'static str {
        "attackshark"
    }
    /// A bateria chega por evento do mouse; entre eventos vale a última leitura desta sessão.
    fn battery(&mut self) -> Result<Option<Battery>> {
        let Some(ev) = &mut self.events else { return Ok(None) };
        let mut wait = if self.listened { 1 } else { 1200 };
        self.listened = true;
        let mut b = [0u8; 64];
        loop {
            match ev.read(&mut b, wait) {
                Ok(n) if n >= 5 && matches!(b[2], 0x40 | 0x41) && b[4] <= 100 && matches!(b[3], 1..=3) => {
                    self.last = Some(Battery {
                        percent: Some(b[4]),
                        charging: b[3] != 1,
                        millivolts: None,
                        from_voltage: false,
                    });
                    wait = 1;
                }
                Ok(_) => wait = 1,
                Err(Error::Timeout) => return Ok(self.last),
                Err(e) => return Err(e),
            }
        }
    }
    fn controls(&mut self) -> Result<Vec<Control>> {
        let r = self.dpi_report()?;
        let p = r[2];
        let ty = ControlType::DpiStages {
            min: 50,
            max: self.dpi_max,
            step: 50,
            max_stages: 8,
            min_stages: 1,
            xy: false,
            colors: true,
        };
        let mut out = vec![
            Control::new("dpi", "sensor", "DPI", help::DPI, ty, json!(parse_dpi(&r)))
                .note(tr("Até 10000 DPI em passos de 50; daí até 20000, de 100; acima disso, de 200.")),
        ];
        let code = self.read(RATE, 9, p)?[3];
        let v = [(8, 125), (4, 250), (2, 500), (1, 1000)].iter().find(|x| x.0 == code).map(|x| json!(x.1));
        let ty = ControlType::Choice { options: rate_choices(&[125, 250, 500, 1000]) };
        out.push(Control::new("polling_rate", "sensor", tr("Taxa de resposta"), help::RATE, ty, v.unwrap_or(Value::Null)));
        let snap = json!(r[3] & 0x0F == 1);
        out.push(Control::new("angle_snap", "sensor", tr("Correção de ângulo"), help::SNAP, ControlType::Toggle, snap));
        let ripple = json!(r[4] & 0x0F == 1);
        out.push(Control::new("ripple", "sensor", "Ripple Control", help::RIPPLE, ControlType::Toggle, ripple));
        Ok(out)
    }
    fn set(&mut self, id: &str, v: &Value) -> Result<()> {
        match id {
            "dpi" => {
                let c: DpiConfig = serde_json::from_value(v.clone())?;
                let mut r = self.dpi_report()?;
                r[5] = ((1u16 << c.stages.len()) - 1) as u8;
                r[24] = c.active + 1;
                for (i, s) in c.stages.iter().enumerate() {
                    let (code, high, double) = encode(s.x)
                        .ok_or_else(|| Error::Invalid(format!("{} DPI: {}", s.x, tr("valor não aceito por este sensor"))))?;
                    (r[8 + i], r[16 + i]) = (code, high);
                    r[6] = r[6] & !(1 << i) | (double as u8) << i;
                    r[7] &= !(1 << i);
                    if let Some(Rgb(a, g, b)) = s.color {
                        r[25 + i * 3..28 + i * 3].copy_from_slice(&[a, g, b]);
                    }
                }
                self.write_dpi(r)
            }
            "angle_snap" | "ripple" => {
                let mut r = self.dpi_report()?;
                let at = if id == "ripple" { 4 } else { 3 };
                r[at] = r[at] & 0xF0 | v.as_bool().unwrap_or(false) as u8;
                self.write_dpi(r)
            }
            "polling_rate" => {
                let code = match v.as_u64() {
                    Some(125) => 8u8,
                    Some(250) => 4,
                    Some(500) => 2,
                    _ => 1,
                };
                let p = self.profile()?;
                self.cmd.send_feature(&[RATE, 9, p, code, !code, 0, 0, 0, 0])?;
                std::thread::sleep(Duration::from_millis(if cfg!(test) { 1 } else { 120 }));
                Ok(())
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
    fn sensor_codes_round_trip() {
        for d in (50..=10_000).step_by(50).chain((10_100..=12_000).step_by(100)).chain((12_100..=20_000).step_by(100)).chain((20_200..=22_000).step_by(200)) {
            let (c, h, x) = encode(d).unwrap_or_else(|| panic!("{d}"));
            assert_eq!(decode(c, h, x), Some(d));
        }
        // Valores padrão de fábrica documentados no projeto de referência.
        assert_eq!(encode(800), Some((0x12, 0, false)));
        assert_eq!(encode(1600), Some((0x25, 0, false)));
        assert_eq!(encode(22_000), Some((0x81, 1, true)));
        assert_eq!(encode(12_150), None);
        // Acima de 20000 o código é o dobro de um degrau de 100: só existem múltiplos de 200.
        assert_eq!(encode(20_100), None);
    }

    #[test]
    fn full_cycle_against_simulator() {
        let (o, i, p, _) = sim::attack_shark();
        let mut d = AttackShark::open(&p, &i, &o).unwrap();
        assert_eq!(d.battery().unwrap().unwrap().percent, Some(87));
        let v = json!({"active":1,"stages":[{"x":400,"y":400,"color":"#010203"},{"x":13000,"y":13000,"color":"#ffffff"}]});
        d.set("dpi", &v).unwrap();
        d.set("polling_rate", &json!(500)).unwrap();
        d.set("angle_snap", &json!(true)).unwrap();
        let c = d.controls().unwrap();
        assert_eq!(c[0].value, v);
        assert_eq!((&c[1].value, &c[2].value, &c[3].value), (&json!(500), &json!(true), &json!(true)));
    }
}
