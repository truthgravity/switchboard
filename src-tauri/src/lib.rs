mod autostart;
mod commands;
mod config;
mod hotkey;
mod project;
mod single_instance;
mod system;
mod tray;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{Emitter, Manager};

pub struct AppState {
    pub config: Mutex<config::AppConfig>,
    pub config_path: std::path::PathBuf,
    pub statuses: Mutex<HashMap<String, config::ItemStatus>>,
    pub tray: Mutex<Option<tauri::tray::TrayIcon>>,
    pub tray_signature: Mutex<String>,
    pub app_handle: tauri::AppHandle,
}

impl AppState {
    pub fn refresh_tray(&self) {
        tray::refresh(self);
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        hotkey::show_main(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let start_hidden = std::env::args().any(|arg| arg == "--hidden");
            if !single_instance::try_acquire(app.handle(), start_hidden) {
                return Ok(());
            }

            let path = config::resolve_config_path(app);
            let cfg = config::load_or_create(&path);
            let state = Arc::new(AppState {
                config: Mutex::new(cfg),
                config_path: path,
                statuses: Mutex::new(HashMap::new()),
                tray: Mutex::new(None),
                tray_signature: Mutex::new(String::new()),
                app_handle: app.handle().clone(),
            });
            app.manage(state.clone());

            let launch_at_login = state.config.lock().unwrap().settings.launch_at_login;
            if let Err(err) = autostart::apply(launch_at_login) {
                eprintln!("autostart: {}", err);
            }
            if let Err(err) = autostart::ensure_launcher() {
                eprintln!("launcher entry: {}", err);
            }

            let hotkey = state.config.lock().unwrap().settings.hotkey.clone();
            if let Err(err) = hotkey::apply(app.handle(), "", &hotkey) {
                eprintln!("global shortcut: {}", err);
            }

            tray::setup(app, state.clone())?;

            let close_to_tray = state.clone();
            if let Some(win) = app.get_webview_window("main") {
                win.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        let hide = close_to_tray
                            .config
                            .lock()
                            .map(|c| c.settings.close_to_tray)
                            .unwrap_or(true);
                        if hide {
                            api.prevent_close();
                            if let Some(w) = close_to_tray.app_handle.get_webview_window("main") {
                                let _ = w.hide();
                            }
                        }
                    }
                });
            }

            let poller = state.clone();
            std::thread::Builder::new()
                .name("switchboard-poller".into())
                .spawn(move || loop {
                    let snapshot = poller.config.lock().unwrap().clone();
                    let interval = snapshot.settings.poll_interval_ms.max(500);
                    let mut statuses = HashMap::new();
                    for item in &snapshot.items {
                        statuses.insert(item.id.clone(), system::check_item(item));
                    }
                    *poller.statuses.lock().unwrap() = statuses.clone();
                    let _ = poller.app_handle.emit("item-statuses", &statuses);
                    poller.refresh_tray();
                    std::thread::sleep(Duration::from_millis(interval));
                })
                .ok();

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::save_item,
            commands::delete_item,
            commands::delete_status_group,
            commands::read_item_log,
            commands::update_settings,
            commands::reorder_items,
            commands::start_item,
            commands::stop_item,
            commands::check_item,
            commands::check_all,
            commands::open_config_dir,
            commands::templates,
            commands::open_url,
            project::detect_project,
        ])
        .build(tauri::generate_context!())
        .expect("failed to build Switchboard")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Ready = event {
                if !std::env::args().any(|arg| arg == "--hidden") {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            }
        });
}
