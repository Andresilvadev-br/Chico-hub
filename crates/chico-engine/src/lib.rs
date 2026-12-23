//! Motor do CHICO HUB: estado, tarefas de fundo e os comandos que a interface pode chamar.
use chico_core::battery::{self, Sample};
use chico_core::catalog::{Catalog, Protocol, level};
use chico_core::control::{Access, Choice, Control, ControlType, Size};
use chico_core::model::*;
use chico_core::profile::{self, GLOBAL, Profile, Running};
use chico_core::settings::Settings;
use chico_core::store::Store;
use chico_core::{Error, Result, now_ms, tr};
use chico_platform::{Change, InputEvent, Mode, ScreenChange, System, mccs};
use chico_protocols::{Driver, RECEIVER_FAMILY, hidpp};
use parking_lot::Mutex;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering::Relaxed};
use std::time::Duration;

mod audio;
mod drivers;
pub mod group;

pub type Emit = Box<dyn Fn(&str, Value) + Send + Sync>;

/// Como falar com um aparelho.
#[derive(Clone, PartialEq)]
struct Bind {
    protocol: Protocol,
    ifaces: Vec<HidIface>,
    slot: Option<u8>,
}
impl Bind {
    /// Mesma ligação física. O que o aparelho contou de si no caminho não encerra a conversa com ele.
    fn same(&self, new: &Bind) -> bool {
        let params = |b: &Bind| b.protocol.params.iter().filter(|(k, _)| !k.starts_with("told")).map(|(k, v)| (k.clone(), v.clone())).collect::<Vec<_>>();
        (&self.protocol.family, &self.ifaces, self.slot) == (&new.protocol.family, &new.ifaces, new.slot) && params(self) == params(new)
    }
}

type Session = Arc<Mutex<Option<Box<dyn Driver>>>>;

#[derive(Default, Clone)]
struct State {
    devices: Vec<Device>,
    /// Peças que parecem ser do próprio computador; aparecem só no Diagnóstico.
    hidden: Vec<Device>,
    controls: HashMap<String, Vec<Control>>,
    binds: HashMap<String, Bind>,
    sessions: HashMap<String, Session>,
    active: String,
    /// Perfil escolhido à mão, para onde voltar quando o jogo fecha.
    manual: String,
    focus: Vec<Running>,
}

pub struct Engine {
    sys: Arc<dyn System>,
    store: Store,
    catalog: Catalog,
    dir: PathBuf,
    emit: Emit,
    state: Mutex<State>,
    refreshing: Mutex<()>,
    transfers: drivers::Transfers,
    sends: Mutex<audio::Sends>,
    /// Leitura de som em andamento; cada uma tem a própria chave para nunca haver duas.
    metering: Mutex<Option<Arc<AtomicBool>>>,
    opened: AtomicBool,
    trial: Mutex<Option<Trial>>,
    changed_at: AtomicI64,
    pending: AtomicBool,
    generation: AtomicU64,
    pub version: String,
}

fn arg<T: DeserializeOwned>(a: &Value, k: &str) -> Result<T> {
    serde_json::from_value(a.get(k).cloned().unwrap_or(Value::Null)).map_err(|_| Error::Invalid(format!("{}: {k}", tr("parâmetro inválido"))))
}

impl Engine {
    pub fn new(sys: Arc<dyn System>, store: Store, dir: PathBuf, version: &str, emit: Emit) -> Arc<Engine> {
        let active: String = store.get("profile.active").unwrap_or_else(|| GLOBAL.into());
        Arc::new(Engine {
            sys,
            store,
            catalog: Catalog::embedded(),
            dir,
            emit,
            state: Mutex::new(State { active: active.clone(), manual: active, ..Default::default() }),
            refreshing: Mutex::new(()),
            transfers: Default::default(),
            sends: Default::default(),
            metering: Default::default(),
            opened: Default::default(),
            trial: Default::default(),
            changed_at: AtomicI64::new(0),
            pending: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            version: version.into(),
        })
    }

    /// Liga a detecção e as tarefas de fundo. Tudo é acionado por evento ou em intervalos longos.
    pub fn start(self: &Arc<Self>) {
        let e = self.clone();
        std::thread::spawn(move || {
            e.refresh();
            let _ = e.store.prune(e.settings().battery_history_days);
            let w = Arc::downgrade(&e);
            let r = e.sys.watch(Box::new(move |c| {
                let Some(e) = w.upgrade() else { return };
                match c {
                    Change::Devices => e.schedule(),
                    Change::Audio => (e.emit)("audio-changed", Value::Null),
                }
            }));
            if let Err(x) = r {
                log::error!("sem aviso de conexão: {x}");
            }
            let active = e.state.lock().active.clone();
            e.write_profile(&active);
            e.listen();
        });
        let e = self.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(if e.settings().eco { 600 } else { 300 }));
                e.poll_battery();
            }
        });
        let e = self.clone();
        std::thread::spawn(move || {
            let mut tries = BTreeMap::new();
            loop {
                std::thread::sleep(Duration::from_secs(8));
                e.wake(&mut tries);
            }
        });
        let e = self.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(2));
                e.tick();
            }
        });
    }

    /// Um aparelho gera vários avisos ao conectar; espera 600 ms de silêncio antes de ler.
    fn schedule(self: &Arc<Self>) {
        self.changed_at.store(now_ms(), Relaxed);
        if self.pending.swap(true, Relaxed) {
            return;
        }
        let e = self.clone();
        std::thread::spawn(move || {
            while now_ms() - e.changed_at.load(Relaxed) < 600 {
                std::thread::sleep(Duration::from_millis(150));
            }
            e.pending.store(false, Relaxed);
            e.refresh();
            e.listen();
        });
    }

    pub fn settings(&self) -> Settings {
        self.store.settings()
    }

    fn notify(&self, title: String, body: String) {
        (self.emit)("notify", json!({"title": title, "body": body}));
    }

    // Detecção ------------------------------------------------------------------------------------

    pub fn refresh(&self) {
        let _one = self.refreshing.lock();
        let r = self.sys.nodes().and_then(|n| Ok((n, self.sys.ifaces()?)));
        let (nodes, ifaces) = match r {
            Ok(x) => x,
            Err(e) => {
                log::error!("falha na detecção: {e}");
                (self.emit)("error", json!({"message": e.to_string()}));
                return;
            }
        };
        let (hidden, found): (Vec<_>, Vec<_>) =
            group::group(&nodes, &ifaces, &self.catalog).into_iter().partition(|f| f.internal && self.store.device_data(&f.device.id)["show"] != true);
        let monitors = self.sys.monitors(false).unwrap_or_default();

        let mut list: Vec<(Device, Option<Bind>, Option<u8>)> = vec![];
        for f in found {
            let bind = f.protocol.map(|protocol| Bind { protocol, ifaces: f.device.interfaces.clone(), slot: None });
            match &bind {
                Some(b) if b.protocol.family == RECEIVER_FAMILY => {
                    let kids = self.paired(&f.device, b);
                    if kids.is_empty() {
                        list.push((f.device, None, None));
                    }
                    list.extend(kids);
                }
                _ => list.push((f.device, bind, f.windows_battery)),
            }
        }

        // Cada aparelho responde no próprio ritmo; um lento não segura os outros.
        let old = self.state.lock().clone();
        let probed: Vec<Probe> = std::thread::scope(|s| {
            let hs: Vec<_> = list
                .into_iter()
                .map(|(d, b, wb)| {
                    let same = old.binds.get(&d.id).zip(b.as_ref()).is_some_and(|(o, n)| o.same(n));
                    let session = if same { old.sessions.get(&d.id).cloned() } else { None }.unwrap_or_default();
                    let prev = old.devices.iter().find(|o| o.id == d.id);
                    let monitors = &monitors;
                    s.spawn(move || self.probe(d, b, wb, session, prev, monitors))
                })
                .collect();
            hs.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        let mut new = State { hidden: hidden.into_iter().map(|f| f.device).collect(), ..Default::default() };
        for p in probed {
            if let Some(b) = p.bind {
                new.binds.insert(p.device.id.clone(), b);
                new.sessions.insert(p.device.id.clone(), p.session);
            }
            new.controls.insert(p.device.id.clone(), p.controls);
            new.devices.push(p.device);
        }
        let first = self.generation.fetch_add(1, Relaxed) == 0;
        if !first && self.settings().notifications.connection {
            for d in new.devices.iter().filter(|d| d.connected && !old.devices.iter().any(|o| o.id == d.id && o.connected)) {
                self.notify(d.title().into(), tr("Conectado").into());
            }
            for d in old.devices.iter().filter(|d| d.connected && !new.devices.iter().any(|o| o.id == d.id && o.connected)) {
                self.notify(d.title().into(), tr("Desconectado").into());
            }
        }
        let fresh: Vec<String> =
            new.devices.iter().filter(|d| d.connected && !old.devices.iter().any(|o| o.id == d.id && o.connected)).map(|d| d.id.clone()).collect();
        let active = {
            let mut s = self.state.lock();
            (new.active, new.manual, new.focus) = (s.active.clone(), s.manual.clone(), std::mem::take(&mut s.focus));
            *s = new;
            s.active.clone()
        };
        self.after_battery();
        self.changed();
        // Aparelho que voltou recebe de novo os ajustes do perfil em uso.
        if !first {
            self.write_devices(&active, Some(&fresh));
        }
    }

    fn changed(&self) {
        (self.emit)("snapshot", self.snapshot());
    }

    /// Aparelhos pareados a um receptor Logitech viram aparelhos próprios.
    fn paired(&self, rx: &Device, b: &Bind) -> Vec<(Device, Option<Bind>, Option<u8>)> {
        let bolt = b.protocol.params.get("bolt") == Some(&Value::Bool(true));
        let list = hidpp::paired(&b.ifaces, self.sys.opener(), bolt).unwrap_or_else(|e| {
            log::warn!("receptor {}: {e}", rx.model);
            vec![]
        });
        list.into_iter()
            .map(|p| {
                let name = p.name.clone().unwrap_or_else(|| tr("Aparelho Logitech").into());
                let entry = self.catalog.devices.iter().find(|e| e.vendor == "logitech" && e.name.eq_ignore_ascii_case(&name));
                let d = Device {
                    id: format!("r:{}:{}", rx.id, p.unit.clone().unwrap_or_else(|| p.slot.to_string())),
                    kind: p.kind.or(entry.map(|e| e.kind)).unwrap_or_default(),
                    vendor: rx.vendor.clone(),
                    model: name,
                    identification: Identification::Device,
                    vid: rx.vid,
                    pid: rx.pid,
                    driver: rx.driver.clone(),
                    connection: Connection::Wireless,
                    connected: p.online,
                    receiver: Some(rx.id.clone()),
                    protocol: Some("hidpp".into()),
                    level: CompatLevel::Blue,
                    software: rx.software.clone(),
                    interfaces: rx.interfaces.clone(),
                    instance_ids: rx.instance_ids.clone(),
                    ..Default::default()
                };
                let bind = Bind { protocol: Protocol { family: "hidpp".into(), params: Default::default() }, ifaces: b.ifaces.clone(), slot: Some(p.slot) };
                (d, Some(bind), None)
            })
            .collect()
    }

    fn open(&self, b: &Bind) -> Result<Box<dyn Driver>> {
        match b.slot {
            Some(s) => Ok(Box::new(hidpp::Hidpp::open(&b.ifaces, self.sys.opener(), s)?)),
            None => chico_protocols::open(&b.protocol, &b.ifaces, self.sys.opener()),
        }
    }

    /// Usa a sessão aberta ou abre outra. Depois de uma falha a próxima chamada recomeça do zero.
    fn session<T>(&self, b: &Bind, s: &Session, f: impl FnOnce(&mut dyn Driver) -> Result<T>) -> Result<T> {
        let mut g = s.lock();
        if g.is_none() {
            *g = Some(self.open(b)?);
        }
        let r = f(g.as_mut().unwrap().as_mut());
        if matches!(r, Err(Error::Disconnected | Error::Device(_) | Error::Timeout)) {
            *g = None;
        }
        r
    }

    fn with<T>(&self, id: &str, f: impl FnOnce(&mut dyn Driver) -> Result<T>) -> Result<T> {
        let (b, s) = {
            let st = self.state.lock();
            let b = st.binds.get(id).cloned().ok_or_else(|| Error::unsupported(tr("este aparelho não tem ajustes pelo CHICO HUB")))?;
            (b, st.sessions.get(id).cloned().unwrap_or_default())
        };
        self.session(&b, &s, f)
    }

    /// Alguns mouses só contam a bateria quando querem, a cada poucos segundos de uso. Logo depois de
    /// conectar vale esperar por esse aviso; se o mouse estiver dormindo, a leitura periódica pega depois.
    fn listen(&self) {
        let generation = self.generation.load(Relaxed);
        for _ in 0..20 {
            let quiet: Vec<(String, bool)> = {
                let s = self.state.lock();
                let wants = |d: &&Device| d.connected && d.battery.is_none() && s.binds.get(&d.id).is_some_and(|b| chico_protocols::announces(&b.protocol.family));
                let unnamed = |d: &Device| {
                    let passive = d.protocol.as_deref().is_some_and(chico_protocols::passive);
                    if passive { self.store.device_data(&d.id)["told_code"].is_null() } else { !matches!(d.identification, Identification::Device | Identification::User) }
                };
                s.devices.iter().filter(wants).map(|d| (d.id.clone(), unnamed(d))).collect()
            };
            if quiet.is_empty() || self.generation.load(Relaxed) != generation {
                return;
            }
            for (id, unnamed) in quiet {
                if !matches!(self.with(&id, |x| x.battery()), Ok(Some(_))) {
                    continue;
                }
                if unnamed {
                    // O mesmo aviso traz o modelo, e com ele os ajustes: refaz a ficha inteira.
                    return self.refresh();
                }
                self.poll_battery();
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    }

    /// Mouse sem fio dormindo não gera aviso do Windows ao acordar: o receptor já estava conectado.
    /// Pergunta só aos que faltam; quando um responde, refaz a ficha. Com todos lidos, não faz nada.
    fn wake(&self, tries: &mut BTreeMap<String, u8>) {
        let missing: Vec<(String, bool)> = {
            let s = self.state.lock();
            let blank = |d: &Device| s.controls.get(&d.id).is_none_or(|c| c.is_empty()) && d.battery.is_none();
            s.devices
                .iter()
                .filter(|d| s.binds.get(&d.id).is_some_and(|b| b.protocol.family == "hidpp" && (b.slot.is_some() || d.connected)))
                .filter(|d| !d.connected || blank(d))
                .map(|d| (d.id.clone(), d.connected))
                .collect()
        };
        // Mouse que se apresenta sozinho: pode levar minutos parado até dizer o modelo. Enquanto não houver
        // ajustes, continua ouvindo; a ficha é refeita quando eles surgem ou quando o motivo de faltarem muda.
        let bare: Vec<(String, Option<String>)> = {
            let s = self.state.lock();
            let passive = |d: &&Device| d.connected && s.binds.get(&d.id).is_some_and(|b| chico_protocols::passive(&b.protocol.family));
            let empty = |d: &&Device| s.controls.get(&d.id).is_none_or(|c| c.is_empty());
            s.devices.iter().filter(passive).filter(empty).map(|d| (d.id.clone(), d.note.clone())).collect()
        };
        for (id, note) in bare {
            let mut why = None;
            let r = self.with(&id, |x| {
                let c = x.controls();
                why = x.trouble();
                c
            });
            if r.is_ok_and(|c| !c.is_empty()) || why.is_some() && why != note {
                return self.refresh();
            }
        }
        tries.retain(|id, _| missing.iter().any(|m| &m.0 == id));
        for (id, connected) in missing {
            // Quem está ligado e mesmo assim não informa nada não é consultado para sempre.
            let n = tries.entry(id.clone()).or_default();
            if connected && *n >= 8 {
                continue;
            }
            *n = n.saturating_add(1);
            if self.with(&id, |x| x.info()).is_ok() {
                return self.refresh();
            }
        }
    }

    fn probe(&self, mut d: Device, mut bind: Option<Bind>, wb: Option<u8>, session: Session, prev: Option<&Device>, mon: &[chico_platform::Monitor]) -> Probe {
        let data = self.store.device_data(&d.id);
        d.nickname = data["nickname"].as_str().map(Into::into);
        // Aparelho fora do catálogo: tipo e modelo podem ser corrigidos por quem usa. Só muda a ficha e a
        // foto; nenhum protocolo é escolhido a partir disso.
        if d.identification == Identification::System {
            if let Ok(k) = serde_json::from_value::<DeviceKind>(data["kind"].clone()) {
                d.kind = k;
            }
            if let Some(m) = data["model"].as_str()
                && let Some(v) = self.catalog.vendors.iter().find(|v| m.to_lowercase().starts_with(&format!("{} ", v.name.to_lowercase())))
            {
                d.model = group::strip(m, &v.name);
                d.vendor = v.name.clone();
                d.software = v.software.clone();
                d.identification = Identification::User;
            }
        }
        let passive = |b: &Option<Bind>| b.as_ref().is_some_and(|b| chico_protocols::passive(&b.protocol.family));
        // O que o próprio aparelho já disse sobre si numa conexão anterior vale até ele falar de novo.
        let told = data["told"].as_str().map(str::to_string);
        if let Some(m) = data["model"].as_str().or(told.as_deref()).filter(|m| d.candidates.iter().any(|c| c == m)) {
            d.model = m.into();
            d.identification = if data["model"].is_string() { Identification::User } else { Identification::Device };
            let e = self.catalog.devices.iter().find(|e| e.name == m && Some(e.vid) == d.vid && d.pid.is_some_and(|p| e.pids.contains(&p)));
            if (bind.is_none() || passive(&bind))
                && let Some(p) = e.and_then(|e| e.protocol.clone())
            {
                d.protocol = Some(p.family.clone());
                bind = Some(Bind { protocol: p, ifaces: d.interfaces.clone(), slot: None });
            }
        }
        // Vale já na abertura da sessão: assim os ajustes aparecem mesmo com o mouse dormindo.
        if passive(&bind)
            && let Some(b) = &mut bind
        {
            for k in ["told", "told_code"] {
                if !data[k].is_null() {
                    b.protocol.params.insert(k.into(), data[k].clone());
                }
            }
        }
        if passive(&bind) && d.connected {
            let said = self.session(bind.as_ref().unwrap(), &session, |x| x.info()).unwrap_or_default();
            if let Some(c) = said.code {
                let code = format!("{} {c:02X}", tr("código"));
                d.announced = Some(said.name.as_ref().map_or(code.clone(), |n| format!("{n} ({code})")));
                if data["told_code"] != json!(c) {
                    let _ = self.store.patch_device(&d.id, json!({"told": said.name, "told_code": c}));
                    bind.as_mut().unwrap().protocol.params.insert("told_code".into(), json!(c));
                }
            }
            if let Some(n) = said.name.or_else(|| told.clone()) {
                // Quem escolheu o modelo à mão manda mais que o código recebido.
                if d.identification != Identification::User {
                    d.model = n;
                    d.identification = Identification::Device;
                }
            }
        }
        let entry = self.catalog.devices.iter().find(|e| e.name == d.model && Some(e.vid) == d.vid);
        // Receptor de várias marcas: só com o modelo se sabe de quem é o aparelho.
        if let Some(e) = entry.filter(|_| passive(&bind))
            && let Some(v) = self.catalog.vendor(&e.vendor)
        {
            d.vendor = v.name.clone();
            d.software = e.software.iter().chain(&v.software).cloned().collect();
            d.note = e.note.clone();
        }
        let mut controls = vec![];
        let mut why = None;
        if let Some(b) = bind.as_ref().filter(|_| d.connected) {
            let r = self.session(b, &session, |x| {
                let info = x.info().unwrap_or_else(|e| {
                    log::warn!("{}: {e}", d.model);
                    Default::default()
                });
                if let Some(n) = info.name.filter(|_| !chico_protocols::passive(x.family())) {
                    d.model = n;
                    d.identification = Identification::Device;
                }
                d.firmware = info.firmware;
                d.serial = info.serial.or(d.serial.take());
                // Bateria e ajustes são lidos à parte: a falha de um não esconde o outro.
                let battery = x.battery();
                x.recall(data["written"].as_object().unwrap_or(&Map::new()));
                let controls = x.controls();
                why = x.trouble();
                match (battery, controls) {
                    (Err(e), Err(_)) => Err(e),
                    (b, c) => {
                        for e in [b.as_ref().err(), c.as_ref().err()].into_iter().flatten() {
                            log::warn!("{}: {e}", d.model);
                        }
                        Ok((b.unwrap_or_default(), c.unwrap_or_default()))
                    }
                }
            });
            match r {
                Ok((bat, c)) => {
                    d.battery = bat.map(|battery| BatteryReading { battery, at: now_ms(), source: "protocol".into() });
                    d.level = level(entry, !c.is_empty() || bat.is_some(), true);
                    controls = c;
                    if controls.is_empty() && why.is_some() {
                        d.note = why;
                    }
                }
                Err(e) => {
                    log::warn!("{}: {e}", d.model);
                    d.note = Some(e.to_string());
                }
            }
        }
        if d.battery.is_none() {
            // Aparelho dormindo: a última leitura continua valendo, com a hora em que foi feita.
            d.battery = match wb {
                Some(p) => Some(BatteryReading {
                    battery: Battery { percent: Some(p), charging: false, millivolts: None, from_voltage: false },
                    at: now_ms(),
                    source: "windows".into(),
                }),
                None => prev.and_then(|p| p.battery.clone()),
            };
        }
        if d.kind == DeviceKind::Monitor
            && let Some(m) = mon.iter().find(|m| d.instance_ids.iter().any(|i| i.eq_ignore_ascii_case(&m.instance)))
        {
            controls = monitor_controls(m);
            if !controls.is_empty() {
                d.level = CompatLevel::Yellow;
            }
        }
        if d.kind == DeviceKind::Monitor && !controls.iter().any(|c| c.id == "brightness") {
            d.note = Some(tr("Este monitor não respondeu por DDC/CI. Confira se a opção DDC/CI está ligada no menu do próprio monitor.").into());
        }
        remember(&mut controls, &data["written"]);
        Probe { device: d, bind, session, controls }
    }

    // Visão da interface --------------------------------------------------------------------------

    pub fn snapshot(&self) -> Value {
        let (devices, controls, active) = {
            let s = self.state.lock();
            (s.devices.clone(), s.controls.clone(), s.active.clone())
        };
        let devices: Vec<Value> = devices.iter().map(|d| self.view(d, controls.get(&d.id))).collect();
        json!({
            "devices": devices,
            "profiles": self.store.profiles().unwrap_or_default(),
            "activeProfile": active,
            "settings": self.settings(),
            "version": self.version,
            "scanned": self.generation.load(Relaxed) > 0,
        })
    }

    fn view(&self, d: &Device, controls: Option<&Vec<Control>>) -> Value {
        let data = self.store.device_data(&d.id);
        let mut v = serde_json::to_value(d).unwrap_or_default();
        let mut groups: Vec<&str> = vec![];
        for c in controls.into_iter().flatten() {
            if !groups.contains(&c.group.as_str()) {
                groups.push(&c.group);
            }
        }
        if !d.links.is_empty() && !groups.contains(&"audio") {
            groups.push("audio");
        }
        v["groups"] = json!(groups);
        v["finish"] = data.get("finish").cloned().unwrap_or(json!("default"));
        if d.kind == DeviceKind::Keyboard {
            v["layout"] = json!(keyboard_layout(&d.model));
        }
        v
    }

    // Ajustes -------------------------------------------------------------------------------------

    fn device(&self, id: &str) -> Result<Device> {
        self.state.lock().devices.iter().find(|d| d.id == id).cloned().ok_or_else(|| Error::NotFound(tr("aparelho não encontrado").into()))
    }

    /// Últimos valores gravados em ajustes que o aparelho não deixa ler.
    fn written(&self, id: &str) -> Map<String, Value> {
        self.store.device_data(id)["written"].as_object().cloned().unwrap_or_default()
    }

    fn controls(&self, id: &str) -> Result<Vec<Control>> {
        let d = self.device(id)?;
        let mut c = if d.kind == DeviceKind::Monitor {
            let all = self.sys.monitors(true)?;
            all.iter().find(|m| d.instance_ids.iter().any(|i| i.eq_ignore_ascii_case(&m.instance))).map(monitor_controls).unwrap_or_default()
        } else if self.state.lock().binds.contains_key(id) {
            let written = self.written(id);
            self.with(id, |x| {
                x.recall(&written);
                x.controls()
            })?
        } else {
            vec![]
        };
        remember(&mut c, &self.store.device_data(id)["written"]);
        self.state.lock().controls.insert(id.into(), c.clone());
        Ok(c)
    }

    /// Guarda os valores atuais, valida tudo antes de gravar qualquer coisa, grava e relê.
    fn apply(&self, id: &str, values: &Map<String, Value>) -> Result<Vec<Control>> {
        self.write(id, values, true)
    }

    /// `save` falso deixa a troca de modo de tela só na memória do Windows, à espera de confirmação.
    fn write(&self, id: &str, values: &Map<String, Value>, save: bool) -> Result<Vec<Control>> {
        let d = self.device(id)?;
        let before = self.controls(id)?;
        let mut fit = Map::new();
        for c in &before {
            if let Some(v) = values.get(&c.id) {
                c.validate(v)?;
                let v = if d.kind == DeviceKind::Monitor { v.clone() } else { self.with(id, |x| x.fit(&c.id, v))? };
                fit.insert(c.id.clone(), v);
            }
        }
        let asked = values.len();
        let values = &fit;
        let plan: Vec<(&Control, &Value)> = before.iter().filter_map(|c| Some((c, values.get(&c.id)?))).collect();
        if plan.len() != asked {
            return Err(Error::unsupported(tr("este aparelho não tem um dos ajustes pedidos")));
        }
        let backup: Map<String, Value> = plan.iter().map(|(c, _)| (c.id.clone(), c.value.clone())).collect();
        self.store.log("backup", id, Value::Object(backup))?;
        let mut done = 0;
        let mut written = self.written(id);
        let r = if d.kind == DeviceKind::Monitor {
            plan.iter().try_for_each(|(c, v)| self.set_monitor(&d.instance_ids[0], &before, &plan, &c.id, v, save).map(|_| done += 1))
        } else {
            let mut all = written.clone();
            all.extend(plan.iter().map(|(c, v)| (c.id.clone(), (*v).clone())));
            self.with(id, |x| {
                x.recall(&all);
                plan.iter().try_for_each(|(c, v)| x.set(&c.id, v).map(|_| done += 1))
            })
        };
        // O que já chegou ao aparelho é lembrado mesmo que o ajuste seguinte falhe.
        let blind: Map<String, Value> = plan[..done].iter().filter(|(c, _)| c.access == Access::Write).map(|(c, v)| (c.id.clone(), (*v).clone())).collect();
        if !blind.is_empty() {
            written.extend(blind);
            self.store.patch_device(id, json!({"written": written}))?;
        }
        r.map_err(|e| match e {
            // Pedido recusado com explicação própria, que pode envolver mais de um ajuste.
            Error::Invalid(_) => e,
            e => Error::Device(format!("{}: {e}", plan[done].0.label)),
        })?;
        let mut after = self.controls(id)?;
        for c in after.iter_mut().filter(|c| c.access == Access::ReadWrite) {
            if let Some(v) = values.get(&c.id).filter(|v| !same(v, &c.value)) {
                log::warn!("{}: {} pedido {v}, lido {}", d.model, c.id, c.value);
                c.note = Some(tr("O aparelho não manteve o valor pedido. O valor mostrado é o que ele informa agora.").into());
            }
        }
        self.changed();
        Ok(after)
    }

    fn set_monitor(&self, instance: &str, before: &[Control], plan: &[(&Control, &Value)], id: &str, v: &Value, save: bool) -> Result<()> {
        let pick = |k: &str| plan.iter().find(|(c, _)| c.id == k).map(|(_, v)| (*v).clone()).or_else(|| before.iter().find(|c| c.id == k).map(|c| c.value.clone()));
        match id {
            // Modo e orientação formam um pedido só; quem vem junto não repete.
            "rotation" if plan.iter().any(|(c, _)| c.id == "mode") => Ok(()),
            "mode" | "rotation" => {
                let old = before.iter().find(|c| c.id == "rotation").and_then(|c| c.value.as_u64()).unwrap_or(0);
                let rotation = pick("rotation").and_then(|v| v.as_u64()).unwrap_or(0);
                let mut mode: Mode = serde_json::from_value(pick("mode").unwrap_or_default())?;
                if (old ^ rotation) & 1 == 1 {
                    std::mem::swap(&mut mode.w, &mut mode.h);
                }
                self.sys.set_screen(instance, ScreenChange::Mode { mode, rotation: rotation as u32, save })
            }
            "hdr" => self.sys.set_screen(instance, ScreenChange::Hdr(v == true)),
            "primary" if v == true => self.sys.set_screen(instance, ScreenChange::Primary),
            "primary" => Err(Error::unsupported(tr("para trocar, torne a outra tela a principal"))),
            _ => self.sys.set_monitor(instance, id, v.as_u64().unwrap_or(0) as u32),
        }
    }

    /// Mudança pedida pelo usuário. Um modo de tela novo volta sozinho se ninguém confirmar:
    /// quem ficou sem imagem não precisa enxergar nada para recuperar a tela.
    fn apply_by_hand(self: &Arc<Self>, id: &str, values: &Map<String, Value>) -> Result<Vec<Control>> {
        if !values.contains_key("mode") && !values.contains_key("rotation") {
            return self.apply(id, values);
        }
        let old: Map<String, Value> = self.controls(id)?.into_iter().filter(|c| c.id == "mode" || c.id == "rotation").map(|c| (c.id, c.value)).collect();
        // Uma segunda tentativa antes de confirmar ainda volta para o último modo confirmado.
        let safe = self.trial.lock().take().filter(|t| t.device == id).map_or(old, |t| t.safe);
        let ticket = now_ms();
        *self.trial.lock() = Some(Trial { device: id.into(), safe, ticket });
        let r = self.write(id, values, false);
        if r.is_err() {
            let _ = self.settle(ticket, false);
            return r;
        }
        (self.emit)("screen", json!({"device": id, "seconds": TRIAL_SECS}));
        let e = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(TRIAL_SECS));
            if let Err(x) = e.settle(ticket, false) {
                log::warn!("tela: {x}");
            }
        });
        r
    }

    /// Encerra a espera: grava o modo atual ou volta ao anterior. Bilhete antigo não faz nada.
    fn settle(&self, ticket: i64, keep: bool) -> Result<()> {
        let Some(t) = self.trial.lock().take_if(|t| ticket == 0 || t.ticket == ticket) else { return Ok(()) };
        let r = if keep {
            let now: Map<String, Value> = self.controls(&t.device)?.into_iter().filter(|c| c.id == "mode" || c.id == "rotation").map(|c| (c.id, c.value)).collect();
            self.write(&t.device, &now, true)
        } else {
            self.back(&t)
        };
        (self.emit)("screen", json!({"device": t.device, "seconds": Value::Null, "kept": keep}));
        r.map(|_| ())
    }

    /// O modo guardado vale para a orientação guardada: volta primeiro a orientação, depois o modo.
    fn back(&self, t: &Trial) -> Result<Vec<Control>> {
        let mut now = self.controls(&t.device)?;
        if let Some(c) = now.iter().find(|c| c.id == "rotation" && !same(&c.value, &t.safe["rotation"])) {
            self.write(&t.device, &Map::from_iter([(c.id.clone(), t.safe["rotation"].clone())]), true)?;
            now = self.controls(&t.device)?;
        }
        if now.iter().any(|c| c.id == "mode" && same(&c.value, &t.safe["mode"])) {
            return Ok(now);
        }
        self.write(&t.device, &Map::from_iter([("mode".to_string(), t.safe["mode"].clone())]), true)
    }

    fn restore(&self, id: &str) -> Result<Vec<Control>> {
        let h = self.store.history("backup", Some(id), 1)?;
        let v = h.first().and_then(|h| h["value"].as_object()).ok_or_else(|| Error::NotFound(tr("não há valores anteriores guardados para este aparelho").into()))?;
        let v: Map<String, Value> = v.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.clone(), v.clone())).collect();
        self.apply(id, &v)
    }

    /// Fotos de um fabricante cujo site não aceita leitura pela janela. Só busca endereços do catálogo embutido.
    fn photo(&self, url: &str) -> Result<Value> {
        const LIST: &str = include_str!("../../../catalog/photos.json");
        const LIMIT: u64 = 16 << 20;
        if !url.starts_with("https://www.deluxworld.com/") || !LIST.contains(&format!("\"url\": {}", json!(url))) {
            return Err(Error::Untrusted(tr("endereço de foto fora do catálogo").into()));
        }
        let dir = self.dir.join("downloads");
        let file = format!("foto-{}-{:x}", now_ms(), url.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)));
        let stop = AtomicBool::new(false);
        let path = chico_platform::download::fetch(
            &chico_platform::download::Request { url, dir: &dir, file: &file, sha256: None },
            &stop,
            &mut |got, total| stop.store(got.max(total.unwrap_or(0)) > LIMIT, Relaxed),
        );
        let path = match path {
            Ok(p) => p,
            Err(e) => {
                let _ = std::fs::remove_file(dir.join(format!("{file}.parcial")));
                return Err(e);
            }
        };
        let bytes = std::fs::read(&path);
        let _ = std::fs::remove_file(&path);
        Ok(json!(base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes?)))
    }

    // Bateria -------------------------------------------------------------------------------------

    fn poll_battery(&self) {
        let ids: Vec<(String, bool)> = {
            let s = self.state.lock();
            let has = |d: &&Device| d.connected && (d.battery.is_some() || s.binds.get(&d.id).is_some_and(|b| chico_protocols::announces(&b.protocol.family)));
            s.devices.iter().filter(has).map(|d| (d.id.clone(), d.battery.as_ref().is_some_and(|b| b.source == "windows"))).collect()
        };
        if ids.is_empty() {
            return;
        }
        if ids.iter().any(|i| i.1) {
            return self.refresh();
        }
        for (id, _) in ids {
            match self.with(&id, |x| x.battery()) {
                Ok(Some(battery)) => {
                    if let Some(d) = self.state.lock().devices.iter_mut().find(|d| d.id == id) {
                        d.battery = Some(BatteryReading { battery, at: now_ms(), source: "protocol".into() });
                    }
                }
                Ok(None) => {}
                Err(e) => log::info!("bateria: {e}"),
            }
        }
        self.after_battery();
        self.changed();
    }

    /// Grava o histórico e avisa quando um limite é cruzado.
    fn after_battery(&self) {
        let set = self.settings();
        let list: Vec<Device> = self.state.lock().devices.iter().filter(|d| d.connected && d.battery.is_some()).cloned().collect();
        for d in list {
            let b = d.battery.as_ref().unwrap();
            let Some(p) = b.battery.percent else { continue };
            let last = self.store.battery(&d.id, now_ms() - 30 * 86_400_000).ok().and_then(|v| v.last().copied());
            if last.is_some_and(|l| b.at <= l.at) {
                continue;
            }
            let _ = self.store.add_battery(&d.id, Sample { at: b.at, percent: p, charging: b.battery.charging });
            if set.notifications.battery
                && !b.battery.charging
                && battery::crossed(last.map(|l| l.percent), p, &set.battery_alerts).is_some()
            {
                self.notify(d.title().into(), format!("{} {p}%", tr("Bateria em")));
            }
        }
    }

    fn battery_view(&self) -> Result<Value> {
        let devices = self.state.lock().devices.clone();
        let mut out = vec![];
        for d in devices.iter().filter(|d| d.battery.is_some()) {
            let h = self.store.battery(&d.id, now_ms() - 7 * 86_400_000)?;
            out.push(json!({"device": d.id, "history": h, "analysis": battery::analyze(&h)}));
        }
        Ok(json!(out))
    }

    // Perfis --------------------------------------------------------------------------------------

    /// Troca automática pelo programa em primeiro plano.
    pub fn tick(&self) {
        if !self.settings().auto_profiles {
            return;
        }
        let ps = self.store.profiles().unwrap_or_default();
        if !ps.iter().any(|p| p.enabled && !p.executables.is_empty()) {
            return;
        }
        let fg = self.sys.foreground();
        let (want, now) = {
            let mut s = self.state.lock();
            if let Some((pid, exe)) = fg {
                s.focus.retain(|r| r.pid != pid);
                if ps.iter().any(|p| p.matches(&exe)) {
                    s.focus.push(Running { pid, exe, focused_at: now_ms() });
                }
            }
            if !s.focus.is_empty() {
                let alive = self.sys.running().unwrap_or_default();
                s.focus.retain(|r| alive.iter().any(|a| a.eq_ignore_ascii_case(r.exe.rsplit('\\').next().unwrap_or(""))));
            }
            (profile::select(&ps, &s.focus).map(|(p, _)| p.id.clone()).unwrap_or_else(|| s.manual.clone()), s.active.clone())
        };
        if want != now {
            self.activate(&want, false);
        }
    }

    fn activate(&self, id: &str, manual: bool) {
        {
            let mut s = self.state.lock();
            s.active = id.into();
            if manual {
                s.manual = id.into();
                // Escolha manual vale até o próximo programa vinculado ganhar o foco.
                s.focus.clear();
            }
        }
        if manual {
            let _ = self.store.set("profile.active", &id);
        }
        self.write_profile(id);
        self.changed();
        if self.settings().notifications.profiles
            && let Some(p) = self.store.profiles().ok().and_then(|v| v.into_iter().find(|p| p.id == id))
        {
            self.notify(tr("Perfil ativado").into(), p.name);
        }
    }

    fn write_profile(&self, id: &str) {
        self.write_devices(id, None);
        let ps = self.store.profiles().unwrap_or_default();
        if let Some(a) = ps.iter().find(|p| p.id == id).and_then(|p| p.audio.as_ref())
            && let Err(e) = self.restore_audio(a)
        {
            log::warn!("áudio do perfil: {e}");
        }
    }

    /// Só grava o que está diferente, para não gastar a memória dos aparelhos.
    fn write_devices(&self, id: &str, only: Option<&[String]>) {
        let ps = self.store.profiles().unwrap_or_default();
        let mut want: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
        for p in ps.iter().filter(|p| p.id == GLOBAL).chain(ps.iter().filter(|p| p.id == id && id != GLOBAL)) {
            for (d, v) in &p.devices {
                want.entry(d.clone()).or_default().extend(v.clone());
            }
        }
        for (d, v) in want {
            if only.is_some_and(|o| !o.contains(&d)) {
                continue;
            }
            let cur = {
                let s = self.state.lock();
                if !s.devices.iter().any(|x| x.id == d && x.connected) {
                    continue;
                }
                s.controls.get(&d).cloned().unwrap_or_default()
            };
            let v: Map<String, Value> = v.into_iter().filter(|(k, v)| cur.iter().any(|c| &c.id == k && !same(&c.value, v))).collect();
            if !v.is_empty()
                && let Err(e) = self.apply(&d, &v)
            {
                log::warn!("perfil: {e}");
                (self.emit)("error", json!({"message": e.to_string()}));
            }
        }
    }

    /// Copia os ajustes atuais dos aparelhos e do áudio para o perfil.
    fn capture(&self, id: &str) -> Result<()> {
        let mut p = self.profile(id)?;
        let (devices, controls) = {
            let s = self.state.lock();
            (s.devices.clone(), s.controls.clone())
        };
        for d in devices.iter().filter(|d| d.connected) {
            let v: BTreeMap<String, Value> = controls
                .get(&d.id)
                .into_iter()
                .flatten()
                // Entrada de vídeo e tela principal não são ajuste de perfil: trocá-las sozinho tiraria a imagem do lugar.
                .filter(|c| matches!(c.access, Access::ReadWrite | Access::Write) && !c.value.is_null() && c.id != "input" && c.id != "primary")
                .map(|c| (c.id.clone(), c.value.clone()))
                .collect();
            if !v.is_empty() {
                p.devices.insert(d.id.clone(), v);
            }
        }
        p.audio = self.capture_audio().ok();
        p.updated = now_ms();
        self.store.save_profile(&p)
    }

    fn profile(&self, id: &str) -> Result<Profile> {
        self.store.profiles()?.into_iter().find(|p| p.id == id).ok_or_else(|| Error::NotFound(tr("perfil não encontrado").into()))
    }

    // Relatório -----------------------------------------------------------------------------------

    fn report(&self) -> Value {
        let s = self.state.lock();
        json!({
            "format": "chico-hub-compatibility", "app": self.version, "windows": self.sys.os(), "created": now_ms(),
            "devices": s.devices.iter().map(|d| {
                let mut v = serde_json::to_value(d.redacted()).unwrap_or_default();
                v["controls"] = json!(s.controls.get(&d.id).into_iter().flatten().map(|c| &c.id).collect::<Vec<_>>());
                v
            }).collect::<Vec<_>>(),
        })
    }

    fn export(&self, name: &str, v: &Value) -> Result<Value> {
        let dir = self.dir.join("exportados");
        std::fs::create_dir_all(&dir)?;
        let p = dir.join(format!("{name}-{}.json", now_ms() / 1000));
        std::fs::write(&p, serde_json::to_vec_pretty(v)?)?;
        let _ = self.sys.reveal(&p);
        Ok(json!({"path": p}))
    }

    // Diagnóstico ---------------------------------------------------------------------------------

    /// O que o Windows enxerga, com o destino que o aplicativo deu a cada item.
    fn seen(&self) -> Result<Value> {
        let list = group::seen(&self.sys.nodes()?, &self.sys.ifaces()?);
        let s = self.state.lock();
        let owner = |l: &[Device], id: &str| l.iter().find(|d| d.instance_ids.iter().any(|x| x.eq_ignore_ascii_case(id))).map(|d| d.id.clone());
        Ok(list
            .into_iter()
            .map(|x| {
                let (shown, hidden) = (owner(&s.devices, &x.instance), owner(&s.hidden, &x.instance));
                let by_hand = shown.as_ref().is_some_and(|i| self.store.device_data(i)["show"] == true);
                json!({
                    "name": x.name, "usb": x.usb, "bluetooth": x.bluetooth, "internal": x.internal, "problem": x.problem,
                    "classes": x.classes, "hid": x.hid, "byHand": by_hand,
                    "state": if shown.is_some() { "shown" } else if hidden.is_some() { "hidden" } else { "other" },
                    "device": shown.or(hidden),
                })
            })
            .collect())
    }

    fn input_test(self: &Arc<Self>, on: bool) -> Result<()> {
        if !on {
            return self.sys.input_test(None);
        }
        let w = Arc::downgrade(self);
        self.sys.input_test(Some(Box::new(move |ev: InputEvent| {
            let Some(e) = w.upgrade() else { return };
            let mut v = serde_json::to_value(&ev).unwrap_or_default();
            // A interface recebe o aparelho, nunca o caminho interno do Windows.
            let id = v["device"].as_str().and_then(group::instance).and_then(|i| {
                let s = e.state.lock();
                s.devices.iter().find(|d| d.instance_ids.iter().any(|x| x.eq_ignore_ascii_case(&i))).map(|d| d.id.clone())
            });
            v["usb"] = json!(v["device"].as_str().and_then(group::vid_pid).map(|(v, p)| format!("{v:04X}:{p:04X}")));
            v["device"] = json!(id);
            (e.emit)("diag", v);
        })))
    }

    // Comandos ------------------------------------------------------------------------------------

    pub fn call(self: &Arc<Self>, cmd: &str, a: &Value) -> Result<Value> {
        let id = || arg::<String>(a, "device");
        Ok(match cmd {
            "app.snapshot" => {
                let mut v = self.snapshot();
                // Só a primeira janela do processo mostra a abertura; voltar da bandeja é imediato.
                v["fresh"] = json!(!self.opened.swap(true, Relaxed));
                v
            }
            "devices.refresh" => {
                self.refresh();
                self.snapshot()
            }
            "devices.controls" => json!(self.controls(&id()?)?),
            "devices.apply" => json!(self.apply_by_hand(&id()?, &arg(a, "values")?)?),
            "screen.keep" => {
                self.settle(0, true)?;
                Value::Null
            }
            "screen.back" => {
                self.settle(0, false)?;
                Value::Null
            }
            "devices.restore" => json!(self.restore(&id()?)?),
            "devices.defaults" => {
                let id = id()?;
                self.with(&id, |x| x.restore_defaults())?;
                json!(self.controls(&id)?)
            }
            "devices.patch" => {
                let p: Map<String, Value> = arg(a, "patch")?;
                if let Some(k) = p.keys().find(|k| !["nickname", "finish", "model", "kind", "show"].contains(&k.as_str())) {
                    return Err(Error::Invalid(k.clone()));
                }
                if let Some(k) = p.get("kind").filter(|k| !k.is_null()) {
                    serde_json::from_value::<DeviceKind>(k.clone())?;
                }
                let id = id()?;
                let model = ["model", "kind", "show"].iter().any(|k| p.contains_key(*k));
                let nick = p.get("nickname").cloned();
                self.store.patch_device(&id, Value::Object(p))?;
                if model {
                    self.refresh();
                } else {
                    if let (Some(n), Some(d)) = (nick, self.state.lock().devices.iter_mut().find(|d| d.id == id)) {
                        d.nickname = n.as_str().map(Into::into);
                    }
                    self.changed();
                }
                Value::Null
            }
            "profiles.activate" => {
                let id: String = arg(a, "id")?;
                self.profile(&id)?;
                self.activate(&id, true);
                Value::Null
            }
            "profiles.save" => {
                let mut p: Profile = arg(a, "profile")?;
                if p.name.trim().is_empty() {
                    return Err(Error::invalid(tr("dê um nome ao perfil")));
                }
                if p.id.is_empty() {
                    p.id = format!("p{}", now_ms());
                }
                p.updated = now_ms();
                self.store.save_profile(&p)?;
                self.changed();
                json!(p.id)
            }
            "profiles.capture" => {
                self.capture(&arg::<String>(a, "id")?)?;
                self.changed();
                Value::Null
            }
            "profiles.delete" => {
                let id: String = arg(a, "id")?;
                if id == GLOBAL {
                    return Err(Error::invalid(tr("o perfil Global não pode ser apagado")));
                }
                self.store.log("backup-profile", &id, json!(self.profile(&id)?))?;
                self.store.delete_profile(&id)?;
                if self.state.lock().active == id {
                    self.activate(GLOBAL, true);
                }
                self.changed();
                Value::Null
            }
            "profiles.focused" => json!(self.sys.foreground().map(|f| f.1)),
            "audio.state" => self.audio_view()?,
            "audio.icon" => self.app_icon(&arg::<String>(a, "id")?)?,
            "audio.set" => {
                self.audio_set(&arg(a, "state")?)?;
                Value::Null
            }
            "audio.levels" => {
                self.meter(arg(a, "on")?);
                Value::Null
            }
            "battery.overview" => self.battery_view()?,
            "drivers.list" => self.drivers()?,
            "drivers.download" => {
                self.download(arg(a, "id")?)?;
                Value::Null
            }
            "drivers.cancel" => {
                self.cancel(&arg::<String>(a, "id")?);
                Value::Null
            }
            "drivers.install" => {
                self.install(arg(a, "id")?)?;
                Value::Null
            }
            "photo.fetch" => self.photo(&arg::<String>(a, "url")?)?,
            "drivers.open" => {
                self.open_software(&arg::<String>(a, "id")?, arg::<String>(a, "what")? == "page")?;
                Value::Null
            }
            "diag.seen" => self.seen()?,
            "diag.input" => {
                self.input_test(arg(a, "on")?)?;
                Value::Null
            }
            "compat.catalog" => json!(
                self.catalog
                    .devices
                    .iter()
                    .map(|d| json!({
                        "vendor": self.catalog.vendor(&d.vendor).map(|v| v.name.as_str()).unwrap_or(&d.vendor),
                        "model": d.name, "kind": d.kind, "vid": format!("{:04X}", d.vid),
                        "pids": d.pids.iter().map(|p| format!("{p:04X}")).collect::<Vec<_>>(),
                        "protocol": d.protocol.as_ref().map(|p| &p.family), "level": level(Some(d), d.protocol.is_some(), true),
                    }))
                    .collect::<Vec<_>>()
            ),
            "compat.report" => self.report(),
            "compat.export" => self.export("compatibilidade", &self.report())?,
            "settings.get" => json!(self.settings()),
            "settings.set" => {
                let mut cur = serde_json::to_value(self.settings())?;
                for (k, v) in arg::<Map<String, Value>>(a, "patch")? {
                    cur[k] = v;
                }
                let new = serde_json::from_value::<Settings>(cur)?.sanitized();
                if new.autostart != self.settings().autostart {
                    self.sys.autostart(new.autostart)?;
                }
                self.store.set("settings", &new)?;
                self.changed();
                json!(new)
            }
            "backup.export" => self.export("backup", &self.store.export()?)?,
            "backup.import" => {
                let v: Value = serde_json::from_str(&arg::<String>(a, "text")?).map_err(|_| Error::invalid(tr("este arquivo não é um backup do CHICO HUB")))?;
                self.store.import(&v)?;
                self.store.set("settings", &self.settings())?;
                self.refresh();
                Value::Null
            }
            _ => return Err(Error::NotFound(format!("comando desconhecido: {cmd}"))),
        })
    }
}

struct Probe {
    device: Device,
    bind: Option<Bind>,
    session: Session,
    controls: Vec<Control>,
}

/// O que o aparelho não deixa ler é mostrado com o último valor gravado, e isso é dito na tela. Quem tem
/// valor de fábrica ganha um aviso único no alto da página.
fn remember(controls: &mut [Control], written: &Value) {
    for c in controls.iter_mut().filter(|c| c.access == Access::Write && c.value.is_null()) {
        if let Some(v) = written.get(&c.id).filter(|v| c.validate(v).is_ok()) {
            c.value = v.clone();
            if c.factory.is_some() {
                continue;
            }
            c.note.get_or_insert(tr("Este aparelho não informa o valor atual. O mostrado é o último gravado pelo CHICO HUB.").into());
        } else if c.factory.is_none() {
            c.note.get_or_insert(tr("Este aparelho não informa o valor atual.").into());
        }
    }
}

/// Comparação que ignora campos que só um dos lados conhece, como a cor de um estágio de DPI.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => x.iter().all(|(k, v)| y.get(k).is_none_or(|w| v.is_null() || w.is_null() || same(v, w))),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}

/// Segundos para confirmar um modo de tela novo, como no próprio Windows.
const TRIAL_SECS: u64 = 15;

struct Trial {
    device: String,
    safe: Map<String, Value>,
    ticket: i64,
}

fn monitor_controls(m: &chico_platform::Monitor) -> Vec<Control> {
    let new = |id: &str, label: &str, help: &str, ty: ControlType, v: Value| Control::new(id, "screen", label, help, ty, v);
    let mut out = vec![];
    if let Some(s) = &m.screen {
        let mut sizes: Vec<Size> = vec![];
        for x in &s.modes {
            match sizes.iter_mut().find(|z| z.w == x.w && z.h == x.h) {
                Some(z) => z.hz.push(x.hz),
                None => sizes.push(Size { w: x.w, h: x.h, hz: vec![x.hz] }),
            }
        }
        // O modo nativo vem do monitor em pé de fábrica; girado, largura e altura trocam.
        let native = s.native.map(|(w, h)| if s.rotation & 1 == 1 { [h, w] } else { [w, h] });
        out.push(new("mode", tr("Resolução e taxa de atualização"), tr("Só aparecem os modos que a placa de vídeo e o monitor aceitam."), ControlType::DisplayMode { sizes, native }, json!(s.mode)));
        let turn = [tr("Paisagem"), tr("Retrato"), tr("Paisagem invertida"), tr("Retrato invertido")];
        out.push(new("rotation", tr("Orientação"), "", ControlType::Choice { options: turn.iter().enumerate().map(|(i, l)| Choice::new(i, *l)).collect() }, json!(s.rotation)));
        if let Some(on) = s.hdr {
            out.push(new("hdr", tr("HDR"), tr("Liga o HDR do Windows nesta tela."), ControlType::Toggle, json!(on)));
        }
        if s.total > 1 {
            let c = new("primary", tr("Tela principal"), tr("Onde ficam a barra de tarefas e os programas recém-abertos."), ControlType::Toggle, json!(s.primary));
            out.push(if s.primary { c.access(Access::Read) } else { c });
        }
    }
    let range = |max: u32| ControlType::Range { min: 0, max: max as i64, step: 1, unit: if max == 100 { "%" } else { "" }.into() };
    for (id, label, help, v) in [
        ("brightness", tr("Brilho"), tr("Brilho do próprio monitor, ajustado por DDC/CI."), m.brightness),
        ("contrast", tr("Contraste"), tr("Contraste do próprio monitor, ajustado por DDC/CI."), m.contrast),
    ] {
        if let Some((cur, max)) = v {
            out.push(new(id, label, help, range(max), json!(cur)));
        }
    }
    for v in &m.vcp {
        let options = || v.values.iter().filter_map(|x| mccs::name(v.code, *x).map(|n| Choice::new(*x, tr(n)))).collect::<Vec<_>>();
        // Alguns monitores mandam lixo no byte alto; o valor é um byte só.
        let cur = v.current & 0xff;
        let c = match v.code {
            mccs::PRESET => new("preset", tr("Temperatura de cor"), tr("Predefinições de cor do próprio monitor."), ControlType::Choice { options: options() }, json!(cur)),
            mccs::INPUT => new("input", tr("Entrada de vídeo"), tr("Ao trocar, a imagem deste computador sai da tela até você voltar à entrada atual."), ControlType::Choice { options: options() }, json!(cur)),
            mccs::VOLUME if v.max > 0 => new("volume", tr("Volume do monitor"), tr("Volume dos alto-falantes ou da saída de fone do monitor."), range(v.max), json!(v.current)),
            mccs::SHARPNESS if v.max > 0 => new("sharpness", tr("Nitidez"), "", range(v.max), json!(v.current)),
            _ => continue,
        };
        if !matches!(&c.ty, ControlType::Choice { options } if options.len() < 2) {
            out.push(c);
        }
    }
    out
}

fn keyboard_layout(model: &str) -> &'static str {
    let m = model.to_lowercase();
    let has = |l: &[&str]| l.iter().any(|w| m.contains(w));
    if has(&["60", "61", "65", "68", "k617", "k630", "mini"]) {
        "60"
    } else if has(&["tkl", "75", "84", "87", "k552"]) {
        "tkl"
    } else {
        "full"
    }
}

#[cfg(test)]
mod tests;
