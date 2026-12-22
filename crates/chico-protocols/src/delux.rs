//! Mouses Delux da plataforma 1D57. Só escuta: nenhum byte é enviado ao aparelho.
//!
//! Fonte: programa oficial da Delux (DELUX.exe 2025), que a cada poucos segundos recebe do mouse, na
//! coleção HID de página 0x0A, o relatório `03 <modelo> 40 <estado> <carga>`.
use crate::{Driver, HidIo, HidOpener, Info, pick};
use chico_core::control::Control;
use chico_core::model::{Battery, HidIface};
use chico_core::{Error, Result};
use serde_json::Value;

const EVENT: u8 = 3;
const BATTERY: u8 = 0x40;

/// Código com que o mouse se apresenta e nome que a Delux dá a ele.
const MODELS: [(u8, &str); 24] = [
    (0x10, "M600"),
    (0x20, "M600 Pro"),
    (0x21, "M600 Pro 8K"),
    (0x30, "M900 Pro 8K"),
    (0x31, "M900"),
    (0x32, "M800 Pro"),
    (0x33, "M800 Pro PAW3311"),
    (0x34, "M800 Pro+"),
    (0x35, "M800 Pro PAW3370"),
    (0x36, "M600 PAW3325"),
    (0x37, "M500 Pro"),
    (0x38, "M300 Pro"),
    (0x39, "M700 Pro"),
    (0x3A, "M800 PAW3395"),
    (0x3D, "M900 Pro"),
    (0x3F, "M900 Pro 8K"),
    (0x29, "M800 Mini"),
    (0x2A, "M800 Mini"),
    (0x2B, "M800 Mini"),
    (0x2C, "M600"),
    (0x50, "M900 Pro 8K"),
    (0x2E, "M800"),
    (0x2D, "M900"),
    (0x56, "M300 E-Sport"),
];

pub fn is_event(i: &HidIface) -> bool {
    i.vid == 0x1D57 && i.usage_page == 0x0A
}

pub struct Delux {
    events: Box<dyn HidIo>,
    name: Option<&'static str>,
    last: Option<Battery>,
    heard: bool,
}

impl Delux {
    pub fn open(ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Delux> {
        Ok(Delux { events: opener.open(pick(ifaces, "Delux", is_event)?)?, name: None, last: None, heard: false })
    }

    /// Lê tudo o que o mouse já mandou. Só espera enquanto ele ainda não disse nada.
    fn listen(&mut self) -> Result<()> {
        let mut wait = if self.heard { 1 } else { 400 };
        let mut b = [0u8; 64];
        loop {
            match self.events.read(&mut b, wait) {
                Ok(n) if n >= 5 && b[0] == EVENT => {
                    self.heard = true;
                    self.name = MODELS.iter().find(|m| m.0 == b[1]).map(|m| m.1).or(self.name);
                    let of = |percent, charging| Some(Battery { percent, charging, millivolts: None, from_voltage: false });
                    match (b[2], b[3], b[4]) {
                        (BATTERY, 2, _) => self.last = of(Some(100), false),
                        // Na tomada o mouse não informa a carga; mostrar um número seria inventar.
                        (BATTERY, 3, _) => self.last = of(None, true),
                        (BATTERY, _, p @ 1..=100) => self.last = of(Some(p), false),
                        _ => {}
                    }
                    wait = 1;
                }
                Ok(_) => wait = 1,
                Err(Error::Timeout) => return Ok(()),
                Err(e) => return Err(e),
            }
        }
    }
}

impl Driver for Delux {
    fn family(&self) -> &'static str {
        "delux"
    }
    fn info(&mut self) -> Result<Info> {
        self.listen()?;
        Ok(Info { name: self.name.map(Into::into), ..Default::default() })
    }
    fn battery(&mut self) -> Result<Option<Battery>> {
        self.listen()?;
        Ok(self.last)
    }
    fn controls(&mut self) -> Result<Vec<Control>> {
        Ok(vec![])
    }
    fn set(&mut self, id: &str, _: &Value) -> Result<()> {
        Err(Error::Unsupported(id.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;

    #[test]
    fn model_and_charge_come_from_the_mouse() {
        let (o, i, h) = sim::delux(0xFA60);
        let mut d = Delux::open(&i, &o).unwrap();
        assert_eq!((d.info().unwrap().name, d.battery().unwrap()), (None, None));
        o.push(&[3, 0x3D, 0x40, 1, 64]);
        assert_eq!(d.info().unwrap().name.as_deref(), Some("M900 Pro"));
        let b = d.battery().unwrap().unwrap();
        assert_eq!((b.percent, b.charging), (Some(64), false));
        // Aviso de troca de DPI e carga fora da faixa não mudam a bateria.
        o.push(&[3, 0x3D, 0x10, 2, 0]);
        o.push(&[3, 0x3D, 0x40, 1, 0]);
        assert_eq!(d.battery().unwrap().unwrap().percent, Some(64));
        o.push(&[3, 0x3D, 0x40, 3, 64]);
        let b = d.battery().unwrap().unwrap();
        assert_eq!((b.percent, b.charging), (None, true));
        o.push(&[3, 0x3D, 0x40, 2, 0]);
        assert_eq!(d.battery().unwrap().unwrap().percent, Some(100));
        assert_eq!(h.lock().sent, 0, "nada é enviado a este mouse");
    }

    #[test]
    fn every_model_is_in_the_catalog() {
        let c = chico_core::catalog::Catalog::embedded();
        for (_, n) in MODELS {
            assert!(c.lookup(0x1D57, 0xFA60).iter().any(|e| e.vendor == "delux" && e.name == n), "{n}");
        }
    }
}
