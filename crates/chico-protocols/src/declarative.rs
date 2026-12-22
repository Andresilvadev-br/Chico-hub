//! Protocolos simples descritos em JSON: comandos fixos, sem código novo no aplicativo.
use crate::{Driver, HidIo, HidOpener, pick};
use chico_core::control::{Access, Choice, Control, ControlType};
use chico_core::model::{Battery, HidIface};
use chico_core::{Error, Result, tr};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

#[derive(Deserialize)]
struct Spec {
    usage_page: u16,
    report_len: usize,
    #[serde(default)]
    reads: BTreeMap<String, Read>,
    battery: Option<Bat>,
    #[serde(default)]
    controls: Vec<Ctl>,
}
#[derive(Deserialize, Clone)]
struct Read {
    send: Vec<String>,
    expect: String,
    #[serde(default = "second")]
    timeout: u64,
}
fn second() -> u64 {
    1000
}
#[derive(Deserialize)]
struct Bat {
    read: String,
    percent: usize,
    charging_at: Option<usize>,
    #[serde(default)]
    charging_values: Vec<u8>,
}
#[derive(Deserialize)]
struct Ctl {
    id: String,
    group: String,
    label: String,
    #[serde(default)]
    help: String,
    read: Option<String>,
    at: Option<usize>,
    /// [rótulo, bytes, valor lido]
    options: Vec<Opt>,
}
#[derive(Deserialize)]
struct Opt(String, String, #[serde(default)] Option<u8>);

pub struct Declarative {
    io: Box<dyn HidIo>,
    spec: Spec,
}

fn bytes(s: &str) -> Result<Vec<u8>> {
    let v: Option<Vec<u8>> =
        s.split_whitespace().map(|b| if b.len() == 2 { u8::from_str_radix(b, 16).ok() } else { None }).collect();
    v.filter(|v| !v.is_empty()).ok_or_else(|| Error::Invalid(format!("comando inválido no pacote: {s:?}")))
}

impl Declarative {
    pub fn open(p: &BTreeMap<String, Value>, ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Declarative> {
        let spec: Spec = serde_json::from_value(serde_json::to_value(p)?)?;
        check(&spec)?;
        let i = pick(ifaces, "HID", |i| i.usage_page == spec.usage_page)?;
        Ok(Declarative { io: opener.open(i)?, spec })
    }
    fn send(&mut self, cmd: &str) -> Result<()> {
        let mut m = bytes(cmd)?;
        m.resize(self.spec.report_len, 0);
        self.io.write(&m)
    }
    fn read(&mut self, name: &str) -> Result<Vec<u8>> {
        let r = self.spec.reads[name].clone();
        for c in &r.send {
            self.send(c)?;
        }
        let expect = bytes(&r.expect)?;
        let end = Instant::now() + Duration::from_millis(r.timeout);
        let mut b = vec![0u8; self.spec.report_len.max(64)];
        loop {
            let left = end.saturating_duration_since(Instant::now()).as_millis() as i32;
            if left <= 0 {
                return Err(Error::Timeout);
            }
            let n = self.io.read(&mut b, left)?;
            if b[..n].starts_with(&expect) {
                return Ok(b[..n].to_vec());
            }
        }
    }
}

/// Tudo é conferido antes de abrir o aparelho: um pacote malformado nunca chega a enviar bytes.
fn check(s: &Spec) -> Result<()> {
    let bad = |m: &str| Err(Error::Invalid(format!("{}: {m}", tr("pacote de dispositivo inválido"))));
    if s.usage_page < 0xFF00 || !(8..=1024).contains(&s.report_len) {
        return bad("interface");
    }
    for r in s.reads.values() {
        for c in r.send.iter().chain([&r.expect]) {
            if bytes(c)?.len() > s.report_len {
                return bad("tamanho");
            }
        }
    }
    for c in &s.controls {
        if c.options.is_empty() || c.read.is_some() != c.at.is_some() {
            return bad(&c.id);
        }
        for o in &c.options {
            if bytes(&o.1)?.len() > s.report_len {
                return bad(&c.id);
            }
        }
    }
    let names = s.controls.iter().filter_map(|c| c.read.as_ref()).chain(s.battery.iter().map(|b| &b.read));
    for n in names {
        if !s.reads.contains_key(n) {
            return bad(n);
        }
    }
    Ok(())
}

impl Driver for Declarative {
    fn family(&self) -> &'static str {
        "declarative"
    }
    fn battery(&mut self) -> Result<Option<Battery>> {
        let Some(b) = &self.spec.battery else { return Ok(None) };
        let (name, p, at, on) = (b.read.clone(), b.percent, b.charging_at, b.charging_values.clone());
        let r = self.read(&name)?;
        let percent = r.get(p).copied().filter(|p| *p <= 100);
        let charging = at.and_then(|i| r.get(i)).is_some_and(|v| on.contains(v));
        if percent.is_none() && !charging {
            return Err(Error::Device(tr("resposta corrompida do dispositivo").into()));
        }
        Ok(Some(Battery { percent, charging, millivolts: None, from_voltage: false }))
    }
    fn controls(&mut self) -> Result<Vec<Control>> {
        let mut cache: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        let names: Vec<String> = self.spec.controls.iter().filter_map(|c| c.read.clone()).collect();
        for n in names {
            if let std::collections::btree_map::Entry::Vacant(e) = cache.entry(n.clone()) {
                e.insert(self.read(&n)?);
            }
        }
        Ok(self
            .spec
            .controls
            .iter()
            .map(|c| {
                let options = c.options.iter().enumerate().map(|(i, o)| Choice::new(i, o.0.as_str())).collect();
                let now = c.read.as_ref().zip(c.at).and_then(|(r, at)| cache[r].get(at).copied());
                let value = now.and_then(|n| c.options.iter().position(|o| o.2 == Some(n)));
                let k = Control::new(&c.id, &c.group, &c.label, &c.help, ControlType::Choice { options }, serde_json::json!(value));
                if c.read.is_some() {
                    k
                } else {
                    k.access(Access::Write).note(tr("O headset não informa o valor atual deste ajuste."))
                }
            })
            .collect())
    }
    fn set(&mut self, id: &str, v: &Value) -> Result<()> {
        let c = self.spec.controls.iter().find(|c| c.id == id).ok_or_else(|| Error::Unsupported(id.into()))?;
        let cmd = v.as_u64().and_then(|i| c.options.get(i as usize)).map(|o| o.1.clone());
        self.send(&cmd.ok_or_else(|| Error::invalid(id))?)?;
        std::thread::sleep(Duration::from_millis(30));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;
    use serde_json::json;

    #[test]
    fn catalog_entry_drives_the_device() {
        let (o, i, p, _) = sim::neptune();
        let mut d = Declarative::open(&p, &i, &o).unwrap();
        assert_eq!(d.battery().unwrap().unwrap().percent, Some(55));
        d.set("sleep", &json!(2)).unwrap();
        d.set("eq_preset", &json!(1)).unwrap();
        let c = d.controls().unwrap();
        let v = |id: &str| c.iter().find(|c| c.id == id).unwrap().value.clone();
        assert_eq!((v("sleep"), v("eq_preset"), v("sidetone")), (json!(2), json!(1), Value::Null));
    }

    #[test]
    fn malformed_pack_never_opens_the_device() {
        let (o, i, p, st) = sim::neptune();
        for (k, v) in [("usage_page", json!(1)), ("report_len", json!(2)), ("reads", json!({})), ("reads", json!({"status":{"send":["zz"],"expect":"55"}}))] {
            let mut bad = p.clone();
            bad.insert(k.into(), v);
            assert!(Declarative::open(&bad, &i, &o).is_err(), "{k}");
        }
        assert!(st.lock().sent.is_empty());
    }
}
