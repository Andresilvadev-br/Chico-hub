//! HyperX: mouse Pulsefire Dart (NGENUITY2) e headsets sem fio.
//! Formatos: santeri3700/hyperx_pulsefire_dart_reverse_engineering (CC0) e, para os headsets, os
//! bytes observados pelo projeto Sapd/HeadsetControl (nenhum código de lá foi copiado).
use crate::{Driver, HidIo, HidOpener, Info, Zone, help, param_u64, pick, rate_choices};
use chico_core::control::{Access, Choice, Control, ControlType, DpiConfig, Rgb};
use chico_core::model::{Battery, HidIface};
use chico_core::{Error, Result, tr};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// Espera um relatório que satisfaça `ok`, ignorando eventos espontâneos do aparelho.
fn wait(io: &mut dyn HidIo, ms: u64, ok: impl Fn(&[u8]) -> bool) -> Result<Vec<u8>> {
    let end = Instant::now() + Duration::from_millis(ms);
    let mut b = [0u8; 64];
    loop {
        let left = end.saturating_duration_since(Instant::now()).as_millis() as i32;
        if left <= 0 {
            return Err(Error::Timeout);
        }
        let n = io.read(&mut b, left)?;
        if ok(&b[..n]) {
            return Ok(b[..n].to_vec());
        }
    }
}

fn battery(percent: u8, charging: bool, millivolts: Option<u16>) -> Result<Option<Battery>> {
    if percent > 100 {
        return Err(Error::Device(tr("resposta corrompida do dispositivo").into()));
    }
    Ok(Some(Battery { percent: Some(percent), charging, millivolts, from_voltage: false }))
}

// Mouse -------------------------------------------------------------------------------------------

/// O firmware não informa os ajustes atuais: os controles são só de escrita e nascem sem valor.
pub struct Mouse {
    io: Box<dyn HidIo>,
    dpi_max: u16,
}

impl Mouse {
    pub fn open(p: &BTreeMap<String, Value>, ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Mouse> {
        let page = param_u64(p, "usage_page").ok_or_else(|| Error::invalid("usage_page"))? as u16;
        let i = pick(ifaces, "HyperX", |i| i.usage_page == page)?;
        Ok(Mouse { io: opener.open(i)?, dpi_max: param_u64(p, "dpi_max").unwrap_or(16_000) as u16 })
    }
    fn send(&mut self, body: &[u8]) -> Result<()> {
        let mut m = [0u8; 65]; // report id 0 + 64 bytes
        m[1..1 + body.len()].copy_from_slice(body);
        self.io.write(&m)
    }
    fn ask(&mut self, cmd: u8) -> Result<Vec<u8>> {
        self.send(&[cmd])?;
        wait(&mut *self.io, 600, |r| r.len() >= 13 && r[0] == cmd)
    }
    fn save(&mut self) -> Result<()> {
        self.send(&[0xDE, 0xFF])
    }
}

impl Driver for Mouse {
    fn family(&self) -> &'static str {
        "hyperx_mouse"
    }
    fn info(&mut self) -> Result<Info> {
        let r = self.ask(0x50)?;
        Ok(Info { firmware: Some(format!("{}.{}.{}.{}", r[11], r[10], r[9], r[8])), ..Default::default() })
    }
    fn battery(&mut self) -> Result<Option<Battery>> {
        let r = self.ask(0x51)?;
        // 0% sem carregador é a resposta do receptor enquanto o mouse está desligado.
        if r[4] == 0 && r[5] == 0 {
            return Err(Error::Timeout);
        }
        battery(r[4], r[5] == 1, None)
    }
    fn controls(&mut self) -> Result<Vec<Control>> {
        let ty = ControlType::DpiStages {
            min: 50,
            max: self.dpi_max,
            step: 50,
            max_stages: 5,
            min_stages: 1,
            xy: false,
            colors: true,
        };
        let why = tr("Este mouse não informa o valor atual. O que você aplicar é gravado na memória dele.");
        Ok(vec![
            Control::new("dpi", "sensor", "DPI", help::DPI, ty, Value::Null).access(Access::Write).note(why),
            Control::new(
                "polling_rate",
                "sensor",
                tr("Taxa de resposta"),
                help::RATE,
                ControlType::Choice { options: rate_choices(&[125, 250, 500, 1000]) },
                Value::Null,
            )
            .access(Access::Write)
            .note(why),
        ])
    }
    fn set(&mut self, id: &str, v: &Value) -> Result<()> {
        match id {
            "dpi" => {
                let c: DpiConfig = serde_json::from_value(v.clone())?;
                for (i, s) in c.stages.iter().enumerate() {
                    let d = (s.x / 50).to_le_bytes();
                    self.send(&[0xD3, 2, i as u8, 2, d[0], d[1]])?;
                    if let Some(Rgb(r, g, b)) = s.color {
                        self.send(&[0xD3, 3, i as u8, 3, r, g, b])?;
                    }
                }
                self.send(&[0xD3, 1, 0, 1, ((1u16 << c.stages.len()) - 1) as u8])?;
                self.send(&[0xD3, 0, 0, 1, c.active])?;
            }
            "polling_rate" => {
                let i = [125, 250, 500, 1000].iter().position(|r| Some(*r) == v.as_u64());
                self.send(&[0xD0, 0, 0, 1, i.ok_or_else(|| Error::invalid("Hz"))? as u8])?;
            }
            _ => return Err(Error::Unsupported(id.into())),
        }
        self.save()
    }
    fn zones(&mut self) -> Result<Vec<Zone>> {
        let z = |id: &str, name: &str| Zone { id: id.into(), name: name.into(), leds: 1 };
        Ok(vec![z("logo", tr("Logotipo")), z("wheel", tr("Roda"))])
    }
    /// Sem gravar: o modo direto é volátil e não desgasta a memória.
    fn paint(&mut self, colors: &[Rgb]) -> Result<()> {
        for (zone, c) in [0x00u8, 0x10].iter().zip(colors) {
            self.send(&[0xD2, *zone, 0, 8, c.0, c.1, c.2, c.0, c.1, c.2, 100, 0])?;
        }
        Ok(())
    }
}

// Headsets ----------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Variant {
    /// Cloud II Wireless (HP).
    Cloud2,
    /// Cloud II Wireless (Kingston).
    Cloud2K,
    AlphaWireless,
    /// Cloud III com fio: só liga e desliga o retorno.
    Cloud3,
    Cloud3S,
    Alpha2,
}

pub struct Headset {
    io: Box<dyn HidIo>,
    v: Variant,
}

/// Posições no bloco de áudio do Cloud Alpha 2.
mod block {
    pub const LEN: usize = 12;
    pub const SIDETONE_ON: usize = 4;
    pub const SIDETONE: usize = 5;
    pub const PRESET: usize = 11;
}

impl Headset {
    pub fn open(p: &BTreeMap<String, Value>, ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Headset> {
        let v = match p.get("variant").and_then(Value::as_str) {
            Some("cloud2") => Variant::Cloud2,
            Some("cloud2k") => Variant::Cloud2K,
            Some("alpha") => Variant::AlphaWireless,
            Some("cloud3") => Variant::Cloud3,
            Some("cloud3s") => Variant::Cloud3S,
            Some("alpha2") => Variant::Alpha2,
            _ => return Err(Error::invalid("variante de headset HyperX desconhecida")),
        };
        let i = pick(ifaces, "HyperX", |i| match v {
            Variant::Cloud2 => i.usage_page == 0xFF90 && i.usage == 0x0303,
            Variant::Cloud3S => i.usage_page == 0x01C0 && i.usage == 1,
            Variant::Alpha2 => i.usage_page == 0xFF13 && i.usage == 0xFF00,
            _ => i.usage_page >= 0xFF00,
        })?;
        Ok(Headset { io: opener.open(i)?, v })
    }

    fn ask(&mut self, cmd: u8, val: Option<u8>) -> Result<Vec<u8>> {
        let val = val.unwrap_or(0);
        match self.v {
            Variant::Cloud2 => {
                let mut m = [0u8; 52];
                m[..5].copy_from_slice(&[0x06, 0xFF, 0xBB, cmd, val]);
                self.io.write(&m)?;
                wait(&mut *self.io, 1000, |r| r.len() >= 8 && r[..4] == [0x06, 0xFF, 0xBB, cmd])
            }
            Variant::Cloud2K => {
                self.send_k(cmd, val)?;
                wait(&mut *self.io, 1000, |r| r.len() >= 8 && r[0] == 0x0B && r[2] == 0xBB && r[3] == cmd)
            }
            Variant::AlphaWireless => {
                self.send_alpha(cmd, val)?;
                wait(&mut *self.io, 2000, |r| r.len() >= 4 && r[..3] == [0x21, 0xBB, cmd])
            }
            Variant::Cloud3S => {
                self.send_3s(1, cmd, &[])?;
                wait(&mut *self.io, 1000, |r| r.len() >= 9 && r[0] == 0x0C && r[3] == 1 && r[5] == cmd)
            }
            _ => Err(Error::Unsupported(format!("{cmd:#04x}"))),
        }
    }
    fn send_k(&mut self, cmd: u8, val: u8) -> Result<()> {
        // O receptor só responde depois que o relatório de entrada 6 é consultado.
        let _ = self.io.get_input(6, 64);
        let mut m = [0u8; 62];
        m[..17].copy_from_slice(&[6, 0, 2, 0, 0x9A, 0, 0, 0x68, 0x4A, 0x8E, 0x0A, 0, 0, 0, 0xBB, cmd, val]);
        self.io.write(&m)
    }
    fn send_alpha(&mut self, cmd: u8, val: u8) -> Result<()> {
        let mut m = [0u8; 31];
        m[..4].copy_from_slice(&[0x21, 0xBB, cmd, val]);
        self.io.write(&m)
    }
    fn send_3s(&mut self, access: u8, op: u8, p: &[u8]) -> Result<()> {
        let mut m = [0u8; 64];
        m[..6].copy_from_slice(&[0x0C, 2, 3, access, 0, op]);
        m[6..6 + p.len()].copy_from_slice(p);
        self.io.write(&m)
    }
    fn ask_alpha2(&mut self, cmd: u8, sub: u8, body: &[u8], reply: Option<u8>) -> Result<Vec<u8>> {
        let mut m = [0u8; 64];
        (m[0], m[1]) = (cmd, sub);
        m[2..2 + body.len()].copy_from_slice(body);
        self.io.write(&m)?;
        let about = |r: &[u8]| r.len() >= 16 && r[0] == 0xFF && r[14] == cmd && r[15] == sub;
        let r = wait(&mut *self.io, 1000, |r| match reply {
            Some(c) => r.len() >= 16 && (r[0] == c || (about(r) && r[1] == 2)),
            None => about(r),
        })?;
        if r[0] == 0xFF && r[1] == 2 {
            return Err(Error::Device(tr("o dispositivo recusou o comando").into()));
        }
        Ok(r)
    }
    /// Recusa o bloco se algum campo estiver fora do conhecido, para nunca regravar lixo.
    fn audio_block(&mut self) -> Result<[u8; block::LEN]> {
        let r = self.ask_alpha2(0x60, 2, &[], Some(0x61))?;
        let b: [u8; block::LEN] = r[4..4 + block::LEN].try_into().unwrap();
        if b[block::SIDETONE_ON] > 1 || b[block::SIDETONE] > 20 || !(1..=3).contains(&b[block::PRESET]) {
            return Err(Error::unsupported(tr("este firmware não expõe o recurso no formato conhecido")));
        }
        Ok(b)
    }
}

impl Driver for Headset {
    fn family(&self) -> &'static str {
        "hyperx_headset"
    }
    fn battery(&mut self) -> Result<Option<Battery>> {
        match self.v {
            Variant::Cloud2 => {
                let r = self.ask(0x02, None)?;
                let c = self.ask(0x03, None)?[4] == 1;
                battery(r[7], c, Some(u16::from_be_bytes([r[5], r[6]])))
            }
            Variant::Cloud2K => {
                let p = self.ask(0x02, None)?[7];
                let c = self.ask(0x03, None)?[4] == 1;
                battery(p, c, None)
            }
            Variant::AlphaWireless => {
                if self.ask(0x03, None)?[3] == 1 {
                    return Err(Error::Timeout); // headset desligado
                }
                if self.ask(0x0C, None)?[3] == 1 {
                    return Ok(Some(Battery { percent: None, charging: true, millivolts: None, from_voltage: false }));
                }
                let p = self.ask(0x0B, None)?[3];
                battery(p, false, None)
            }
            Variant::Cloud3 => Ok(None),
            Variant::Cloud3S => {
                if self.ask(0x02, None)?[6] != 2 {
                    return Err(Error::Timeout);
                }
                let r = self.ask(0x06, None)?;
                let c = self.ask(0x48, None)?[6] == 1;
                battery(r[6], c, Some(u16::from_be_bytes([r[7], r[8]])))
            }
            Variant::Alpha2 => {
                if self.ask_alpha2(0x52, 1, &[], Some(0x53))?[2] == 0 {
                    return Err(Error::Timeout);
                }
                let r = self.ask_alpha2(0x50, 2, &[], Some(0x51))?;
                battery(r[2], r[3] == 1, Some(u16::from_le_bytes([r[6], r[7]])))
            }
        }
    }
    fn controls(&mut self) -> Result<Vec<Control>> {
        let blind = tr("O headset não informa o valor atual deste ajuste.");
        let toggle = || {
            let l = tr("Retorno do microfone");
            Control::new("sidetone", "microphone", l, help::SIDETONE, ControlType::Toggle, Value::Null)
                .access(Access::Write)
                .note(blind)
        };
        let sleep = |mins: &[u16]| {
            let l = |m: &u16| if *m == 0 { tr("Nunca").to_string() } else { format!("{m} min") };
            let options = mins.iter().map(|m| Choice::new(*m, l(m))).collect();
            let h = tr("Tempo sem uso até o headset desligar para poupar bateria.");
            Control::new("sleep", "power", tr("Desligamento automático"), h, ControlType::Choice { options }, Value::Null)
        };
        Ok(match self.v {
            Variant::Cloud2 => {
                let mut c = sleep(&[10, 20, 30]);
                let cur = self.ask(0x07, None)?[4];
                c.value = json!(cur);
                if let ControlType::Choice { options } = &mut c.ty
                    && !options.iter().any(|o| o.value == c.value)
                {
                    options.push(Choice::new(cur, format!("{cur} min")));
                }
                vec![c]
            }
            Variant::Cloud2K => vec![toggle(), sleep(&[10, 20, 30]).access(Access::Write).note(blind)],
            Variant::AlphaWireless => vec![
                Control::new(
                    "sidetone_level",
                    "microphone",
                    tr("Retorno do microfone"),
                    help::SIDETONE,
                    ControlType::Range { min: 0, max: 128, step: 1, unit: String::new() },
                    Value::Null,
                )
                .access(Access::Write)
                .note(blind),
                sleep(&[10, 20, 30, 60]).access(Access::Write).note(blind),
                Control::new(
                    "voice_prompts",
                    "audio",
                    tr("Avisos de voz"),
                    tr("Mensagens faladas ao ligar, desligar e com bateria fraca."),
                    ControlType::Toggle,
                    Value::Null,
                )
                .access(Access::Write)
                .note(blind),
            ],
            Variant::Cloud3 => vec![toggle()],
            Variant::Cloud3S => vec![toggle(), sleep(&[0, 10, 20, 30, 60, 90]).access(Access::Write).note(blind)],
            Variant::Alpha2 => {
                let b = self.audio_block()?;
                let level = if b[block::SIDETONE_ON] == 1 { b[block::SIDETONE] } else { 0 };
                let ty = ControlType::Range { min: 0, max: 20, step: 1, unit: String::new() };
                let presets = (1..=3).map(|i| Choice::new(i, format!("{} {i}", tr("Predefinição")))).collect();
                vec![
                    Control::new("sidetone_level", "microphone", tr("Retorno do microfone"), help::SIDETONE, ty, json!(level)),
                    Control::new(
                        "eq_preset",
                        "audio",
                        tr("Predefinição do headset"),
                        tr("Equalização gravada no próprio headset."),
                        ControlType::Choice { options: presets },
                        json!(b[block::PRESET]),
                    ),
                ]
            }
        })
    }
    fn set(&mut self, id: &str, v: &Value) -> Result<()> {
        let on = v.as_bool().unwrap_or(false) as u8;
        let n = v.as_u64().unwrap_or(0);
        match (self.v, id) {
            (Variant::Cloud2, "sleep") => self.ask(0x22, Some(n as u8)).map(|_| ()),
            (Variant::Cloud2K, "sidetone") => self.send_k(0x19, on),
            (Variant::Cloud2K, "sleep") => self.ask(0x18, Some(n.min(30) as u8)).map(|_| ()),
            (Variant::AlphaWireless, "sidetone_level") => {
                self.send_alpha(0x10, (n > 0) as u8)?;
                if n > 0 { self.send_alpha(0x11, n.min(128) as u8) } else { Ok(()) }
            }
            (Variant::AlphaWireless, "sleep") => self.send_alpha(0x12, n as u8),
            (Variant::AlphaWireless, "voice_prompts") => self.send_alpha(0x13, on),
            (Variant::Cloud3, "sidetone") => {
                let mut m = [0u8; 62];
                m[..3].copy_from_slice(&[0x20, 0x86, on]);
                self.io.send_feature(&m)
            }
            (Variant::Cloud3S, "sidetone") => self.send_3s(0, 0x0D, &[on]),
            (Variant::Cloud3S, "sleep") => {
                let s = if n == 0 { 0x7AC0u16 } else { n.min(90) as u16 * 60 };
                self.send_3s(0, 0x4A, &s.to_be_bytes())
            }
            (Variant::Alpha2, "sidetone_level" | "eq_preset") => {
                let mut b = self.audio_block()?;
                if id == "eq_preset" {
                    b[block::PRESET] = n.clamp(1, 3) as u8;
                } else {
                    b[block::SIDETONE_ON] = (n > 0) as u8;
                    if n > 0 {
                        b[block::SIDETONE] = n.min(20) as u8;
                    }
                }
                self.ask_alpha2(0x60, 1, &b, None).map(|_| ())
            }
            _ => Err(Error::Unsupported(id.into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;

    fn value(d: &mut dyn Driver, id: &str) -> Value {
        d.controls().unwrap().into_iter().find(|c| c.id == id).unwrap().value
    }

    #[test]
    fn mouse_frames() {
        let (o, i, p, log) = sim::pulsefire_dart();
        let mut d = Mouse::open(&p, &i, &o).unwrap();
        assert_eq!(d.info().unwrap().firmware.as_deref(), Some("1.1.0.8"));
        let b = d.battery().unwrap().unwrap();
        assert_eq!((b.percent, b.charging), (Some(57), false));
        log.lock().sent.clear();
        d.set("dpi", &json!({"active":1,"stages":[{"x":800,"y":800},{"x":16000,"y":16000,"color":"#010203"}]})).unwrap();
        let s = log.lock().sent.clone();
        let want: [&[u8]; 6] = [
            &[0xD3, 2, 0, 2, 16, 0],
            &[0xD3, 2, 1, 2, 0x40, 1],
            &[0xD3, 3, 1, 3, 1, 2, 3],
            &[0xD3, 1, 0, 1, 3],
            &[0xD3, 0, 0, 1, 1],
            &[0xDE, 0xFF],
        ];
        assert_eq!(s.len(), want.len());
        for (a, b) in s.iter().zip(want) {
            assert!(a.len() == 65 && a[0] == 0 && a[1..].starts_with(b), "{a:02x?} != {b:02x?}");
        }
        assert!(d.controls().unwrap().iter().all(|c| c.value.is_null() && c.access == Access::Write));
    }

    #[test]
    fn headset_batteries() {
        for (variant, pct, mv) in
            [("cloud2", 73, Some(3900)), ("cloud2k", 73, None), ("alpha", 73, None), ("cloud3s", 73, Some(3900)), ("alpha2", 73, Some(3900))]
        {
            let (o, i, p, st) = sim::hyperx_headset(variant);
            let mut d = Headset::open(&p, &i, &o).unwrap();
            let b = d.battery().unwrap().unwrap();
            assert_eq!((b.percent, b.charging, b.millivolts), (Some(pct), false, mv), "{variant}");
            if ["alpha", "cloud3s", "alpha2"].contains(&variant) {
                st.lock().off = true;
                assert!(matches!(d.battery(), Err(Error::Timeout)), "{variant}: desligado não é 0%");
            }
        }
    }

    #[test]
    fn readable_controls_round_trip() {
        let (o, i, p, _) = sim::hyperx_headset("cloud2");
        let mut d = Headset::open(&p, &i, &o).unwrap();
        d.set("sleep", &json!(30)).unwrap();
        assert_eq!(value(&mut d, "sleep"), json!(30));
        let (o, i, p, st) = sim::hyperx_headset("alpha2");
        let mut d = Headset::open(&p, &i, &o).unwrap();
        d.set("sidetone_level", &json!(12)).unwrap();
        d.set("eq_preset", &json!(3)).unwrap();
        assert_eq!((value(&mut d, "sidetone_level"), value(&mut d, "eq_preset")), (json!(12), json!(3)));
        st.lock().block[block::PRESET] = 9;
        assert!(d.set("sidetone_level", &json!(1)).is_err(), "bloco desconhecido nunca é regravado");
        assert_eq!(st.lock().block[block::SIDETONE], 12);
    }
}
