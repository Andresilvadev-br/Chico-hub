//! O motor inteiro contra um Windows falso e aparelhos simulados byte a byte.
use super::*;
use chico_platform::{Mode, Screen, ScreenChange, Vcp, App, AppAudio, AudioSnapshot, Endpoint, Monitor, Node, RouteSource, Signature};
use chico_protocols::{HidOpener, sim};
use std::path::Path;

#[derive(Default)]
struct World {
    nodes: Vec<Node>,
    ifaces: Vec<HidIface>,
    audio: AudioSnapshot,
    monitor: Option<Monitor>,
    foreground: Option<(u32, String)>,
    running: Vec<String>,
    apps: Vec<App>,
    signature: Signature,
    log: Vec<String>,
}

struct Fake {
    w: Mutex<World>,
    hid: sim::SimOpener,
}

impl System for Fake {
    fn nodes(&self) -> Result<Vec<Node>> {
        Ok(self.w.lock().nodes.clone())
    }
    fn ifaces(&self) -> Result<Vec<HidIface>> {
        Ok(self.w.lock().ifaces.clone())
    }
    fn opener(&self) -> &dyn HidOpener {
        &self.hid
    }
    fn apps(&self) -> Result<Vec<App>> {
        Ok(self.w.lock().apps.clone())
    }
    fn running(&self) -> Result<Vec<String>> {
        Ok(self.w.lock().running.clone())
    }
    fn foreground(&self) -> Option<(u32, String)> {
        self.w.lock().foreground.clone()
    }
    fn monitors(&self, _: bool) -> Result<Vec<Monitor>> {
        Ok(self.w.lock().monitor.clone().into_iter().collect())
    }
    fn set_screen(&self, _: &str, x: ScreenChange) -> Result<()> {
        let mut w = self.w.lock();
        w.log.push(format!("{x:?}"));
        let s = w.monitor.as_mut().unwrap().screen.as_mut().unwrap();
        match x {
            ScreenChange::Mode { mode, rotation, .. } => {
                // Como no Windows: em pé, a lista de modos vem com largura e altura trocadas.
                if (s.rotation ^ rotation) & 1 == 1 {
                    s.modes.iter_mut().for_each(|m| std::mem::swap(&mut m.w, &mut m.h));
                }
                assert!(s.modes.contains(&mode), "{mode:?} fora da lista");
                (s.mode, s.rotation) = (mode, rotation);
            }
            ScreenChange::Hdr(on) => s.hdr = Some(on),
            ScreenChange::Primary => s.primary = true,
        }
        Ok(())
    }
    fn set_monitor(&self, _: &str, c: &str, v: u32) -> Result<()> {
        let mut w = self.w.lock();
        let m = w.monitor.as_mut().unwrap();
        *if c == "brightness" { &mut m.brightness } else { &mut m.contrast } = Some((v, 100));
        Ok(())
    }
    fn audio(&self) -> Result<AudioSnapshot> {
        Ok(self.w.lock().audio.clone())
    }
    fn icon(&self, exe: &str) -> Option<Vec<u8>> {
        (exe != "sem.exe").then(|| exe.as_bytes().to_vec())
    }
    fn set_endpoint(&self, id: &str, v: Option<u32>, m: Option<bool>) -> Result<()> {
        self.w.lock().log.push(format!("endpoint {id} {v:?} {m:?}"));
        Ok(())
    }
    fn set_default(&self, id: &str) -> Result<()> {
        self.w.lock().log.push(format!("default {id}"));
        Ok(())
    }
    fn set_app(&self, p: &[u32], v: Option<u32>, m: Option<bool>) -> Result<()> {
        self.w.lock().log.push(format!("app {p:?} {v:?} {m:?}"));
        Ok(())
    }
    fn route_app(&self, p: &[u32], o: Option<&str>) -> Result<()> {
        self.w.lock().log.push(format!("move {p:?} {o:?}"));
        Ok(())
    }
    fn route(&self, f: &RouteSource, o: &str, g: Option<f32>) -> Result<()> {
        self.w.lock().log.push(format!("route {f:?} {o} {g:?}"));
        Ok(())
    }
    fn verify(&self, _: &Path) -> Result<Signature> {
        Ok(self.w.lock().signature.clone())
    }
}

struct Lab {
    e: Arc<Engine>,
    sys: Arc<Fake>,
    events: Arc<Mutex<Vec<(String, Value)>>>,
    dir: tempfile::TempDir,
}

/// Monta os nós PnP correspondentes às interfaces do simulador.
fn lab(hid: sim::SimOpener, mut ifaces: Vec<HidIface>, name: &str) -> Lab {
    let (v, p) = (ifaces[0].vid, ifaces[0].pid);
    let mut nodes = vec![Node { id: format!(r"USB\VID_{v:04X}&PID_{p:04X}\1"), class: "USB".into(), container: Some("c1".into()), bus_name: Some(name.into()), ..Default::default() }];
    for (n, i) in ifaces.iter_mut().enumerate() {
        let id = format!(r"HID\VID_{v:04X}&PID_{p:04X}&MI_{n:02}\7&{n}");
        i.path = format!(r"\\?\{}#{{x}}", id.replace('\\', "#"));
        nodes.push(Node { id, class: "HIDClass".into(), container: Some("c1".into()), ..Default::default() });
    }
    let sys = Arc::new(Fake { w: Mutex::new(World { nodes, ifaces, ..Default::default() }), hid });
    let events = Arc::new(Mutex::new(vec![]));
    let ev = events.clone();
    let dir = tempfile::tempdir().unwrap();
    let e = Engine::new(sys.clone(), Store::memory(), dir.path().into(), "0.0.0", Box::new(move |k, v| ev.lock().push((k.into(), v))));
    e.refresh();
    Lab { e, sys, events, dir }
}

fn call(l: &Lab, c: &str, a: Value) -> Result<Value> {
    l.e.call(c, &a)
}
fn first(l: &Lab) -> Value {
    l.e.snapshot()["devices"][0].clone()
}
fn value(c: &Value, id: &str) -> Value {
    c.as_array().unwrap().iter().find(|c| c["id"] == id).unwrap_or_else(|| panic!("sem {id}: {c}"))["value"].clone()
}

#[test]
fn mouse_is_read_written_and_restored() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "PRO X SUPERLIGHT 2");
    let d = first(&l);
    assert_eq!((d["level"].as_str(), d["identification"].as_str()), (Some("yellow"), Some("device")), "{d}");
    assert!(d["battery"]["percent"].is_u64());
    let id = d["id"].clone();
    let before = call(&l, "devices.controls", json!({"device": id})).unwrap();
    let old = value(&before, "polling_rate");
    let rate = |v: Value| json!({"device": id, "values": {"polling_rate": v}});
    assert_ne!(old, json!(500));
    let r = call(&l, "devices.apply", rate(json!(500))).unwrap();
    assert_eq!(value(&r, "polling_rate"), 500);
    assert!(call(&l, "devices.apply", rate(json!(12345))).is_err());
    assert!(call(&l, "devices.apply", json!({"device": id, "values": {"inexistente": 1}})).is_err());
    let r = call(&l, "devices.restore", json!({"device": id})).unwrap();
    assert_eq!(value(&r, "polling_rate"), old);
}

#[test]
fn receiver_children_are_devices() {
    let (o, i, _) = sim::lightspeed_receiver();
    let l = lab(o, i, "USB Receiver");
    let s = l.e.snapshot();
    let d = &s["devices"][0];
    assert_eq!(s["devices"].as_array().unwrap().len(), 1, "{s}");
    assert_eq!((d["kind"].as_str(), d["connection"].as_str(), d["connected"].as_bool()), (Some("mouse"), Some("wireless"), Some(true)));
    assert!(!call(&l, "devices.controls", json!({"device": d["id"]})).unwrap().as_array().unwrap().is_empty());
}

#[test]
fn profile_captures_and_reapplies() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "PRO X SUPERLIGHT 2");
    let id = first(&l)["id"].clone();
    let set = |v: u32| call(&l, "devices.apply", json!({"device": id, "values": {"polling_rate": v}})).unwrap();
    set(500);
    let p = call(&l, "profiles.save", json!({"profile": {"name": "Jogo", "enabled": true, "executables": ["cs2.exe"]}})).unwrap();
    call(&l, "profiles.capture", json!({"id": p})).unwrap();
    set(1000);
    call(&l, "profiles.capture", json!({"id": "global"})).unwrap();
    let rate = || value(&call(&l, "devices.controls", json!({"device": id})).unwrap(), "polling_rate");
    // Entra no jogo, alterna para fora e fecha.
    l.sys.w.lock().foreground = Some((7, r"C:\Jogos\cs2.exe".into()));
    l.sys.w.lock().running = vec!["cs2.exe".into()];
    l.e.tick();
    assert_eq!((l.e.snapshot()["activeProfile"].clone(), rate()), (p.clone(), json!(500)));
    l.sys.w.lock().foreground = Some((8, r"C:\Windows\explorer.exe".into()));
    l.e.tick();
    assert_eq!(l.e.snapshot()["activeProfile"], p);
    l.sys.w.lock().running.clear();
    l.e.tick();
    assert_eq!((l.e.snapshot()["activeProfile"].clone(), rate()), (json!("global"), json!(1000)));
    assert!(call(&l, "profiles.delete", json!({"id": "global"})).is_err());
}

#[test]
fn write_only_device_shows_last_written_value() {
    let (o, i, ..) = sim::pulsefire_dart();
    let l = lab(o, i, "Pulsefire Dart");
    let id = first(&l)["id"].clone();
    let c = call(&l, "devices.controls", json!({"device": id})).unwrap();
    let r = c.as_array().unwrap().iter().find(|c| c["id"] == "polling_rate").unwrap().clone();
    assert!(r["value"].is_null() && r["note"].is_string(), "{r}");
    call(&l, "devices.apply", json!({"device": id, "values": {"polling_rate": 500}})).unwrap();
    assert_eq!(value(&call(&l, "devices.controls", json!({"device": id})).unwrap(), "polling_rate"), 500);
}

#[test]
fn unplugging_notifies_and_empties() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "PRO X SUPERLIGHT 2");
    call(&l, "settings.set", json!({"patch": {"notifications": {"battery": true, "connection": true, "downloads": true, "profiles": false}}})).unwrap();
    l.sys.w.lock().nodes.clear();
    l.e.refresh();
    assert_eq!(l.e.snapshot()["devices"], json!([]));
    assert!(l.events.lock().iter().any(|(k, v)| k == "notify" && v["body"] == "Desconectado"));
}

#[test]
fn low_battery_warns_once() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "PRO X SUPERLIGHT 2");
    let put = |p: u8, at: i64| {
        l.e.state.lock().devices[0].battery =
            Some(BatteryReading { battery: Battery { percent: Some(p), charging: false, millivolts: None, from_voltage: false }, at, source: "protocol".into() });
        l.e.after_battery();
        l.events.lock().iter().filter(|(k, _)| k == "notify").count()
    };
    let t = now_ms() + 1;
    assert_eq!((put(21, t), put(20, t + 1), put(19, t + 2), put(10, t + 3)), (0, 1, 1, 2));
    let b = call(&l, "battery.overview", json!({})).unwrap();
    assert_eq!(b[0]["analysis"]["hours_left"], Value::Null, "sem uso observado não há estimativa");
}

#[test]
fn monitor_by_ddc() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "x");
    {
        let mut w = l.sys.w.lock();
        w.nodes = vec![Node { id: r"DISPLAY\AOC2402\5&1".into(), class: "Monitor".into(), container: Some("m".into()), bus_name: Some("24G2".into()), ..Default::default() }];
        w.ifaces.clear();
        w.monitor = Some(Monitor { instance: r"DISPLAY\AOC2402\5&1".into(), brightness: Some((60, 100)), contrast: None, vcp: vec![], screen: None });
    }
    l.e.refresh();
    let d = first(&l);
    assert_eq!((d["vendor"].as_str(), d["model"].as_str(), d["groups"][0].as_str()), (Some("AOC"), Some("24G2"), Some("screen")));
    let r = call(&l, "devices.apply", json!({"device": d["id"], "values": {"brightness": 35}})).unwrap();
    assert_eq!(value(&r, "brightness"), 35);
}

#[test]
fn mixer_only_touches_what_changed() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "x");
    let ep = |id: &str, capture, is_default| Endpoint { id: id.into(), name: id.into(), capture, volume: 50, is_default, ..Default::default() };
    l.sys.w.lock().audio = AudioSnapshot {
        endpoints: vec![ep("A", false, true), ep("B", false, false), ep("MIC", true, true)],
        apps: vec![AppAudio { id: "game.exe".into(), name: "Game".into(), pids: vec![9], volume: 80, muted: false, output: "A".into() }],
    };
    assert_eq!(call(&l, "audio.icon", json!({"id": "game.exe"})).unwrap(), "data:image/png;base64,Z2FtZS5leGU=");
    assert_eq!(call(&l, "audio.icon", json!({"id": "fora-do-mixer.exe"})).unwrap(), Value::Null);
    let mut s = call(&l, "audio.state", json!({})).unwrap();
    call(&l, "audio.set", json!({"state": s})).unwrap();
    assert_eq!(l.sys.w.lock().log, Vec::<String>::new());
    s["outputs"][1]["isDefault"] = json!(true);
    s["outputs"][0]["isDefault"] = json!(false);
    s["sources"][1]["sends"][0]["output"] = json!("B");
    s["sources"][1]["sends"].as_array_mut().unwrap().push(json!({"output": "A", "volume": 40, "muted": false}));
    call(&l, "audio.set", json!({"state": s})).unwrap();
    assert_eq!(l.sys.w.lock().log, ["default B", "move [9] Some(\"B\")", "route Process(9) A Some(0.5)"]);
    l.sys.w.lock().log.clear();
    s["outputs"][1]["isDefault"] = json!(false);
    s["sources"][1]["sends"].as_array_mut().unwrap().pop();
    s["sources"][1]["sends"][0]["output"] = json!("A");
    call(&l, "audio.set", json!({"state": s})).unwrap();
    assert_eq!(l.sys.w.lock().log, ["route Process(9) A None"]);
}

#[test]
fn driver_center_reports_installed_and_relevant_software() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "PRO X SUPERLIGHT 2");
    l.sys.w.lock().apps = vec![App { name: "Logitech G HUB".into(), version: "2020.1.1".into(), ..Default::default() }];
    l.sys.w.lock().running = vec!["LGHUB_AGENT.EXE".into()];
    let v = call(&l, "drivers.list", json!({})).unwrap();
    let g = &v[0];
    assert_eq!((g["id"].as_str(), g["installed"]["version"].as_str(), g["update"].as_bool(), g["running"].as_bool()), (Some("logitech-ghub"), Some("2020.1.1"), Some(true), Some(true)));
    assert!(call(&l, "drivers.install", json!({"id": "logitech-ghub"})).is_err(), "instalar sem baixar");
    assert!(call(&l, "drivers.download", json!({"id": "hyperx-ngenuity"})).is_err(), "sem download verificável");
    assert_eq!(drivers::compare("10.2.7600.1", "10.2.7700"), std::cmp::Ordering::Less);
}

#[test]
fn report_has_no_private_data() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "PRO X SUPERLIGHT 2");
    let id = first(&l)["id"].clone();
    call(&l, "devices.patch", json!({"device": id, "patch": {"nickname": "Mouse da sala"}})).unwrap();
    assert_eq!(first(&l)["nickname"], "Mouse da sala");
    let r = call(&l, "compat.report", json!({})).unwrap().to_string();
    assert!(!r.contains("Mouse da sala") && r.contains("polling_rate"));
    call(&l, "compat.export", json!({})).unwrap();
    assert_eq!(std::fs::read_dir(l.dir.path().join("exportados")).unwrap().count(), 1);
    assert!(call(&l, "devices.patch", json!({"device": id, "patch": {"written": {}}})).is_err());
}

#[test]
fn backup_round_trip() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "x");
    call(&l, "settings.set", json!({"patch": {"theme": "light"}})).unwrap();
    let b = l.e.store.export().unwrap().to_string();
    call(&l, "settings.set", json!({"patch": {"theme": "dark"}})).unwrap();
    call(&l, "backup.import", json!({"text": b})).unwrap();
    assert_eq!(call(&l, "settings.get", json!({})).unwrap()["theme"], "light");
    assert!(call(&l, "backup.import", json!({"text": "oi"})).is_err());
}

#[test]
fn screen_mode_waits_for_confirmation() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "x");
    let m = |w, h, hz| Mode { w, h, hz };
    {
        let mut w = l.sys.w.lock();
        w.nodes = vec![Node { id: r"DISPLAY\AOC2402\5&1".into(), class: "Monitor".into(), container: Some("m".into()), bus_name: Some("24G2".into()), ..Default::default() }];
        w.ifaces.clear();
        w.monitor = Some(Monitor {
            instance: r"DISPLAY\AOC2402\5&1".into(),
            brightness: Some((60, 100)),
            contrast: None,
            vcp: vec![Vcp { code: 0x60, current: 0x0f, max: 0, values: vec![0x0f, 0x11, 0xf1] }, Vcp { code: 0x14, current: 5, max: 0, values: vec![5] }],
            screen: Some(Screen { mode: m(1920, 1080, 60), modes: vec![m(1920, 1080, 144), m(1920, 1080, 60), m(1280, 720, 60)], rotation: 0, hdr: Some(false), primary: true, total: 1, native: Some((1920, 1080)) }),
        });
    }
    l.e.refresh();
    let id = first(&l)["id"].clone();
    let apply = |v: Value| call(&l, "devices.apply", json!({"device": id, "values": v}));
    let now = || l.sys.w.lock().monitor.as_ref().unwrap().screen.clone().map(|s| (s.mode, s.rotation)).unwrap();
    let c = call(&l, "devices.controls", json!({"device": id})).unwrap();
    let find = |k: &str| c.as_array().unwrap().iter().find(|x| x["id"] == k).cloned();
    assert_eq!(find("input").unwrap()["options"].as_array().unwrap().len(), 2, "valor próprio do fabricante não ganha nome inventado");
    assert!(find("preset").is_none() && find("primary").is_none(), "sem escolha não há ajuste");

    // Combinação que a tela não declarou nunca chega ao Windows.
    assert!(apply(json!({"mode": {"w": 1280, "h": 720, "hz": 144}})).is_err());
    assert!(l.sys.w.lock().log.is_empty());

    let fast = json!({"mode": {"w": 1920, "h": 1080, "hz": 144}});
    let r = apply(fast.clone()).unwrap();
    assert_eq!(value(&r, "mode")["hz"], 144);
    assert!(l.sys.w.lock().log[0].contains("save: false"), "sem confirmação nada é gravado");
    call(&l, "screen.back", json!({})).unwrap();
    assert_eq!(now(), (m(1920, 1080, 60), 0));

    // Duas tentativas seguidas voltam ao último modo confirmado; girar troca largura e altura.
    apply(fast.clone()).unwrap();
    apply(json!({"rotation": 1})).unwrap();
    assert_eq!(now(), (m(1080, 1920, 144), 1));
    call(&l, "screen.back", json!({})).unwrap();
    assert_eq!(now(), (m(1920, 1080, 60), 0));

    apply(fast).unwrap();
    call(&l, "screen.keep", json!({})).unwrap();
    call(&l, "screen.back", json!({})).unwrap();
    assert_eq!(now(), (m(1920, 1080, 144), 0), "confirmado não volta");
    assert!(l.sys.w.lock().log.last().unwrap().contains("save: true"));
}

/// Receptor de várias marcas que anuncia o teclado das macros antes do mouse.
#[test]
fn delux_names_itself_and_reports_charge() {
    let (o, i, h) = sim::delux(0xFA60);
    let l = lab(o.clone(), i, "2.4G Wireless Receiver");
    let d = first(&l);
    assert_eq!((d["kind"].as_str(), d["identification"].as_str()), (Some("mouse"), Some("ambiguous")), "{d}");
    assert!(d["battery"].is_null() && d["candidates"].as_array().unwrap().iter().any(|c| c == "M900 Pro"));
    o.push(&[3, 0x3D, 0x40, 1, 64]);
    l.e.listen();
    let d = first(&l);
    assert_eq!((d["vendor"].as_str(), d["model"].as_str(), d["identification"].as_str()), (Some("Delux"), Some("M900 Pro"), Some("device")), "{d}");
    assert_eq!((d["battery"]["percent"].as_u64(), d["level"].as_str()), (Some(64), Some("yellow")));
    // Dormindo, continua com o nome que ele mesmo deu e a última carga.
    l.e.refresh();
    let d = first(&l);
    assert_eq!((d["model"].as_str(), d["battery"]["percent"].as_u64()), (Some("M900 Pro"), Some(64)));
    // A leitura periódica acompanha a carga.
    o.push(&[3, 0x3D, 0x40, 1, 63]);
    l.e.poll_battery();
    assert_eq!(first(&l)["battery"]["percent"], 63);
    // Escolha à mão vence o código recebido.
    call(&l, "devices.patch", json!({"device": d["id"], "patch": {"model": "M900 Pro 8K"}})).unwrap();
    assert_eq!(first(&l)["model"], "M900 Pro 8K");
    assert!(h.lock().sent.is_empty());
}

/// Parado ao abrir o aplicativo, o mouse só se apresenta quando alguém mexe nele.
#[test]
fn delux_moved_later_gets_its_controls() {
    let (o, i, _) = sim::delux(0xFA65);
    let l = lab(o.clone(), i, "2.4G Wireless Receiver");
    call(&l, "devices.patch", json!({"device": first(&l)["id"], "patch": {"model": "M900 Pro"}})).unwrap();
    let mut tries = BTreeMap::new();
    l.e.wake(&mut tries);
    assert_eq!(first(&l)["groups"], json!([]));
    o.push(&[3, 0x3D, 0x40, 1, 64]);
    l.e.wake(&mut tries);
    let d = first(&l);
    assert!(d["groups"].as_array().unwrap().contains(&json!("sensor")), "{d}");
    assert_eq!(d["battery"]["percent"], 64);
}

/// O receptor de 8000 Hz serve a vários códigos: cada um recebe o seu, e o motivo de faltar ajuste aparece.
#[test]
fn delux_8k_is_adjustable_and_survives_a_restart() {
    let (o, i, h) = sim::delux(0xFA65);
    let l = lab(o.clone(), i.clone(), "2.4G Wireless Receiver");
    let id = first(&l)["id"].clone();
    call(&l, "devices.patch", json!({"device": id, "patch": {"model": "M900 Pro"}})).unwrap();
    assert!(first(&l)["note"].as_str().unwrap().contains("Mexa nele"));
    let mut tries = BTreeMap::new();
    o.push(&[3, 0x32, 0x40, 1, 64]);
    l.e.wake(&mut tries);
    let d = first(&l);
    assert!(d["note"].as_str().unwrap().contains("código 32") && d["announced"] == "M800 Pro (código 32)", "{d}");
    o.push(&[3, 0x3F, 0x40, 1, 64]);
    l.e.wake(&mut tries);
    let d = first(&l);
    assert_eq!((d["model"].as_str(), d["announced"].as_str()), (Some("M900 Pro"), Some("M900 Pro 8K (código 3F)")));
    assert!(d["groups"].as_array().unwrap().contains(&json!("sensor")), "{d}");
    // Outro aviso do Windows não encerra a conversa nem apaga os ajustes.
    l.e.refresh();
    l.e.refresh();
    assert!(first(&l)["groups"].as_array().unwrap().contains(&json!("sensor")));
    // Reabrir com o mouse calado: a sessão nova já sabe quem ele é.
    l.e.state.lock().sessions.clear();
    l.e.refresh();
    let d = first(&l);
    assert!(d["groups"].as_array().unwrap().contains(&json!("sensor")), "{d}");
    assert!(!call(&l, "devices.controls", json!({"device": id})).unwrap().as_array().unwrap().is_empty());
    assert!(h.lock().sent.is_empty());
}

/// O mouse não deixa ler o que tem gravado: a primeira gravação leva tudo, as seguintes só o que mudou.
#[test]
fn delux_is_adjusted_and_remembered() {
    let (o, i, h) = sim::delux(0xFA65);
    let l = lab(o.clone(), i, "2.4G Wireless Receiver");
    let id = first(&l)["id"].clone();
    let read = || call(&l, "devices.controls", json!({"device": id})).unwrap();
    // Escolher o modelo à mão muda a ficha, mas não libera ajustes: quem libera é o mouse.
    call(&l, "devices.patch", json!({"device": id, "patch": {"model": "M900 Pro"}})).unwrap();
    assert_eq!((read(), first(&l)["groups"].clone()), (json!([]), json!([])));
    o.push(&[3, 0x3D, 0x40, 1, 64]);
    l.e.listen();
    let c = read();
    assert!(first(&l)["groups"].as_array().unwrap().contains(&json!("sensor")));
    assert!(c.as_array().unwrap().iter().all(|c| c["value"].is_null() && !c["factory"].is_null()), "{c}");
    let apply = |v: Value| call(&l, "devices.apply", json!({"device": id, "values": v}));
    assert!(apply(json!({"lod": 2})).is_err() && h.lock().sent.is_empty(), "sozinho, levaria valores inventados junto");
    let all: Map<String, Value> = c.as_array().unwrap().iter().map(|c| (c["id"].as_str().unwrap().into(), c["factory"].clone())).collect();
    assert!(apply(json!(all)).unwrap().as_array().unwrap().iter().all(|c| !c["value"].is_null()));
    assert_eq!(h.lock().sent.len(), 4, "abertura e três pacotes");
    assert_eq!(value(&apply(json!({"lod": 2})).unwrap(), "lod"), 2);
    assert_eq!(h.lock().sent.len(), 6);
    assert!(call(&l, "devices.restore", json!({"device": id})).is_ok());
    assert_eq!(value(&read(), "lod"), 1);
    // Falha no meio: o que chegou fica lembrado, o que não chegou não.
    assert!(apply(json!({"dpi": all["dpi"], "sensor_mode": "low"})).is_err());
    assert_eq!(value(&read(), "sensor_mode"), "gaming");
}

#[test]
fn cable_and_unknown_numbers_of_the_same_family_work() {
    let (o, i, _) = sim::delux(0xFA24);
    let d = first(&lab(o, i, "Wired Gaming Mouse"));
    assert_eq!((d["kind"].as_str(), d["vendor"].as_str(), d["model"].as_str()), (Some("mouse"), Some("Delux"), Some("M900 Pro")), "{d}");
    // Número ainda não catalogado: o mouse se apresenta do mesmo jeito.
    let (o, i, _) = sim::delux(0xFA99);
    o.push(&[3, 0x3D, 0x40, 1, 40]);
    let d = first(&lab(o, i, "2.4G Wireless Receiver"));
    assert_eq!((d["kind"].as_str(), d["model"].as_str(), d["battery"]["percent"].as_u64()), (Some("mouse"), Some("M900 Pro"), Some(40)), "{d}");
    assert_eq!(d["vendor"], "Delux", "{d}");
}

#[test]
fn unknown_device_can_be_corrected_by_hand() {
    let (o, mut i, _) = sim::delux(0x0001);
    i.truncate(2);
    i.iter_mut().for_each(|x| x.vid = 0x1234);
    let l = lab(o, i, "Aparelho sem marca");
    let d = first(&l);
    assert_eq!(d["kind"], "keyboard");
    let patch = |p: Value| call(&l, "devices.patch", json!({"device": d["id"], "patch": p}));
    assert!(patch(json!({"kind": "geladeira"})).is_err());
    patch(json!({"kind": "mouse", "model": "Delux M900 Pro"})).unwrap();
    let n = first(&l);
    assert_eq!((n["kind"].as_str(), n["vendor"].as_str(), n["model"].as_str(), n["protocol"].as_str()), (Some("mouse"), Some("Delux"), Some("M900 Pro"), None), "{n}");
    patch(json!({"kind": null, "model": null})).unwrap();
    assert_eq!(first(&l)["kind"], "keyboard");
}

#[test]
fn photos_outside_the_catalog_are_refused() {
    let (o, i, _) = sim::superlight2();
    let l = lab(o, i, "x");
    for u in ["https://www.deluxworld.com/outra.png", "https://exemplo.com/a.png", "file:///etc/passwd"] {
        assert!(matches!(call(&l, "photo.fetch", json!({"url": u})), Err(Error::Untrusted(_))), "{u}");
    }
}

#[test]
fn mouse_that_wakes_up_is_read_without_replugging() {
    let (o, i, h) = sim::lightspeed_receiver();
    h.lock().asleep = true;
    let l = lab(o, i, "USB Receiver");
    let d = first(&l);
    assert_eq!((d["kind"].as_str(), d["model"].as_str(), d["connected"].as_bool()), (Some("mouse"), Some("PRO X SUPERLIGHT 2"), Some(false)));
    let mut tries = BTreeMap::new();
    l.e.wake(&mut tries);
    assert_eq!(first(&l)["connected"], false);
    h.lock().asleep = false;
    l.e.wake(&mut tries);
    let d = first(&l);
    assert_eq!((d["connected"].as_bool(), d["battery"]["percent"].as_u64()), (Some(true), Some(76)));
    // Um valor que o sensor não tem vira o vizinho aceito, sem erro.
    let r = call(&l, "devices.apply", json!({"device": d["id"], "values": {"dpi": {"active": 0, "stages": [{"x": 1603, "y": 1603}]}, "polling_rate": 2000}})).unwrap();
    assert_eq!((value(&r, "dpi")["stages"][0]["x"].as_u64(), value(&r, "polling_rate").as_u64()), (Some(1600), Some(2000)));
    assert!(!h.lock().onboard);
}

/// Entrada USB do notebook marcada como parte do computador: o que ficou de fora aparece no Diagnóstico e pode ser trazido.
#[test]
fn hidden_part_can_be_brought_to_the_home_page() {
    let (o, mut i, _) = sim::delux(0x0001);
    i.truncate(1);
    i[0].vid = 0x1234;
    let l = lab(o, i, "Teclado interno");
    let top = l.sys.w.lock().nodes[0].id.clone();
    for n in &mut l.sys.w.lock().nodes {
        n.container = Some("00000000-0000-0000-ffff-ffffffffffff".into());
        n.parent = (n.id != top).then(|| top.clone());
    }
    l.e.refresh();
    assert!(l.e.snapshot()["devices"].as_array().unwrap().is_empty());
    let s = call(&l, "diag.seen", json!({})).unwrap()[0].clone();
    assert_eq!((s["usb"].as_str(), s["state"].as_str(), s["internal"].as_bool()), (Some("1234:0001"), Some("hidden"), Some(true)), "{s}");
    call(&l, "devices.patch", json!({"device": s["device"], "patch": {"show": true}})).unwrap();
    assert_eq!(first(&l)["id"], s["device"]);
    let s = call(&l, "diag.seen", json!({})).unwrap()[0].clone();
    assert_eq!((s["state"].as_str(), s["byHand"].as_bool()), (Some("shown"), Some(true)));
    call(&l, "devices.patch", json!({"device": s["device"], "patch": {"show": null}})).unwrap();
    assert!(l.e.snapshot()["devices"].as_array().unwrap().is_empty());
}
