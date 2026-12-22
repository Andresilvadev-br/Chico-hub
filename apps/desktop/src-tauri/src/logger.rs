//! Registro em arquivo, com no máximo 1 MB por sessão anterior guardada.
use log::{LevelFilter, Log, Metadata, Record};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;

struct Logger(Mutex<File>);

impl Log for Logger {
    fn enabled(&self, m: &Metadata) -> bool {
        m.level() <= log::Level::Warn || m.target().starts_with("chico")
    }
    fn log(&self, r: &Record) {
        if self.enabled(r.metadata())
            && let Ok(mut f) = self.0.lock()
        {
            let _ = writeln!(f, "{} {:5} {}: {}", chico_core::now_ms(), r.level(), r.target(), r.args());
        }
    }
    fn flush(&self) {}
}

pub fn init(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let p = dir.join("chico-hub.log");
    if p.metadata().is_ok_and(|m| m.len() > 1 << 20) {
        let _ = std::fs::rename(&p, dir.join("chico-hub.anterior.log"));
    }
    if let Ok(f) = OpenOptions::new().create(true).append(true).open(&p)
        && log::set_boxed_logger(Box::new(Logger(Mutex::new(f)))).is_ok()
    {
        log::set_max_level(LevelFilter::Info);
        std::panic::set_hook(Box::new(|p| log::error!(target: "chico", "{p}")));
    }
}
