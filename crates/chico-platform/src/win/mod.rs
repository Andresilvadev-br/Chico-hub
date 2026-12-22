//! Implementação para Windows 10 e 11.
use crate::*;
use chico_protocols::hid;
use parking_lot::Mutex;

mod apps;
mod audio;
mod icon;
mod input;
mod monitor;
mod pnp;
mod route;
mod shell;
mod spectrum;
mod trust;
mod watch;

pub struct Windows {
    hid: hid::Api,
    input: Mutex<Option<input::Session>>,
    routes: route::Routes,
}

impl Windows {
    pub fn new() -> Result<Windows> {
        Ok(Windows { hid: hid::Api::new()?, input: Mutex::new(None), routes: Default::default() })
    }
}

pub(crate) fn err(e: windows_core::Error) -> Error {
    Error::Platform(format!("{} ({:#010x})", e.message().trim(), e.code().0))
}
pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub(crate) fn unwide(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())])
}

impl System for Windows {
    fn nodes(&self) -> Result<Vec<Node>> {
        pnp::nodes()
    }
    fn ifaces(&self) -> Result<Vec<HidIface>> {
        self.hid.list()
    }
    fn opener(&self) -> &dyn HidOpener {
        &self.hid
    }
    fn apps(&self) -> Result<Vec<App>> {
        Ok(apps::installed())
    }
    fn watch(&self, f: Box<dyn Fn(Change) + Send + Sync>) -> Result<()> {
        watch::start(f)
    }
    fn verify(&self, file: &std::path::Path) -> Result<Signature> {
        Ok(trust::verify(file))
    }
    fn install(&self, file: &std::path::Path) -> Result<u32> {
        shell::install(file)
    }
    fn open(&self, target: &str) -> Result<()> {
        shell::open(target)
    }
    fn reveal(&self, file: &std::path::Path) -> Result<()> {
        shell::reveal(file)
    }
    fn running(&self) -> Result<Vec<String>> {
        shell::running()
    }
    fn foreground(&self) -> Option<(u32, String)> {
        shell::foreground()
    }
    fn monitors(&self, full: bool) -> Result<Vec<Monitor>> {
        Ok(monitor::list(full))
    }
    fn set_screen(&self, instance: &str, change: crate::ScreenChange) -> Result<()> {
        monitor::set_screen(instance, change)
    }
    fn set_monitor(&self, instance: &str, control: &str, value: u32) -> Result<()> {
        monitor::set(instance, control, value)
    }
    fn audio(&self) -> Result<AudioSnapshot> {
        audio::snapshot()
    }
    fn icon(&self, exe: &str) -> Option<Vec<u8>> {
        icon::of(exe)
    }
    fn set_endpoint(&self, id: &str, volume: Option<u32>, muted: Option<bool>) -> Result<()> {
        audio::set_endpoint(id, volume, muted)
    }
    fn set_default(&self, id: &str) -> Result<()> {
        audio::set_default(id)
    }
    fn set_app(&self, pids: &[u32], volume: Option<u32>, muted: Option<bool>) -> Result<()> {
        audio::set_app(pids, volume, muted)
    }
    fn route_app(&self, pids: &[u32], output: Option<&str>) -> Result<()> {
        audio::route_app(pids, output)
    }
    fn route(&self, from: &RouteSource, output: &str, gain: Option<f32>) -> Result<()> {
        self.routes.set(from, output, gain)
    }
    fn levels(&self) -> Result<Levels> {
        audio::levels()
    }
    fn spectrum(&self, on: &std::sync::atomic::AtomicBool, sink: &dyn Fn(crate::spectrum::Spectrum)) -> Result<()> {
        spectrum::run(on, sink)
    }
    fn input_test(&self, on: Option<Box<dyn Fn(InputEvent) + Send>>) -> Result<()> {
        // A sessão anterior termina antes de a nova registrar os mesmos aparelhos.
        let mut s = self.input.lock();
        s.take();
        if let Some(f) = on {
            *s = Some(input::Session::start(f)?);
        }
        Ok(())
    }
    fn autostart(&self, on: bool) -> Result<()> {
        shell::autostart(on)
    }
    fn os(&self) -> String {
        shell::os()
    }
}
