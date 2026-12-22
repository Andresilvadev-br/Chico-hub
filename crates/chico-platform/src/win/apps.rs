//! Programas instalados: registro de desinstalação e Microsoft Store.
use crate::App;
use windows::Management::Deployment::PackageManager;
use windows_core::HSTRING;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

pub fn installed() -> Vec<App> {
    let mut out = vec![];
    for (root, path) in [
        (LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
        (LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    ] {
        registry(root, path, &mut out);
    }
    super::audio::com();
    if let Err(e) = store(&mut out) {
        log::warn!("aplicativos da Microsoft Store não lidos: {e}");
    }
    out
}

fn registry(root: &Key, path: &str, out: &mut Vec<App>) {
    let Ok(k) = root.open(path) else { return };
    let Ok(names) = k.keys() else { return };
    for n in names {
        let Ok(a) = k.open(&n) else { continue };
        let s = |v: &str| a.get_string(v).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let Some(name) = s("DisplayName") else { continue };
        if a.get_u32("SystemComponent") == Ok(1) {
            continue;
        }
        out.push(App {
            name,
            version: s("DisplayVersion").unwrap_or_default(),
            publisher: s("Publisher").unwrap_or_default(),
            location: s("InstallLocation"),
            store: false,
        });
    }
}

fn store(out: &mut Vec<App>) -> windows_core::Result<()> {
    // Texto vazio é o usuário atual; assim não precisa de privilégio de administrador.
    for p in PackageManager::new()?.FindPackagesByUserSecurityId(&HSTRING::new())? {
        if p.IsFramework().unwrap_or(true) {
            continue;
        }
        let Ok(id) = p.Id() else { continue };
        let Ok(internal) = id.Name() else { continue };
        let v = id.Version().unwrap_or_default();
        let shown = p.DisplayName().map(|s| s.to_string()).unwrap_or_default();
        let name = if shown.is_empty() || shown.starts_with("ms-resource") { internal.to_string() } else { shown };
        out.push(App {
            name,
            version: format!("{}.{}.{}.{}", v.Major, v.Minor, v.Build, v.Revision),
            publisher: p.PublisherDisplayName().map(|s| s.to_string()).unwrap_or_default(),
            location: None,
            store: true,
        });
    }
    Ok(())
}
