//! Razer: relatório de recurso de 90 bytes com CRC XOR.
//! Identificadores e transaction ids por modelo vêm do catálogo (fonte: openrazer).
use crate::{Driver, HidIo, HidOpener, Info, help, param_u64, rate_choices};
use chico_core::control::{Control, ControlType, DpiConfig, DpiStage};
use chico_core::model::{Battery, HidIface};
use chico_core::{Error, Result, tr};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;

pub struct Razer {
    io: Box<dyn HidIo>,
    p: Params,
}

#[derive(Clone, Copy)]
struct Params {
    dpi_tid: u8,
    dpi_max: u16,
    /// 1: até 1000 Hz (0x05/0x85). 2: até 8000 Hz (0x40/0xC0).
    poll: u8,
    poll_tid: u8,
    battery_tid: Option<u8>,
    stages: bool,
    idle: bool,
}

pub fn packet(tid: u8, class: u8, cmd: u8, size: u8, args: &[u8]) -> [u8; 91] {
    let mut b = [0u8; 91]; // b[0] é o report id 0
    b[2] = tid;
    b[6] = size;
    b[7] = class;
    b[8] = cmd;
    b[9..9 + args.len()].copy_from_slice(args);
    b[89] = crc(&b);
    b
}

pub fn crc(b: &[u8]) -> u8 {
    b[3..89].iter().fold(0, |a, x| a ^ x)
}

const RATES1: [(u32, u8); 3] = [(125, 8), (500, 2), (1000, 1)];
const RATES2: [(u32, u8); 7] = [(125, 0x40), (250, 0x20), (500, 0x10), (1000, 8), (2000, 4), (4000, 2), (8000, 1)];

impl Razer {
    pub fn open(p: &BTreeMap<String, Value>, ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Razer> {
        let u = |k| param_u64(p, k);
        let flag = |k: &str| p.get(k).and_then(Value::as_bool).unwrap_or(false);
        let (Some(tid), Some(max)) = (u("dpi_tid"), u("dpi_max")) else {
            return Err(Error::invalid("parâmetros do protocolo Razer incompletos"));
        };
        let params = Params {
            dpi_tid: tid as u8,
            dpi_max: max.min(50_000) as u16,
            poll: u("poll").unwrap_or(0) as u8,
            poll_tid: u("poll_tid").unwrap_or(tid) as u8,
            battery_tid: u("battery_tid").map(|v| v as u8),
            stages: flag("stages"),
            idle: flag("idle"),
        };
        // O relatório de recurso fica na coleção do mouse da interface 0; alguns receptores o expõem
        // em outra coleção. Testa com uma leitura de versão, que não altera nada.
        let mut order: Vec<&HidIface> = ifaces.iter().collect();
        order.sort_by_key(|i| (i.interface != 0, !(i.usage_page == 1 && i.usage == 2), i.usage_page < 0xFF00));
        let mut last = Error::Device(tr("a interface de configuração do dispositivo não está disponível").into());
        for i in order {
            match opener.open(i) {
                Ok(io) => {
                    let mut r = Razer { io, p: params };
                    match r.call(params.dpi_tid, 0x00, 0x81, 2, &[]) {
                        Ok(_) => return Ok(r),
                        Err(e) => last = e,
                    }
                }
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn call(&mut self, tid: u8, class: u8, cmd: u8, size: u8, args: &[u8]) -> Result<Vec<u8>> {
        let req = packet(tid, class, cmd, size, args);
        for attempt in 0..4 {
            if attempt == 0 {
                self.io.send_feature(&req)?;
            }
            std::thread::sleep(Duration::from_millis(if attempt == 0 { 20 } else { 40 }));
            let r = self.io.get_feature(0, 91)?;
            if r.len() < 91 || r[7] != class || r[8] != cmd {
                continue;
            }
            if crc(&r) != r[89] {
                return Err(Error::Device(tr("resposta corrompida do dispositivo").into()));
            }
            match r[1] {
                0x02 => return Ok(r[9..89].to_vec()),
                0x00 | 0x01 => continue,
                0x04 => return Err(Error::Timeout),
                0x05 => return Err(Error::unsupported(tr("comando não suportado por este modelo"))),
                _ => return Err(Error::Device(tr("o dispositivo recusou o comando").into())),
            }
        }
        Err(Error::Timeout)
    }

    fn read_dpi(&mut self) -> Result<DpiConfig> {
        let t = self.p.dpi_tid;
        let w = |a: &[u8], i: usize| u16::from_be_bytes([a[i], a[i + 1]]);
        if self.p.stages {
            let a = self.call(t, 0x04, 0x86, 0x26, &[1])?;
            let n = (a[2] as usize).clamp(1, 5);
            let mut stages = vec![];
            let mut active = 0;
            for i in 0..n {
                let o = 3 + i * 7;
                if a[o] == a[1] {
                    active = i as u8;
                }
                stages.push(DpiStage { x: w(&a, o + 1), y: w(&a, o + 3), color: None });
            }
            return Ok(DpiConfig { active, stages });
        }
        let a = self.call(t, 0x04, 0x85, 7, &[0])?;
        Ok(DpiConfig { active: 0, stages: vec![DpiStage { x: w(&a, 1), y: w(&a, 3), color: None }] })
    }
}

impl Driver for Razer {
    fn family(&self) -> &'static str {
        "razer"
    }
    fn info(&mut self) -> Result<Info> {
        let t = self.p.dpi_tid;
        let f = self.call(t, 0x00, 0x81, 2, &[])?;
        let serial = self.call(t, 0x00, 0x82, 0x16, &[]).ok().map(|s| {
            s[..22].iter().take_while(|c| **c != 0).map(|c| *c as char).filter(|c| c.is_ascii_graphic()).collect::<String>()
        });
        Ok(Info { firmware: Some(format!("v{}.{:02}", f[0], f[1])), serial: serial.filter(|s| !s.is_empty()), ..Default::default() })
    }
    fn battery(&mut self) -> Result<Option<Battery>> {
        let Some(t) = self.p.battery_tid else { return Ok(None) };
        let level = self.call(t, 0x07, 0x80, 2, &[])?[1];
        let charging = self.call(t, 0x07, 0x84, 2, &[])?[1] == 1;
        // O receptor responde 0 enquanto o mouse ainda não acordou.
        if level == 0 && !charging {
            return Err(Error::Timeout);
        }
        let percent = Some((level as f32 * 100.0 / 255.0).round() as u8);
        Ok(Some(Battery { percent, charging, millivolts: None, from_voltage: false }))
    }
    fn controls(&mut self) -> Result<Vec<Control>> {
        let dpi = self.read_dpi()?;
        let n = if self.p.stages { 5 } else { 1 };
        let ty = ControlType::DpiStages {
            min: 100,
            max: self.p.dpi_max,
            step: 50,
            max_stages: n,
            min_stages: 1,
            xy: true,
            colors: false,
        };
        let mut out = vec![Control::new("dpi", "sensor", "DPI", help::DPI, ty, json!(dpi))];
        let (code, table): (u8, &[(u32, u8)]) = match self.p.poll {
            1 => (self.call(self.p.poll_tid, 0, 0x85, 1, &[])?[0], &RATES1),
            2 => (self.call(self.p.poll_tid, 0, 0xC0, 1, &[])?[1], &RATES2),
            _ => (0, &[]),
        };
        if !table.is_empty() {
            let rates: Vec<u32> = table.iter().map(|r| r.0).collect();
            let v = table.iter().find(|r| r.1 == code).map(|r| json!(r.0)).unwrap_or(Value::Null);
            let ty = ControlType::Choice { options: rate_choices(&rates) };
            let mut c = Control::new("polling_rate", "sensor", tr("Taxa de resposta"), help::RATE, ty, v);
            if self.p.poll == 2 {
                c = c.note(tr("Taxas acima de 1000 Hz dependem do receptor ou cabo compatível. O valor é conferido depois de aplicado."));
            }
            out.push(c);
        }
        if self.p.idle
            && let Ok(a) = self.call(self.p.dpi_tid, 0x07, 0x83, 2, &[])
        {
            let s = u16::from_be_bytes([a[0], a[1]]);
            let ty = ControlType::Range { min: 60, max: 900, step: 60, unit: "s".into() };
            out.push(Control::new("sleep", "power", tr("Suspensão"), help::SLEEP, ty, json!(s)));
        }
        Ok(out)
    }
    fn set(&mut self, id: &str, v: &Value) -> Result<()> {
        match id {
            "dpi" => {
                let c: DpiConfig = serde_json::from_value(v.clone())?;
                if self.p.stages {
                    let mut a = vec![1, c.active + 1, c.stages.len() as u8];
                    for (i, s) in c.stages.iter().enumerate() {
                        let (x, y) = (s.x.to_be_bytes(), s.y.to_be_bytes());
                        a.extend_from_slice(&[i as u8 + 1, x[0], x[1], y[0], y[1], 0, 0]);
                    }
                    self.call(self.p.dpi_tid, 0x04, 0x06, 0x26, &a)?;
                }
                let s = c.stages[c.active as usize];
                let (x, y) = (s.x.to_be_bytes(), s.y.to_be_bytes());
                self.call(self.p.dpi_tid, 0x04, 0x05, 7, &[1, x[0], x[1], y[0], y[1], 0, 0])?;
            }
            "polling_rate" => {
                let hz = v.as_u64().unwrap_or(0) as u32;
                let t = self.p.poll_tid;
                if self.p.poll == 2 {
                    let code = RATES2.iter().find(|r| r.0 == hz).map(|r| r.1).ok_or(Error::Timeout)?;
                    self.call(t, 0, 0x40, 2, &[0, code])?;
                    // Modelos sem fio esperam a mesma ordem também para o armazenamento.
                    let _ = self.call(t, 0, 0x40, 2, &[1, code]);
                } else {
                    let code = RATES1.iter().find(|r| r.0 == hz).map(|r| r.1).ok_or(Error::Timeout)?;
                    self.call(t, 0, 0x05, 1, &[code])?;
                }
            }
            "sleep" => {
                let s = (v.as_u64().unwrap_or(300) as u16).to_be_bytes();
                self.call(self.p.dpi_tid, 0x07, 0x03, 2, &s)?;
            }
            _ => return Err(Error::Unsupported(id.into())),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;

    #[test]
    fn crc_covers_payload() {
        let p = packet(0x1F, 0x04, 0x85, 7, &[0]);
        assert_eq!(p.len(), 91);
        assert_eq!(p[89], 7 ^ 4 ^ 0x85);
    }

    #[test]
    fn full_cycle_against_simulator() {
        let (o, i, params, st) = sim::razer();
        let mut d = Razer::open(&params, &i, &o).unwrap();
        assert_eq!(d.info().unwrap().firmware.as_deref(), Some("v1.04"));
        assert_eq!(d.battery().unwrap().unwrap().percent, Some(80));
        let c = d.controls().unwrap();
        assert_eq!(c[0].value["stages"].as_array().unwrap().len(), 3);
        d.set("dpi", &json!({"active":1,"stages":[{"x":400,"y":400},{"x":1600,"y":1650}]})).unwrap();
        d.set("polling_rate", &json!(8000)).unwrap();
        d.set("sleep", &json!(120)).unwrap();
        let c = d.controls().unwrap();
        assert_eq!(c[0].value, json!({"active":1,"stages":[{"x":400,"y":400,"color":null},{"x":1600,"y":1650,"color":null}]}));
        assert_eq!((&c[1].value, &c[2].value), (&json!(8000), &json!(120)));
        st.lock().corrupt = true;
        assert!(d.battery().is_err(), "CRC inválido não pode virar leitura");
    }
}
