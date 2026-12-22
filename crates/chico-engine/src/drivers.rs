//! Central de drivers: o que está instalado, download oficial, conferência e instalação autorizada.
use crate::Engine;
use chico_core::catalog::{Download, Software};
use chico_core::{Error, Result, tr};
use chico_platform::{App, download};
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[derive(Clone, Default)]
struct Job {
    /// `downloading`, `verifying`, `ready`, `installing`, `done` ou `failed`.
    state: &'static str,
    received: u64,
    total: Option<u64>,
    signer: Option<String>,
    error: Option<String>,
    reboot: bool,
    file: PathBuf,
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct Transfers(Mutex<HashMap<String, Job>>);

/// Compara só os números: "10.2.7600.1" contra "10.2.7700".
pub fn compare(a: &str, b: &str) -> Ordering {
    let n = |s: &str| s.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).map(|p| p.parse().unwrap_or(0)).collect::<Vec<u64>>();
    let (a, b) = (n(a), n(b));
    (0..a.len().max(b.len())).map(|i| a.get(i).unwrap_or(&0).cmp(b.get(i).unwrap_or(&0))).find(|o| o.is_ne()).unwrap_or(Ordering::Equal)
}

fn installed<'a>(s: &Software, apps: &'a [App]) -> Option<&'a App> {
    s.detect.iter().find_map(|p| apps.iter().find(|a| a.name.to_lowercase().starts_with(&p.to_lowercase())))
}

fn expand(p: &str) -> String {
    let mut s = p.to_string();
    for v in ["ProgramFiles(x86)", "ProgramFiles", "LocalAppData"] {
        if let Ok(x) = std::env::var(v) {
            s = s.replace(&format!("%{v}%"), &x);
        }
    }
    s
}

impl Engine {
    pub(crate) fn drivers(&self) -> Result<Value> {
        let apps = self.sys.apps()?;
        let running = self.sys.running().unwrap_or_default();
        let devices = self.state.lock().devices.clone();
        let jobs = self.transfers.0.lock().clone();
        let mut out = vec![];
        for s in &self.catalog.software {
            let used: Vec<&str> = devices.iter().filter(|d| d.software.contains(&s.id)).map(|d| d.title()).collect();
            let app = installed(s, &apps);
            let d = s.download.as_ref();
            let update = match (app, d) {
                (Some(a), Some(d)) if !d.version.is_empty() && !a.version.is_empty() => compare(&d.version, &a.version).is_gt(),
                _ => false,
            };
            let exe = s.executable.as_deref().map(expand).filter(|p| Path::new(p).is_file());
            out.push(json!({
                "id": s.id, "name": s.name, "kind": s.kind, "page": s.page, "notice": s.notice,
                "vendor": self.catalog.vendor(&s.vendor).map(|v| v.name.clone()).unwrap_or(s.vendor.clone()),
                "installed": app.map(|a| json!({"version": a.version, "publisher": a.publisher})),
                "launchable": exe.is_some(),
                "running": s.conflicts.iter().any(|c| running.iter().any(|r| r.eq_ignore_ascii_case(c))),
                "download": d.map(|d| json!({"version": d.version, "format": d.format})),
                "update": update, "devices": used,
                "transfer": jobs.get(&s.id).map(view),
            }));
        }
        let rank = |v: &Value| (v["devices"].as_array().is_none_or(|d| d.is_empty()), v["installed"].is_null());
        out.sort_by_key(rank);
        Ok(json!(out))
    }

    fn job(&self, id: &str, f: impl FnOnce(&mut Job)) {
        let v = {
            let mut j = self.transfers.0.lock();
            let j = j.entry(id.into()).or_default();
            f(j);
            view(j)
        };
        (self.emit)("transfer", json!({"id": id, "transfer": v}));
    }

    fn source(&self, id: &str) -> Result<(Software, Download)> {
        let s = self.catalog.software(id).ok_or_else(|| Error::NotFound(id.into()))?;
        let d = s.download.clone().ok_or_else(|| Error::unsupported(tr("o fabricante não oferece download direto verificável; use a página oficial")))?;
        Ok((s.clone(), d))
    }

    pub(crate) fn download(self: &Arc<Self>, id: String) -> Result<()> {
        let (s, d) = self.source(&id)?;
        let busy = |j: &Job| ["downloading", "verifying", "installing"].contains(&j.state);
        if self.transfers.0.lock().get(&id).is_some_and(busy) {
            return Ok(());
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let c = cancel.clone();
        self.job(&id, |j| *j = Job { state: "downloading", cancel: c, ..Default::default() });
        let e = self.clone();
        std::thread::spawn(move || {
            let dir = e.dir.join("downloads");
            let req = download::Request { url: &d.url, dir: &dir, file: &d.file, sha256: d.sha256.as_deref() };
            let mut last = 0u64;
            let r = download::fetch(&req, &cancel, &mut |got, total| {
                if got - last.min(got) > 1 << 19 || Some(got) == total {
                    last = got;
                    e.job(&id, |j| (j.received, j.total) = (got, total));
                }
            })
            .and_then(|p| {
                e.job(&id, |j| j.state = "verifying");
                e.trusted(&p, &d).map(|s| (p, s))
            });
            match r {
                Ok((p, signer)) => {
                    e.job(&id, |j| (j.state, j.file, j.signer) = ("ready", p, signer));
                    if e.settings().notifications.downloads {
                        e.notify(s.name, tr("Download conferido e pronto para instalar").into());
                    }
                }
                Err(_) if cancel.load(Relaxed) => {
                    e.transfers.0.lock().remove(&id);
                    (e.emit)("transfer", json!({"id": id, "transfer": null}));
                }
                Err(x) => e.job(&id, |j| (j.state, j.error) = ("failed", Some(x.to_string()))),
            }
        });
        Ok(())
    }

    /// Hash publicado ou assinatura do fabricante. Sem um dos dois o arquivo é apagado.
    fn trusted(&self, p: &Path, d: &Download) -> Result<Option<String>> {
        let r = (|| {
            if let Some(h) = &d.sha256
                && !download::sha256(p)?.eq_ignore_ascii_case(h)
            {
                return Err(Error::Untrusted(tr("o arquivo baixado não é o publicado pelo fabricante e foi apagado").into()));
            }
            if d.signers.is_empty() {
                return if d.sha256.is_some() { Ok(None) } else { Err(Error::Untrusted(tr("arquivo sem forma de conferência").into())) };
            }
            let s = self.sys.verify(p)?;
            let who = s.signer.clone().unwrap_or_default();
            if !s.trusted || !d.signers.iter().any(|x| who.to_lowercase().contains(&x.to_lowercase())) {
                let why = s.error.unwrap_or_else(|| format!("{}: {who}", tr("assinado por")));
                return Err(Error::Untrusted(format!("{} ({why})", tr("a assinatura digital não é do fabricante e o arquivo foi apagado"))));
            }
            Ok(s.signer)
        })();
        if matches!(r, Err(Error::Untrusted(_))) {
            let _ = std::fs::remove_file(p);
        }
        r
    }

    pub(crate) fn cancel(&self, id: &str) {
        if let Some(j) = self.transfers.0.lock().get(id) {
            j.cancel.store(true, Relaxed);
        }
    }

    /// Só é chamada pelo botão de instalar. O Windows ainda pede a permissão do usuário.
    pub(crate) fn install(self: &Arc<Self>, id: String) -> Result<()> {
        let (_, d) = self.source(&id)?;
        let file = self.transfers.0.lock().get(&id).filter(|j| j.state == "ready").map(|j| j.file.clone());
        let file = file.ok_or_else(|| Error::invalid(tr("baixe o arquivo antes de instalar")))?;
        if d.format == "zip" {
            return self.sys.reveal(&file);
        }
        self.job(&id, |j| j.state = "installing");
        let e = self.clone();
        std::thread::spawn(move || {
            // O arquivo pode ter sido trocado desde o download: confere de novo na hora de abrir.
            let r = e.trusted(&file, &d).and_then(|_| e.sys.install(&file));
            const REBOOT: [u32; 2] = [3010, 1641];
            const CANCELLED: [u32; 2] = [1602, 1223];
            e.job(&id, |j| match r {
                Ok(c) if c == 0 || REBOOT.contains(&c) => {
                    j.state = "done";
                    j.reboot = c != 0;
                }
                Ok(c) if CANCELLED.contains(&c) => (j.state, j.error) = ("ready", Some(tr("instalação cancelada").into())),
                Ok(c) => (j.state, j.error) = ("failed", Some(format!("{} {c}", tr("o instalador terminou com o código")))),
                Err(x) => (j.state, j.error) = ("failed", Some(x.to_string())),
            });
            e.refresh();
            if let Ok(v) = e.drivers() {
                (e.emit)("drivers", v);
            }
        });
        Ok(())
    }

    pub(crate) fn open_software(&self, id: &str, page: bool) -> Result<()> {
        let s = self.catalog.software(id).ok_or_else(|| Error::NotFound(id.into()))?;
        if page {
            return self.sys.open(&s.page);
        }
        let p = s.executable.as_deref().map(expand).ok_or_else(|| Error::unsupported(tr("abra este programa pelo menu Iniciar")))?;
        self.sys.open(&p)
    }
}

fn view(j: &Job) -> Value {
    json!({"state": j.state, "received": j.received, "total": j.total, "signer": j.signer, "error": j.error, "reboot": j.reboot})
}
