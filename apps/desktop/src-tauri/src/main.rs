#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod logger;
mod selftest;
mod update;

use chico_core::store::Store;
use chico_engine::Engine;
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_notification::NotificationExt;

/// Iniciado junto com o Windows: fica só na bandeja.
const HIDDEN: &str = "--bandeja";

#[cfg(windows)]
fn system() -> chico_core::Result<Arc<dyn chico_platform::System>> {
    Ok(Arc::new(chico_platform::win::Windows::new()?))
}
/// Fora do Windows o aplicativo só compila, para verificação; não há detecção.
#[cfg(not(windows))]
fn system() -> chico_core::Result<Arc<dyn chico_platform::System>> {
    Err(chico_core::Error::unsupported("O CHICO HUB funciona no Windows 10 e 11."))
}

fn engine(dir: &Path, version: &str, emit: chico_engine::Emit) -> chico_core::Result<Arc<Engine>> {
    let store = Store::open(&dir.join("chico-hub.db"))?;
    Ok(Engine::new(system()?, store, dir.into(), version, emit))
}

#[tauri::command]
async fn call(engine: tauri::State<'_, Arc<Engine>>, cmd: String, args: Value) -> Result<Value, String> {
    let e = engine.inner().clone();
    // Falar com um aparelho pode levar centenas de milissegundos; a interface não espera por isso.
    tauri::async_runtime::spawn_blocking(move || e.call(&cmd, &args).map_err(|x| x.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

/// A janela é destruída ao ir para a bandeja, o que libera a memória do WebView, e recriada ao abrir.
pub fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = (w.unminimize(), w.show(), w.set_focus());
        return;
    }
    let cfg = app.config().app.windows[0].clone();
    let r = WebviewWindowBuilder::from_config(app, &cfg).and_then(|b| b.build());
    if let Err(e) = r {
        log::error!("janela: {e}");
    }
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Abrir CHICO HUB", true, None::<&str>)?;
    let update = MenuItem::with_id(app, "update", "Procurar atualização", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().cloned().expect("ícone embutido"))
        .tooltip("CHICO HUB")
        .menu(&Menu::with_items(app, &[&open, &update, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "open" => show(app),
            "update" => {
                show(app);
                update::check_now(app);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|t, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                show(t.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--autoteste") {
        std::process::exit(selftest::run(args.get(i + 1).map(String::as_str)));
    }
    let hidden = args.iter().any(|a| a == HIDDEN);
    let unattended = args.iter().any(|a| a == "--atualizar");

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(update::Pending::default())
        .invoke_handler(tauri::generate_handler![call, update::update_check, update::update_install])
        .on_window_event(|w, e| {
            // O WebView2 continua desenhando com a janela minimizada; a interface precisa saber para parar.
            if let WindowEvent::Resized(_) = e {
                let _ = w.emit("minimized", w.is_minimized().unwrap_or(false));
            }
            // Fechar encerra o aplicativo quando o usuário desligou a bandeja.
            if let WindowEvent::Destroyed = e {
                let app = w.app_handle();
                let eng = app.state::<Arc<Engine>>().inner().clone();
                let _ = eng.call("audio.levels", &serde_json::json!({"on": false}));
                let _ = eng.call("diag.input", &serde_json::json!({"on": false}));
                if !eng.settings().close_to_tray {
                    app.exit(0);
                }
            }
        })
        .setup(move |app| {
            let h = app.handle().clone();
            let dir = app.path().app_local_data_dir()?;
            logger::init(&dir);
            let version = app.package_info().version.to_string();
            log::info!("CHICO HUB {version}");
            let ev = h.clone();
            let eng = engine(
                &dir,
                &version,
                Box::new(move |name, v| {
                    if name == "notify" {
                        let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
                        let _ = ev.notification().builder().title(s("title")).body(s("body")).show();
                    } else {
                        let _ = ev.emit(name, v);
                    }
                }),
            )?;
            let set = eng.settings();
            app.manage(eng.clone());
            if unattended {
                update::unattended(&h);
                return Ok(());
            }
            tray(&h)?;
            eng.start();
            if !(hidden && set.start_minimized) {
                show(&h);
            }
            update::watch(&h);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("falha ao iniciar o CHICO HUB");
    app.run(|_, e| {
        // Sem janelas o aplicativo continua na bandeja; `exit` explícito traz um código.
        if let RunEvent::ExitRequested { code: None, api, .. } = e {
            api.prevent_exit();
        }
    });
}
