//! `--autoteste [arquivo]`: percorre as chamadas de leitura ao Windows desta máquina e grava o
//! resultado. Não altera nada; é o que o CI executa no aplicativo instalado.
use serde_json::{Map, Value, json};
use std::time::Instant;

pub fn run(out: Option<&str>) -> i32 {
    let dir = std::env::temp_dir().join(format!("chico-autoteste-{}", std::process::id()));
    let e = match crate::engine(&dir, env!("CARGO_PKG_VERSION"), Box::new(|_, _| {})) {
        Ok(e) => e,
        Err(x) => return finish(out, json!({"error": x.to_string()}), 1),
    };
    let mut r = Map::new();
    let mut bad = 0;
    for cmd in ["devices.refresh", "drivers.list", "audio.state", "battery.overview", "compat.report", "compat.catalog", "settings.get"] {
        let t = Instant::now();
        let x = e.call(cmd, &json!({}));
        let ms = t.elapsed().as_millis() as u64;
        r.insert(
            cmd.into(),
            match x {
                Ok(v) => json!({"ok": true, "ms": ms, "value": v}),
                Err(x) => {
                    bad = 1;
                    json!({"ok": false, "ms": ms, "error": x.to_string()})
                }
            },
        );
    }
    let sys = crate::system();
    if let Ok(s) = &sys {
        let exe = std::path::PathBuf::from(r"C:\Windows\explorer.exe");
        r.insert("nodes".into(), json!(s.nodes().map(|n| n.len()).unwrap_or(0)));
        r.insert("ifaces".into(), json!(s.ifaces().map(|n| n.len()).unwrap_or(0)));
        r.insert("apps".into(), json!(s.apps().map(|n| n.len()).unwrap_or(0)));
        r.insert("signature".into(), json!(s.verify(&exe).ok()));
        r.insert("unsigned".into(), json!(std::env::current_exe().ok().and_then(|p| s.verify(&p).ok())));
        r.insert("raw_input".into(), json!(s.input_test(Some(Box::new(|_| {}))).and_then(|_| s.input_test(None)).is_ok()));
        r.insert("levels".into(), json!(s.levels().map_err(|e| e.to_string()).is_ok()));
    }
    drop(e);
    let _ = std::fs::remove_dir_all(&dir);
    finish(out, Value::Object(r), bad)
}

fn finish(out: Option<&str>, v: Value, code: i32) -> i32 {
    let s = serde_json::to_string_pretty(&v).unwrap_or_default();
    match out {
        Some(p) => std::fs::write(p, s).map(|_| code).unwrap_or(2),
        None => {
            println!("{s}");
            code
        }
    }
}
