//! Atualização pelo próprio aplicativo.
//!
//! O pacote só é aceito com a assinatura da chave embutida neste binário. A instalação é feita por
//! cima da atual, sem remover perfis, histórico ou configurações, e o aplicativo volta sozinho.
use chico_engine::Engine;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

fn view(u: Option<&Update>) -> Value {
    match u {
        Some(u) => json!({"version": u.version, "notes": u.body, "date": u.date.map(|d| d.unix_timestamp() * 1000)}),
        None => Value::Null,
    }
}

async fn check(app: &AppHandle) -> Result<Value, String> {
    let u = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    let v = view(u.as_ref());
    *app.state::<Pending>().0.lock() = u;
    let _ = app.emit("update", &v);
    Ok(v)
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Value, String> {
    check(&app).await
}

/// Baixa, confere a assinatura, instala por cima e reabre. Só roda a pedido do usuário.
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    install(&app).await
}

async fn install(app: &AppHandle) -> Result<(), String> {
    if app.state::<Pending>().0.lock().is_none() {
        check(app).await?;
    }
    let Some(u) = app.state::<Pending>().0.lock().clone() else { return Ok(()) };
    log::info!("atualizando de {} para {}", u.current_version, u.version);
    let (mut got, mut shown) = (0u64, 0u64);
    let ev = app.clone();
    let r = u
        .download_and_install(
            move |n, total| {
                got += n as u64;
                if got - shown > 1 << 18 || Some(got) == total {
                    shown = got;
                    let _ = ev.emit("update-progress", json!({"received": got, "total": total}));
                }
            },
            || log::info!("pacote conferido, abrindo o instalador"),
        )
        .await;
    if let Err(e) = r {
        log::error!("atualização: {e}");
        return Err(e.to_string());
    }
    // No Windows o instalador já encerrou este processo; nos demais sistemas é preciso reabrir.
    app.restart()
}

pub fn check_now(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = check(&app).await {
            log::warn!("procura de atualização: {e}");
            let _ = app.emit("error", json!({"message": e}));
        }
    });
}

/// Procura logo depois de abrir e a cada seis horas, se o usuário não desligou.
pub fn watch(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(8));
        let mut told = String::new();
        loop {
            let eng = app.state::<Arc<Engine>>().inner().clone();
            if eng.settings().check_updates {
                match tauri::async_runtime::block_on(check(&app)) {
                    Ok(v) => {
                        let version = v["version"].as_str().unwrap_or_default().to_string();
                        // Com a janela aberta o aviso já aparece nela.
                        if !version.is_empty() && version != told && app.get_webview_window("main").is_none() {
                            use tauri_plugin_notification::NotificationExt;
                            let n = app.notification().builder().title(format!("CHICO HUB {version}"));
                            let _ = n.body("Nova versão disponível. Abra o CHICO HUB para atualizar.").show();
                        }
                        told = version;
                    }
                    Err(e) => log::info!("procura de atualização: {e}"),
                }
            }
            std::thread::sleep(Duration::from_secs(6 * 3600));
        }
    });
}

/// `--atualizar`: o mesmo caminho, sem janela. Código 0 = nada a fazer, 1 = falha.
pub fn unattended(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let r = install(&app).await;
        if let Err(e) = &r {
            log::error!("{e}");
        }
        app.exit(r.is_err() as i32);
    });
}
