//! Teclados com firmware QMK e protocolo VIA (usage page FF60). O protocolo se apresenta sozinho:
//! só aparece o canal de iluminação que o teclado confirma ter.
use crate::{Driver, HidIo, HidOpener, Info, pick};
use chico_core::control::{Control, ControlType, Rgb};
use chico_core::model::HidIface;
use chico_core::{Error, Result, tr};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const VERSION: u8 = 0x01;
const SET: u8 = 0x07;
const GET: u8 = 0x08;
const SAVE: u8 = 0x09;
const BRIGHTNESS: u8 = 1;
const SPEED: u8 = 3;
const COLOR: u8 = 4;

pub struct Via {
    io: Box<dyn HidIo>,
    version: u16,
    /// 3 RGB matrix, 2 RGB light, 5 LED matrix, 1 luz de fundo.
    channel: Option<u8>,
}

impl Via {
    pub fn open(ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Via> {
        let i = pick(ifaces, "VIA", |i| i.usage_page == 0xFF60 && i.usage == 0x61)?;
        let mut v = Via { io: opener.open(i)?, version: 0, channel: None };
        let r = v.call(VERSION, &[])?;
        v.version = u16::from_be_bytes([r[1], r[2]]);
        if v.version >= 11 {
            for ch in [3, 2, 5, 1] {
                if v.call(GET, &[ch, BRIGHTNESS]).is_ok() {
                    v.channel = Some(ch);
                    break;
                }
            }
        }
        Ok(v)
    }
    fn call(&mut self, cmd: u8, p: &[u8]) -> Result<Vec<u8>> {
        let mut m = [0u8; 33];
        m[1] = cmd;
        m[2..2 + p.len()].copy_from_slice(p);
        self.io.write(&m)?;
        let end = Instant::now() + Duration::from_millis(400);
        let mut b = [0u8; 64];
        loop {
            let left = end.saturating_duration_since(Instant::now()).as_millis() as i32;
            if left <= 0 {
                return Err(Error::Timeout);
            }
            let n = self.io.read(&mut b, left)?;
            if n >= 32 && b[0] == 0xFF && b[1..1 + p.len()] == *p {
                return Err(Error::unsupported(tr("recurso ausente neste dispositivo")));
            }
            if n >= 32 && b[0] == cmd && (p.len() < 2 || b[1..3] == p[..2]) {
                return Ok(b[..32].to_vec());
            }
        }
    }
    fn channel(&self) -> Result<u8> {
        self.channel.ok_or_else(|| Error::unsupported(tr("recurso ausente neste dispositivo")))
    }
}

/// Matiz e saturação do QMK (0–255) em RGB com brilho cheio.
fn from_hs(h: u8, s: u8) -> Rgb {
    let (h, s) = (h as f32 / 256.0 * 6.0, s as f32 / 255.0);
    let f = |n: f32| {
        let k = (n + h) % 6.0;
        ((1.0 - s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
    };
    Rgb(f(5.0), f(3.0), f(1.0))
}
fn to_hs(c: Rgb) -> (u8, u8) {
    let (r, g, b) = (c.0 as f32, c.1 as f32, c.2 as f32);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    if d == 0.0 {
        return (0, 0);
    }
    let h = if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    ((h / 6.0 * 256.0).round() as u16 as u8, (d / max * 255.0).round() as u8)
}

impl Driver for Via {
    fn family(&self) -> &'static str {
        "via"
    }
    fn info(&mut self) -> Result<Info> {
        Ok(Info { firmware: Some(format!("QMK/VIA {}", self.version)), ..Default::default() })
    }
    fn controls(&mut self) -> Result<Vec<Control>> {
        let Some(ch) = self.channel else { return Ok(vec![]) };
        let mut out = vec![];
        let range = || ControlType::Range { min: 0, max: 255, step: 1, unit: String::new() };
        let v = self.call(GET, &[ch, BRIGHTNESS])?[3];
        out.push(Control::new("brightness", "lighting", tr("Brilho"), tr("Intensidade das luzes do teclado."), range(), json!(v)));
        if ch != 1 {
            if let Ok(r) = self.call(GET, &[ch, SPEED]) {
                let h = tr("Velocidade da animação das luzes.");
                out.push(Control::new("speed", "lighting", tr("Velocidade"), h, range(), json!(r[3])));
            }
            if matches!(ch, 2 | 3)
                && let Ok(r) = self.call(GET, &[ch, COLOR])
            {
                let h = tr("Cor base usada pelo efeito gravado no teclado.");
                out.push(Control::new("color", "lighting", tr("Cor"), h, ControlType::Color, json!(from_hs(r[3], r[4]))));
            }
        }
        Ok(out)
    }
    fn set(&mut self, id: &str, v: &Value) -> Result<()> {
        let ch = self.channel()?;
        let n = v.as_u64().unwrap_or(0) as u8;
        match id {
            "brightness" => self.call(SET, &[ch, BRIGHTNESS, n])?,
            "speed" => self.call(SET, &[ch, SPEED, n])?,
            "color" => {
                let (h, s) = to_hs(v.as_str().and_then(Rgb::parse).ok_or_else(|| Error::invalid("#RRGGBB"))?);
                self.call(SET, &[ch, COLOR, h, s])?
            }
            _ => return Err(Error::Unsupported(id.into())),
        };
        self.call(SAVE, &[ch]).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;

    #[test]
    fn hue_round_trip() {
        for c in ["#ff0000", "#00ff00", "#0000ff", "#ffffff", "#ff8000"] {
            let rgb = Rgb::parse(c).unwrap();
            let (h, s) = to_hs(rgb);
            let b = from_hs(h, s);
            for (x, y) in [(rgb.0, b.0), (rgb.1, b.1), (rgb.2, b.2)] {
                assert!(x.abs_diff(y) <= 4, "{c} virou {}", b.hex());
            }
        }
    }

    #[test]
    fn only_confirmed_channels_appear() {
        let (o, i, _) = sim::via(12, Some(3));
        let mut d = Via::open(&i, &o).unwrap();
        d.set("brightness", &json!(120)).unwrap();
        d.set("color", &json!("#00ff00")).unwrap();
        let c = d.controls().unwrap();
        assert_eq!(c.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["brightness", "speed", "color"]);
        assert_eq!(c[0].value, json!(120));
        let (o, i, _) = sim::via(12, None);
        assert!(Via::open(&i, &o).unwrap().controls().unwrap().is_empty());
        let (o, i, _) = sim::via(9, Some(3));
        assert!(Via::open(&i, &o).unwrap().controls().unwrap().is_empty(), "versão antiga usa outro formato");
    }
}
