//! Mixer: traduz o estado desenhado pela interface em operações do Windows.
use crate::Engine;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chico_core::model::Device;
use chico_core::{Result, now_ms};
use chico_platform::{AudioSnapshot, Endpoint, RouteSource};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Send {
    pub output: String,
    pub volume: u32,
    pub muted: bool,
}

/// Envios adicionais por origem. A saída principal de um programa é do Windows e não entra aqui.
pub type Sends = HashMap<String, Vec<Send>>;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    id: String,
    volume: u32,
    muted: bool,
    is_default: bool,
}
#[derive(Debug, Clone, Deserialize)]
pub struct Source {
    id: String,
    kind: String,
    gain: u32,
    muted: bool,
    sends: Vec<Send>,
}
#[derive(Debug, Clone, Deserialize)]
pub struct Desired {
    outputs: Vec<Output>,
    sources: Vec<Source>,
}

const COLORS: [&str; 8] = ["#e8a33d", "#6875f5", "#3ecf72", "#d9574a", "#4fd0e6", "#ff79ae", "#a586ff", "#c9cf5a"];

fn color(id: &str) -> &'static str {
    COLORS[id.bytes().fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize)) % COLORS.len()]
}

/// Ganho da cópia em relação ao volume que o Windows já aplicou no programa.
fn relative(send: u32, main: u32) -> f32 {
    if main == 0 { 0.0 } else { (send as f32 / main as f32).min(1.0) }
}

impl Engine {
    fn linked(&self, e: &Endpoint) -> Option<Device> {
        self.state.lock().devices.iter().find(|d| d.links.contains(&e.id.to_lowercase())).cloned()
    }

    pub(crate) fn audio_view(&self) -> Result<Value> {
        let s = self.sys.audio()?;
        let sends = self.sends.lock().clone();
        let short = |e: &Endpoint| self.linked(e).map(|d| d.title().to_string()).unwrap_or_else(|| e.name.clone());
        let mut outputs = vec![];
        for e in s.endpoints.iter().filter(|e| !e.capture) {
            let d = self.linked(e);
            let same = s.endpoints.iter().filter(|x| !x.capture && short(x) == short(e)).count() > 1;
            outputs.push(json!({
                "id": e.id, "name": if same { e.name.clone() } else { short(e) },
                "kind": d.as_ref().map(|d| json!(d.kind)).unwrap_or(json!(if e.device.to_lowercase().contains("display") || e.device.to_lowercase().contains("nvidia") { "monitor" } else { "headphones" })),
                "vendor": d.as_ref().map(|d| &d.vendor), "model": d.as_ref().map(|d| &d.model),
                "finish": d.as_ref().and_then(|d| self.store.device_data(&d.id)["finish"].as_str().map(String::from)).unwrap_or("default".into()),
                "volume": e.volume, "muted": e.muted, "isDefault": e.is_default, "format": e.format,
            }));
        }
        let mut sources = vec![];
        for e in s.endpoints.iter().filter(|e| e.capture) {
            sources.push(json!({
                "id": e.id, "name": short(e), "kind": "input", "color": "#e9ecf1", "gain": e.volume, "muted": e.muted,
                "sends": sends.get(&e.id).cloned().unwrap_or_default(),
            }));
        }
        for a in &s.apps {
            let mut v = vec![Send { output: a.output.clone(), volume: a.volume, muted: false }];
            v.extend(sends.get(&a.id).into_iter().flatten().filter(|x| x.output != a.output).cloned());
            sources.push(json!({"id": a.id, "name": a.name, "kind": "app", "color": color(&a.id), "gain": 100, "muted": a.muted, "sends": v}));
        }
        Ok(json!({"outputs": outputs, "sources": sources}))
    }

    /// Só de programas que estão no mixer agora: a interface não escolhe o arquivo a ler.
    pub(crate) fn app_icon(&self, id: &str) -> Result<Value> {
        let known = self.sys.audio()?.apps.iter().any(|a| a.id == id);
        let png = known.then(|| self.sys.icon(id)).flatten();
        Ok(json!(png.map(|p| format!("data:image/png;base64,{}", STANDARD.encode(p)))))
    }

    /// Aplica só o que mudou em relação ao que o Windows informa agora.
    pub(crate) fn audio_set(&self, want: &Desired) -> Result<()> {
        let now = self.sys.audio()?;
        let set = |e: &Endpoint, volume: u32, muted: bool| -> Result<()> {
            let v = (e.volume != volume).then_some(volume);
            let m = (e.muted != muted).then_some(muted);
            if v.is_some() || m.is_some() { self.sys.set_endpoint(&e.id, v, m) } else { Ok(()) }
        };
        for o in &want.outputs {
            let Some(e) = now.endpoints.iter().find(|e| e.id == o.id) else { continue };
            set(e, o.volume, o.muted)?;
            if o.is_default && !e.is_default {
                self.sys.set_default(&o.id)?;
            }
        }
        for s in &want.sources {
            if s.kind == "input" {
                let Some(e) = now.endpoints.iter().find(|e| e.id == s.id) else { continue };
                set(e, s.gain, s.muted)?;
                self.route_extra(&s.id, &RouteSource::Capture(s.id.clone()), &s.sends, 100)?;
            } else {
                let Some(a) = now.apps.iter().find(|a| a.id == s.id) else { continue };
                let Some(main) = s.sends.first() else { continue };
                let muted = s.muted || main.muted;
                let v = (a.volume != main.volume).then_some(main.volume);
                let m = (a.muted != muted).then_some(muted);
                if v.is_some() || m.is_some() {
                    self.sys.set_app(&a.pids, v, m)?;
                }
                if main.output != a.output {
                    self.sys.route_app(&a.pids, Some(&main.output))?;
                }
                if let Some(pid) = a.pids.first() {
                    self.route_extra(&s.id, &RouteSource::Process(*pid), &s.sends[1..], main.volume)?;
                }
            }
        }
        Ok(())
    }

    fn route_extra(&self, id: &str, from: &RouteSource, want: &[Send], main: u32) -> Result<()> {
        let mut all = self.sends.lock();
        let had = all.get(id).cloned().unwrap_or_default();
        for old in had.iter().filter(|o| !want.iter().any(|w| w.output == o.output)) {
            self.sys.route(from, &old.output, None)?;
        }
        for w in want {
            self.sys.route(from, &w.output, Some(if w.muted { 0.0 } else { relative(w.volume, main) }))?;
        }
        if want.is_empty() { all.remove(id) } else { all.insert(id.into(), want.to_vec()) };
        Ok(())
    }

    /// Medidores: lidos só enquanto a página de áudio está aberta.
    pub(crate) fn meter(self: &Arc<Self>, on: bool) {
        let mut slot = self.metering.lock();
        if on == slot.is_some() {
            return;
        }
        if let Some(old) = slot.take() {
            old.store(false, Relaxed);
            return;
        }
        let key = Arc::new(AtomicBool::new(true));
        *slot = Some(key.clone());
        let (e, k) = (self.clone(), key.clone());
        std::thread::spawn(move || {
            // Sem saída de áudio não há o que analisar; tenta de novo, pois um fone pode ser ligado.
            while k.load(Relaxed) {
                if let Err(x) = e.sys.spectrum(&k, &|v| (e.emit)("audio-spectrum", json!(v))) {
                    log::info!("espectro: {x}");
                    std::thread::sleep(Duration::from_secs(2));
                }
            }
        });
        let e = self.clone();
        std::thread::spawn(move || {
            let mut last = now_ms();
            while key.load(Relaxed) {
                match e.sys.levels() {
                    Ok(l) => (e.emit)("audio-levels", json!(l)),
                    Err(x) => {
                        if now_ms() - last > 5000 {
                            log::warn!("medidores: {x}");
                            last = now_ms();
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(40));
            }
        });
    }

    pub(crate) fn capture_audio(&self) -> Result<Value> {
        let s: AudioSnapshot = self.sys.audio()?;
        Ok(json!(s.endpoints.iter().map(|e| json!({"id": e.id, "volume": e.volume, "muted": e.muted, "default": e.is_default, "capture": e.capture})).collect::<Vec<_>>()))
    }

    pub(crate) fn restore_audio(&self, v: &Value) -> Result<()> {
        let now = self.sys.audio()?;
        for x in v.as_array().into_iter().flatten() {
            let Some(e) = now.endpoints.iter().find(|e| x["id"] == e.id.as_str()) else { continue };
            let vol = x["volume"].as_u64().map(|v| v as u32).filter(|v| *v != e.volume);
            let mute = x["muted"].as_bool().filter(|m| *m != e.muted);
            if vol.is_some() || mute.is_some() {
                self.sys.set_endpoint(&e.id, vol, mute)?;
            }
            if x["default"] == true && !e.is_default {
                self.sys.set_default(&e.id)?;
            }
        }
        Ok(())
    }
}
