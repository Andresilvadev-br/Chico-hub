//! Mouses Delux da plataforma 1D57.
//!
//! Fonte: programa oficial da Delux (DELUX.exe 2025). A cada poucos segundos o mouse manda, na coleção HID
//! de página 0x0A, o relatório `03 <modelo> 40 <estado> <carga>`. Os ajustes do M900 Pro são três pacotes
//! (sensor, energia e taxa) conferidos byte a byte com o que as rotinas do programa oficial montam.
//! O M900 Pro existe com quatro códigos, cada um com sua montagem (`Kind`). Para os outros modelos, que
//! usam pacotes parecidos mas não iguais, nada é enviado.
use crate::{Driver, HidIo, HidOpener, Info, help, param_str, pick, rate_choices};
use chico_core::control::{Access, Choice, Control, ControlType, DpiConfig, DpiStage, Rgb};
use chico_core::model::{Battery, HidIface};
use chico_core::{Error, Result, tr};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const EVENT: u8 = 3;
const STAGE: u8 = 0x10;
const RATE: u8 = 0x20;
const BATTERY: u8 = 0x40;
/// Dois modelos mais novos avisam a carga por este número.
const BATTERY_B: u8 = 0x41;
const ACK: u8 = 0x50;
/// Perfil 1 de 1: o programa oficial manda isto antes de cada gravação.
const PROFILE: [u8; 10] = [0x0C, 0x0A, 1, 0xFE, 1, 0xFE, 0, 0, 0, 0];

const SENSOR: usize = 0;
const POWER: usize = 1;
const POLLING: usize = 2;

/// Diferenças entre os M900 Pro na montagem dos pacotes e nos valores de fábrica.
#[derive(Clone, Copy)]
struct Kind {
    /// Último byte do pacote do sensor antes da soma.
    tail: u8,
    /// Altura, Ripple, ângulo e Motion Sync em um byte cada, sem modo do sensor.
    flat: bool,
    /// Efeito de luz de fábrica, que viaja no pacote de energia.
    light: u8,
    /// Uma taxa só, para cabo e sem fio, com numeração própria.
    one_rate: bool,
    debounce: u32,
    debounce_max: u32,
    sleep_max: u32,
    ripple: bool,
}
const PRO: Kind = Kind { tail: 3, flat: false, light: 0x70, one_rate: false, debounce: 3, debounce_max: 50, sleep_max: 60, ripple: true };
fn kind(code: u8) -> Option<Kind> {
    match code {
        0x3D => Some(PRO),
        0x50 => Some(Kind { tail: 2, light: 0, debounce: 6, ..PRO }),
        0x3F => Some(Kind { flat: true, ..PRO }),
        0x30 => Some(Kind { flat: true, light: 0, one_rate: true, debounce_max: 25, sleep_max: 20, ripple: false, ..PRO }),
        _ => None,
    }
}
/// Numeração das taxas do modelo 0x30, na ordem de `HZ`.
const ONE_RATE: [u8; 7] = [0x20, 0x10, 0x08, 0x04, 0x02, 0x01, 0x40];
/// O programa oficial dá o mouse por ausente depois deste tempo sem aviso.
const AWAKE: Duration = Duration::from_secs(6);
const HZ: [u32; 7] = [125, 250, 500, 1000, 2000, 4000, 8000];
/// Ordem em que o firmware numera os modos. O 2 existe no programa oficial, mas fica escondido.
const MODES: [&str; 4] = ["high", "low", "office", "gaming"];
/// Níveis e cores de fábrica no programa oficial; os dois últimos níveis vêm desligados.
const STAGES: [(u16, Rgb); 8] = [
    (400, Rgb(255, 0, 0)),
    (800, Rgb(0, 255, 0)),
    (1200, Rgb(0, 0, 255)),
    (1600, Rgb(255, 0, 255)),
    (3200, Rgb(255, 255, 0)),
    (5000, Rgb(255, 255, 255)),
    (0, Rgb(255, 64, 0)),
    (0, Rgb(255, 255, 255)),
];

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

#[derive(Debug, Clone, Copy, PartialEq)]
enum Link {
    Cable,
    /// Receptor de 1000 Hz: repete o pacote até o mouse confirmar.
    Dongle,
    /// Receptor de 8000 Hz: o pacote vai dentro de um relatório de saída.
    Dongle8k,
}

pub struct Delux {
    events: Box<dyn HidIo>,
    /// Canal por onde os ajustes são enviados ou o motivo de não haver.
    cmd: std::result::Result<(Link, Box<dyn HidIo>), String>,
    code: Option<u8>,
    last: Option<Battery>,
    heard: Option<Instant>,
    ack: Option<u8>,
    /// Avisos do mouse mais novos que a última gravação.
    stage: Option<u8>,
    rate: Option<u8>,
    known: Map<String, Value>,
    sent: [Option<Vec<u8>>; 3],
    begun: bool,
}

impl Delux {
    pub fn open(p: &BTreeMap<String, Value>, ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Delux> {
        let ev = pick(ifaces, "Delux", is_event)?;
        let own = |i: &&HidIface| (i.vid, i.pid) == (ev.vid, ev.pid);
        let on = |link, page, usage| match ifaces.iter().filter(own).find(|i| (i.usage_page, i.usage) == (page, usage)) {
            Some(i) => opener.open(i).map(|io| (link, io)).map_err(|e| format!("{} {e}", tr("O canal de ajustes do mouse não abriu."))),
            None => {
                let seen: Vec<String> = ifaces.iter().filter(own).map(|i| format!("{:04X}/{:04X}", i.usage_page, i.usage)).collect();
                Err(format!("{} {}", tr("O Windows não mostra o canal de ajustes deste mouse. Canais vistos:"), seen.join(", ")))
            }
        };
        let cmd = match ev.pid {
            0xFA24 | 0x2250 | 0xFA26 | 0xFA73 => on(Link::Cable, 0x0B, 0),
            0xFA60 => on(Link::Dongle, 0x0B, 0),
            0xFA65 => on(Link::Dongle8k, 0xFF00, 1),
            _ => Err(tr("Este número USB ainda não tem o canal de ajustes conhecido.").into()),
        };
        // Versões antigas guardavam só o nome; ele basta quando pertence a um código só.
        let named = param_str(p, "told").and_then(|n| {
            let mut all = MODELS.iter().filter(|m| m.1 == n);
            all.next().filter(|_| all.next().is_none()).map(|m| m.0)
        });
        Ok(Delux {
            events: opener.open(ev)?,
            cmd,
            code: p.get("told_code").and_then(|v| v.as_u64()).map(|c| c as u8).or(named),
            last: None,
            heard: None,
            ack: None,
            stage: None,
            rate: None,
            known: Map::new(),
            sent: Default::default(),
            begun: false,
        })
    }

    fn name(&self) -> Option<&'static str> {
        MODELS.iter().find(|m| Some(m.0) == self.code).map(|m| m.1)
    }

    /// Lê tudo o que o mouse já mandou. Só espera enquanto ele ainda não disse nada.
    fn listen(&mut self) -> Result<()> {
        let wait = if self.heard.is_some() { 1 } else { 400 };
        self.drain(wait).map(|_| ())
    }

    /// Espera até `wait` pelo primeiro aviso e lê os que já estiverem na fila. Diz se algum chegou.
    fn drain(&mut self, mut wait: i32) -> Result<bool> {
        let mut b = [0u8; 64];
        let mut any = false;
        loop {
            match self.events.read(&mut b, wait) {
                Ok(n) if n >= 5 && b[0] == EVENT => {
                    any = true;
                    self.heard = Some(Instant::now());
                    if matches!(b[2], STAGE | RATE | BATTERY | BATTERY_B) {
                        self.code = Some(b[1]);
                    }
                    let of = |percent, charging| Some(Battery { percent, charging, millivolts: None, from_voltage: false });
                    match (b[2], b[3], b[4]) {
                        (BATTERY | BATTERY_B, 2, _) => self.last = of(Some(100), false),
                        // Na tomada o mouse não informa a carga; mostrar um número seria inventar.
                        (BATTERY | BATTERY_B, 3, _) => self.last = of(None, true),
                        (BATTERY | BATTERY_B, _, p @ 1..=100) => self.last = of(Some(p), false),
                        (STAGE, n @ 1..=8, _) => self.stage = Some(n - 1),
                        (RATE, n, _) => self.rate = Some(n),
                        (ACK, n, _) => self.ack = Some(n),
                        _ => {}
                    }
                    wait = 1;
                }
                Ok(_) => wait = 1,
                Err(Error::Timeout) => return Ok(any),
                Err(e) => return Err(e),
            }
        }
    }

    /// Só o próprio mouse, pelo código que ele manda, libera os ajustes.
    fn kind(&self) -> Option<Kind> {
        self.code.and_then(kind)
    }

    /// Sem fio, um pacote mandado com o mouse dormindo se perde em silêncio.
    fn awake(&mut self) -> Result<()> {
        let recent = self.heard.is_some_and(|t| t.elapsed() < AWAKE);
        self.drain(1)?;
        if recent || matches!(self.cmd, Ok((Link::Cable, _))) || self.drain(ms(6500) as i32)? {
            return Ok(());
        }
        Err(Error::invalid(tr("O mouse está dormindo ou desligado. Mexa nele e aplique de novo.")))
    }

    /// Resposta do mouse ao pacote que acabou de sair; zero é aceito.
    fn answer(&mut self) -> Result<Option<u8>> {
        let end = Instant::now() + Duration::from_millis(ms(500));
        while self.ack.is_none() {
            let left = end.saturating_duration_since(Instant::now()).as_millis() as i32;
            if left == 0 || !self.drain(left)? && Instant::now() >= end {
                break;
            }
        }
        Ok(self.ack)
    }

    fn send(&mut self, packet: &[u8]) -> Result<()> {
        let code = self.code;
        self.awake()?;
        if self.code != code {
            return Err(Error::invalid(tr("Outro mouse respondeu neste receptor. Abra a página de novo antes de aplicar.")));
        }
        let link = self.cmd.as_ref().map(|c| c.0).map_err(|e| Error::Device(e.clone()))?;
        let tries = match link {
            Link::Cable => 1,
            Link::Dongle => 10,
            Link::Dongle8k => 3,
        };
        for _ in 0..tries {
            self.ack = None;
            let io = &mut self.cmd.as_mut().map_err(|e| Error::Device(e.clone()))?.1;
            match link {
                Link::Dongle8k => io.write(&envelope(packet))?,
                _ => io.send_feature(packet)?,
            }
            match (link, self.answer()?) {
                (_, Some(0)) | (Link::Cable | Link::Dongle8k, None) => return Ok(()),
                _ => {}
            }
        }
        Err(Error::invalid(tr("O mouse não confirmou a mudança. Mexa nele e aplique de novo.")))
    }

    fn get(&self, id: &str) -> Result<&Value> {
        self.known.get(id).ok_or_else(|| {
            Error::invalid(tr("Este mouse recebe os ajustes em conjunto. Aplique uma vez todos os valores pela página do mouse."))
        })
    }
    fn flag(&self, id: &str) -> Result<u8> {
        Ok((self.get(id)? == true) as u8)
    }
    fn num(&self, id: &str) -> Result<u32> {
        Ok(self.get(id)?.as_u64().unwrap_or(0) as u32)
    }
    fn hz(&self, id: &str) -> Result<u8> {
        let v = self.num(id)?;
        HZ.iter().position(|h| *h == v).map(|i| i as u8 + 1).ok_or_else(|| Error::Invalid(id.into()))
    }

    fn sensor(&self, k: Kind) -> Result<Vec<u8>> {
        let c: DpiConfig = serde_json::from_value(self.get("dpi")?.clone())?;
        let mut p = vec![0u8; 0x38];
        p[..3].copy_from_slice(&[4, 0x38, 1]);
        let (lod, ripple, angle, motion) = (self.num("lod")? as u8 - 1, self.flag("ripple")?, self.flag("angle_snap")?, self.flag("motion_sync")?);
        p[5] = ((1u16 << c.stages.len()) - 1) as u8;
        if k.flat {
            (p[3], p[4], p[6], p[7]) = (lod, ripple, angle, motion);
        } else {
            let mode = self.get("sensor_mode")?;
            (p[3], p[4]) = (lod << 4 | ripple, angle << 4 | motion);
            p[6] = MODES.iter().position(|m| mode == m).ok_or_else(|| Error::Invalid("sensor_mode".into()))? as u8;
        }
        for (i, (dpi, color)) in STAGES.iter().enumerate() {
            let s = c.stages.get(i);
            if let Some(code) = (s.map_or(*dpi, |s| s.x) / 50).checked_sub(1) {
                (p[8 + i], p[16 + i]) = (code as u8, (code >> 8) as u8);
            }
            let Rgb(r, g, b) = s.and_then(|s| s.color).unwrap_or(*color);
            p[25 + i * 3..28 + i * 3].copy_from_slice(&[r, g, b]);
        }
        p[24] = c.active + 1;
        p[49] = k.tail;
        let s = sum(&p[3..50]);
        p[50..52].copy_from_slice(&s);
        Ok(p)
    }

    /// Repouso e tempo de clique dividem o pacote com a iluminação, que este modelo não tem: vai a de fábrica.
    fn power(&self, k: Kind) -> Result<Vec<u8>> {
        let sleep = self.num("sleep")? as u8;
        let mut p = vec![5, 0x0F, 1, k.light, sleep & 0xF0 | 3, sleep << 4 | 8, 0, 0, 0xFF];
        p.extend([(self.num("rest")? / 30) as u8, self.num("debounce")? as u8]);
        let s = sum(&p[3..]);
        p.extend(s);
        p.extend([0, 0]);
        Ok(p)
    }

    fn polling(&self, k: Kind) -> Result<Vec<u8>> {
        if k.one_rate {
            let v = ONE_RATE[self.hz("polling_rate")? as usize - 1];
            return Ok(vec![6, 9, 1, v, !v, 0, 0, 0, 0]);
        }
        let (air, cable) = (self.hz("polling_rate")?, self.hz("cable_rate")?);
        if air > 4 && !k.flat && self.get("sensor_mode")? != "gaming" {
            return Err(Error::invalid(tr("Acima de 1000 Hz o mouse exige o modo Jogo.")));
        }
        let v = air << 4 | cable;
        Ok(vec![6, 9, 1, v, !v, 0, 0, 0, 0])
    }
}

fn ms(v: u64) -> u64 {
    if cfg!(test) || cfg!(feature = "sim") { v / 100 } else { v }
}

fn sum(b: &[u8]) -> [u8; 2] {
    b.iter().map(|b| *b as u16).sum::<u16>().to_be_bytes()
}

/// Relatório de saída 4 do receptor de 8000 Hz: tamanho, zero, pacote e soma de tudo o que veio antes.
fn envelope(p: &[u8]) -> Vec<u8> {
    let mut e = vec![4, p.len() as u8 + 5, 0];
    e.extend(p);
    let s = sum(&e);
    e.extend(s);
    e.resize(65, 0);
    e
}

impl Driver for Delux {
    fn family(&self) -> &'static str {
        "delux"
    }
    fn info(&mut self) -> Result<Info> {
        self.listen()?;
        Ok(Info { name: self.name().map(Into::into), code: self.code, ..Default::default() })
    }
    fn battery(&mut self) -> Result<Option<Battery>> {
        self.listen()?;
        Ok(self.last)
    }
    fn recall(&mut self, values: &Map<String, Value>) {
        self.known = values.clone();
        self.sent = Default::default();
        self.begun = false;
    }
    fn trouble(&self) -> Option<String> {
        match (self.code, self.kind(), &self.cmd) {
            (None, ..) => Some(tr("O mouse ainda não se apresentou. Mexa nele por alguns segundos.").into()),
            (Some(c), None, _) => Some(match self.name() {
                Some(n) => tr("O mouse diz que é um {n} (código {c}). Os ajustes desse modelo ainda não estão no CHICO HUB.").replace("{n}", n).replace("{c}", &format!("{c:02X}")),
                None => tr("O mouse se apresenta com o código {c}, que o CHICO HUB ainda não conhece.").replace("{c}", &format!("{c:02X}")),
            }),
            (.., Err(e)) => Some(e.clone()),
            _ => None,
        }
    }
    /// O mouse não deixa ler o que tem gravado. Só conta, na hora, a troca de nível de DPI e de taxa.
    fn controls(&mut self) -> Result<Vec<Control>> {
        self.listen()?;
        let Some(k) = self.kind() else { return Ok(vec![]) };
        // O erro encerra a sessão, e a próxima tentativa abre o canal de novo.
        let link = self.cmd.as_ref().map(|c| c.0).map_err(|e| Error::Device(e.clone()))?;
        let blind = |id: &str, group: &str, label: &str, help: &str, ty: ControlType, factory: Value| {
            Control::new(id, group, label, help, ty, Value::Null).access(Access::Write).factory(factory)
        };
        let toggle = || ControlType::Toggle;
        let choice = |o: &[(Value, &str)]| ControlType::Choice { options: o.iter().map(|(v, l)| Choice::new(v.clone(), *l)).collect() };
        let range = |min, max, step, unit: &str| ControlType::Range { min, max, step, unit: unit.into() };
        let stages: Vec<DpiStage> = STAGES[..6].iter().map(|(d, c)| DpiStage { x: *d, y: *d, color: Some(*c) }).collect();
        let ty = ControlType::DpiStages { min: 50, max: 26_000, step: 50, max_stages: 8, min_stages: 1, xy: false, colors: true };
        let mut dpi = blind("dpi", "sensor", "DPI", help::DPI, ty, json!(DpiConfig { active: 1, stages }));
        if let (Some(n), Some(Ok(mut c))) = (self.stage, self.known.get("dpi").map(|v| serde_json::from_value::<DpiConfig>(v.clone())))
            && (n as usize) < c.stages.len()
        {
            c.active = n;
            dpi.value = json!(c);
        }
        let modes = [(json!("high"), tr("Alto desempenho")), (json!("low"), tr("Economia")), (json!("gaming"), tr("Jogo"))];
        let limit = if k.flat { tr("Acima de 1000 Hz só com o receptor de 8000 Hz.") } else { tr("Acima de 1000 Hz só com o receptor de 8000 Hz e o modo Jogo.") };
        let air = if k.one_rate { tr("Taxa de resposta") } else { tr("Taxa de resposta sem fio") };
        let mut rate = [
            blind("polling_rate", "sensor", air, help::RATE, ControlType::Choice { options: rate_choices(&HZ) }, json!(8000)).note(limit),
            blind("cable_rate", "sensor", tr("Taxa de resposta no cabo"), help::RATE, ControlType::Choice { options: rate_choices(&HZ[..4]) }, json!(1000))
                .note(tr("Vale também para o receptor de 1000 Hz.")),
        ];
        if let Some(n) = self.rate {
            let (at, i) = match link {
                _ if k.one_rate => (0, ONE_RATE.iter().position(|r| *r == n)),
                Link::Dongle8k => (0, (n as usize >> 4).checked_sub(1)),
                _ => (1, (n as usize & 0x0F).checked_sub(1)),
            };
            if let Some(hz) = i.and_then(|i| HZ.get(i)) {
                rate[at].value = json!(hz);
            }
        }
        let [air, cable] = rate;
        let mut out = vec![
            dpi,
            blind("sensor_mode", "sensor", tr("Modo do sensor"), tr("Jogo mantém o sensor no máximo e gasta mais bateria. Economia faz a carga durar mais."), choice(&modes), json!("gaming")),
            air,
            cable,
            blind("lod", "sensor", tr("Distância de levantamento"), help::LOD, choice(&[(json!(1), "1 mm"), (json!(2), "2 mm")]), json!(1)),
            blind("motion_sync", "sensor", "Motion Sync", help::MOTION_SYNC, toggle(), json!(true)),
            blind("ripple", "sensor", "Ripple Control", help::RIPPLE, toggle(), json!(k.ripple)),
            blind("angle_snap", "sensor", tr("Correção de ângulo"), help::SNAP, toggle(), json!(false)),
            blind("debounce", "buttons", tr("Tempo de debounce"), help::DEBOUNCE, range(1, k.debounce_max as _, 1, "ms"), json!(k.debounce)),
            blind("rest", "power", tr("Primeiro repouso"), tr("Tempo parado até o primeiro nível de repouso, antes da suspensão."), range(30, 1800, 30, "s"), json!(60)),
            blind("sleep", "power", tr("Suspensão"), help::SLEEP, range(1, k.sleep_max as _, 1, "min"), json!(10)),
        ];
        out.retain(|c| !(k.flat && c.id == "sensor_mode" || k.one_rate && c.id == "cable_rate"));
        Ok(out)
    }
    fn set(&mut self, id: &str, v: &Value) -> Result<()> {
        let kind = self.kind().ok_or_else(|| Error::Unsupported(id.into()))?;
        self.known.insert(id.into(), v.clone());
        // Combinação que o mouse não aceita é recusada antes do primeiro pacote.
        if self.known.contains_key("polling_rate") && (kind.one_rate || self.known.contains_key("cable_rate")) {
            self.polling(kind)?;
        }
        let (k, p) = match id {
            "dpi" | "sensor_mode" | "lod" | "motion_sync" | "ripple" | "angle_snap" => (SENSOR, self.sensor(kind)?),
            "debounce" | "rest" | "sleep" => (POWER, self.power(kind)?),
            "polling_rate" | "cable_rate" => (POLLING, self.polling(kind)?),
            _ => return Err(Error::Unsupported(id.into())),
        };
        if self.sent[k].as_ref() == Some(&p) {
            return Ok(());
        }
        if !self.begun {
            self.send(&PROFILE)?;
            self.begun = true;
        }
        self.send(&p)?;
        match k {
            SENSOR => self.stage = None,
            POLLING => self.rate = None,
            _ => {}
        }
        self.sent[k] = Some(p);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;

    #[test]
    fn model_and_charge_come_from_the_mouse() {
        let (o, i, h) = sim::delux(0xFA60);
        let mut d = Delux::open(&Default::default(), &i, &o).unwrap();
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
        assert!(h.lock().sent.is_empty(), "ouvir não envia nada");
    }

    fn hex(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|x| u8::from_str_radix(x, 16).unwrap()).collect()
    }
    /// O que as rotinas do programa oficial montam com os valores de fábrica e com outros bem diferentes.
    const FACTORY: [&str; 3] = [
        "04 38 01 01 01 3f 03 00 07 0f 17 1f 3f 63 00 00 00 00 00 00 00 00 00 00 02 ff 00 00 00 ff 00 00 00 ff ff 00 ff ff ff 00 ff ff ff ff 40 00 ff ff ff 03 0f 69 00 00 00 00",
        "05 0f 01 70 03 a8 00 00 ff 02 03 02 1f 00 00",
        "06 09 01 74 8b 00 00 00 00",
    ];
    const OTHER: [&str; 3] = [
        "04 38 01 10 10 07 01 00 07 0f 00 1f 3f 63 00 00 02 00 01 00 00 00 00 00 03 11 22 33 00 ff 00 00 00 ff ff 00 ff ff ff 00 ff ff ff ff 40 00 ff ff ff 03 0e a1 00 00 00 00",
        "05 0f 01 70 13 98 00 00 ff 09 0c 02 2f 00 00",
        "06 09 01 42 bd 00 00 00 00",
    ];
    /// Os mesmos pacotes no receptor de 8000 Hz, até a soma final.
    const FACTORY_8K: [&str; 3] = [
        "04 3d 00 04 38 01 01 01 3f 03 00 07 0f 17 1f 3f 63 00 00 00 00 00 00 00 00 00 00 02 ff 00 00 00 ff 00 00 00 ff ff 00 ff ff ff 00 ff ff ff ff 40 00 ff ff ff 03 0f 69 00 00 00 00 10 5f",
        "04 14 00 05 0f 01 70 03 a8 00 00 ff 02 03 02 1f 00 00 02 6d",
        "04 0e 00 06 09 01 74 8b 00 00 00 00 01 21",
    ];

    fn factory(d: &mut Delux) -> Map<String, Value> {
        d.controls().unwrap().into_iter().map(|c| (c.id, c.factory.unwrap())).collect()
    }
    fn write(d: &mut Delux, v: &Map<String, Value>) -> Result<()> {
        d.recall(v);
        d.controls()?.iter().try_for_each(|c| d.set(&c.id, &v[&c.id]))
    }

    #[test]
    fn packets_match_the_official_program() {
        for pid in [0xFA24, 0xFA60, 0xFA65] {
            let (o, i, h) = sim::delux(pid);
            let mut d = Delux::open(&Default::default(), &i, &o).unwrap();
            o.push(&[3, 0x3D, 0x40, 1, 64]);
            let mut v = factory(&mut d);
            for c in d.controls().unwrap() {
                c.validate(&v[&c.id]).unwrap();
            }
            write(&mut d, &v).unwrap();
            let mut got = std::mem::take(&mut h.lock().sent);
            let first = got.remove(0).1;
            assert!(if pid == 0xFA65 { first.starts_with(&hex("04 0f 00 0c 0a 01 fe 01 fe 00 00 00 00 02 27")) } else { first == PROFILE });
            let sensor_rate_power = |g: [&str; 3]| [hex(g[0]), hex(g[2]), hex(g[1])];
            if pid == 0xFA65 {
                assert_eq!(got, sensor_rate_power(FACTORY_8K).map(|mut p| { p.resize(65, 0); (true, p) }));
            } else {
                assert_eq!(got, sensor_rate_power(FACTORY).map(|p| (false, p)));
            }
            v.extend(json!({
                "dpi": {"active": 2, "stages": [{"x": 26000, "y": 26000, "color": "#112233"}, {"x": 800, "y": 800}, {"x": 12850, "y": 12850}]},
                "sensor_mode": "low", "polling_rate": 1000, "cable_rate": 250, "lod": 2, "motion_sync": false, "ripple": false,
                "angle_snap": true, "debounce": 12, "rest": 270, "sleep": 25
            }).as_object().unwrap().clone());
            // O gabarito repete a cor de fábrica nos níveis sem cor e na carga dos desligados.
            write(&mut d, &v).unwrap();
            let got: Vec<Vec<u8>> = h.lock().sent.drain(..).skip(1).map(|(e, p)| if e { p[3..3 + p[1] as usize - 5].to_vec() } else { p }).collect();
            assert_eq!(got, sensor_rate_power(OTHER));
        }
    }

    /// Fábrica e outros valores (sensor, energia, taxa) dos três códigos do M900 Pro 8K.
    const EIGHT_K: [(u8, u8, [&str; 3], [&str; 3]); 3] = [
        (0x50, 0x41, [
            "04 38 01 01 01 3f 03 00 07 0f 17 1f 3f 63 00 00 00 00 00 00 00 00 00 00 02 ff 00 00 00 ff 00 00 00 ff ff 00 ff ff ff 00 ff ff ff ff 40 00 ff ff ff 02 0f 68 00 00 00 00",
            "05 0f 01 00 03 a8 00 00 ff 02 06 01 b2 00 00",
            "06 09 01 74 8b 00 00 00 00",
        ], [
            "04 38 01 10 10 07 01 00 07 0f 00 1f 3f 63 00 00 02 00 01 00 00 00 00 00 03 11 22 33 00 ff 00 00 00 ff ff 00 ff ff ff 00 ff ff ff ff 40 00 ff ff ff 02 0e a0 00 00 00 00",
            "05 0f 01 00 13 98 00 00 ff 09 0c 01 bf 00 00",
            "06 09 01 42 bd 00 00 00 00",
        ]),
        (0x3F, 0x40, [
            "04 38 01 00 01 3f 00 01 07 0f 17 1f 3f 63 00 00 00 00 00 00 00 00 00 00 02 ff 00 00 00 ff 00 00 00 ff ff 00 ff ff ff 00 ff ff ff ff 40 00 ff ff ff 03 0f 66 00 00 00 00",
            "05 0f 01 70 03 a8 00 00 ff 02 03 02 1f 00 00",
            "06 09 01 74 8b 00 00 00 00",
        ], [
            "04 38 01 01 00 07 01 00 07 0f 00 1f 3f 63 00 00 02 00 01 00 00 00 00 00 03 11 22 33 00 ff 00 00 00 ff ff 00 ff ff ff 00 ff ff ff ff 40 00 ff ff ff 03 0e 82 00 00 00 00",
            "05 0f 01 70 13 98 00 00 ff 09 0c 02 2f 00 00",
            "06 09 01 42 bd 00 00 00 00",
        ]),
        (0x30, 0x40, [
            "04 38 01 00 00 3f 00 01 07 0f 17 1f 3f 63 00 00 00 00 00 00 00 00 00 00 02 ff 00 00 00 ff 00 00 00 ff ff 00 ff ff ff 00 ff ff ff ff 40 00 ff ff ff 03 0f 65 00 00 00 00",
            "05 0f 01 00 03 a8 00 00 ff 02 03 01 af 00 00",
            "06 09 01 40 bf 00 00 00 00",
        ], [
            "04 38 01 01 01 07 01 00 07 0f 00 1f 3f 63 00 00 02 00 01 00 00 00 00 00 03 11 22 33 00 ff 00 00 00 ff ff 00 ff ff ff 00 ff ff ff ff 40 00 ff ff ff 03 0e 83 00 00 00 00",
            "05 0f 01 00 13 18 00 00 ff 09 0c 01 3f 00 00",
            "06 09 01 10 ef 00 00 00 00",
        ]),
    ];

    #[test]
    fn eight_k_models_match_the_official_program() {
        for (code, battery, first, other) in EIGHT_K {
            let (o, i, h) = sim::delux(0xFA65);
            let mut d = Delux::open(&Default::default(), &i, &o).unwrap();
            o.push(&[3, code, battery, 1, 64]);
            assert_eq!(d.battery().unwrap().unwrap().percent, Some(64));
            let old = code == 0x30;
            let mut v = factory(&mut d);
            assert_eq!((v.contains_key("sensor_mode"), v.contains_key("cable_rate"), d.trouble()), (code == 0x50, !old, None));
            let mut check = |v: &Map<String, Value>, want: [&str; 3]| {
                for c in d.controls().unwrap() {
                    c.validate(&v[&c.id]).unwrap();
                }
                write(&mut d, v).unwrap();
                let got: Vec<Vec<u8>> = h.lock().sent.drain(..).map(|(_, p)| p[3..3 + p[1] as usize - 5].to_vec()).collect();
                assert_eq!(got, [PROFILE.to_vec(), hex(want[0]), hex(want[2]), hex(want[1])], "{code:02X}");
            };
            check(&v, first);
            v.extend(json!({
                "dpi": {"active": 2, "stages": [{"x": 26000, "y": 26000, "color": "#112233"}, {"x": 800, "y": 800}, {"x": 12850, "y": 12850}]},
                "sensor_mode": "low", "polling_rate": if old { 250 } else { 1000 }, "cable_rate": 250, "lod": 2, "motion_sync": false, "ripple": old,
                "angle_snap": true, "debounce": 12, "rest": 270, "sleep": if old { 17 } else { 25 }
            }).as_object().unwrap().clone());
            check(&v, other);
        }
    }

    #[test]
    fn another_model_answering_stops_the_write() {
        let (o, i, h) = sim::delux(0xFA65);
        let mut d = Delux::open(&Default::default(), &i, &o).unwrap();
        o.push(&[3, 0x3D, 0x40, 1, 64]);
        let v = factory(&mut d);
        d.recall(&v);
        o.push(&[3, 0x3F, 0x40, 1, 64]);
        assert!(d.set("lod", &json!(1)).is_err() && h.lock().sent.is_empty());
    }

    #[test]
    fn missing_channel_is_explained() {
        let (o, mut i, _) = sim::delux(0xFA65);
        i.retain(|i| i.usage_page != 0xFF00);
        let mut d = Delux::open(&BTreeMap::from([("told_code".into(), json!(0x3F))]), &i, &o).unwrap();
        assert!(d.controls().is_err() && d.trouble().unwrap().contains("000A/0000"));
    }

    #[test]
    fn nothing_leaves_without_a_complete_and_accepted_request() {
        let (o, i, h) = sim::delux(0xFA65);
        let mut d = Delux::open(&Default::default(), &i, &o).unwrap();
        // Calado ou de outro modelo: sem ajustes.
        assert!(d.controls().unwrap().is_empty());
        assert!(d.trouble().unwrap().contains("Mexa nele"));
        o.push(&[3, 0x32, 0x40, 1, 64]);
        assert!(d.controls().unwrap().is_empty() && d.set("lod", &json!(1)).is_err());
        assert!(d.trouble().unwrap().contains("M800 Pro (código 32)"));
        o.push(&[3, 0x77, 0x40, 1, 64]);
        assert!(d.controls().unwrap().is_empty() && d.trouble().unwrap().contains("código 77"));
        o.push(&[3, 0x3D, 0x40, 1, 64]);
        let mut v = factory(&mut d);
        d.recall(&Map::new());
        assert!(d.set("lod", &json!(1)).is_err(), "o resto do pacote seria inventado");
        v.insert("sensor_mode".into(), json!("low"));
        assert!(write(&mut d, &v).is_err(), "8000 Hz fora do modo Jogo");
        assert!(h.lock().sent.is_empty());
        // Dormindo: o pacote se perderia.
        v.insert("polling_rate".into(), json!(1000));
        d.heard = Instant::now().checked_sub(AWAKE);
        assert!(write(&mut d, &v).is_err() && h.lock().sent.is_empty());
        // Recusa informada pelo mouse.
        h.lock().ack = Some(1);
        o.push(&[3, 0x3D, 0x40, 1, 64]);
        d.listen().unwrap();
        assert!(write(&mut d, &v).is_err());
    }

    #[test]
    fn changes_made_on_the_mouse_are_followed() {
        let (o, i, _) = sim::delux(0xFA65);
        let mut d = Delux::open(&BTreeMap::from([("told".into(), json!("M900 Pro"))]), &i, &o).unwrap();
        let v = factory(&mut d);
        d.recall(&v);
        o.push(&[3, 0x3D, 0x10, 4, 0]);
        o.push(&[3, 0x3D, 0x20, 0x44, 0]);
        let c = d.controls().unwrap();
        let of = |id: &str| c.iter().find(|c| c.id == id).unwrap().value.clone();
        assert_eq!((&of("dpi")["active"], of("polling_rate"), of("cable_rate")), (&json!(3), json!(1000), Value::Null));
    }

    #[test]
    fn every_model_is_in_the_catalog() {
        let c = chico_core::catalog::Catalog::embedded();
        for (_, n) in MODELS {
            assert!(c.lookup(0x1D57, 0xFA60).iter().any(|e| e.vendor == "delux" && e.name == n), "{n}");
        }
    }
}
