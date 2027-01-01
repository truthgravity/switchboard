mod autostart;
mod commands;
mod config;
mod hotkey;
mod project;
mod single_instance;
mod system;
mod tray;

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager};

/// Foreground polling state shared between the window event handler and the
/// poller thread. `Condvar` wakes the poller for focus changes and manual
/// refresh requests.
#[derive(Default)]
pub struct PollState {
    /// Main window is visible and focused (in the foreground).
    pub foreground: bool,
    /// A polling round is currently running.
    pub polling: bool,
    /// Refresh was requested: run the next round immediately (even if the
    /// window is in the background, e.g. from the tray menu).
    pub force: bool,
}

pub struct AppState {
    pub config: Mutex<config::AppConfig>,
    pub config_path: std::path::PathBuf,
    pub statuses: Mutex<HashMap<String, config::ItemStatus>>,
    pub tray: Mutex<Option<tauri::tray::TrayIcon>>,
    pub tray_signature: Mutex<String>,
    pub app_handle: tauri::AppHandle,
    pub poll_state: Mutex<PollState>,
    pub poll_cv: Condvar,
}

impl AppState {
    pub fn refresh_tray(&self) {
        tray::refresh(self);
    }

    pub fn poll_flags(&self) -> (bool, bool) {
        let p = self.poll_state.lock().unwrap();
        (p.polling, p.foreground)
    }

    pub fn emit_poll_state(&self) {
        let (polling, foreground) = self.poll_flags();
        let _ = self.app_handle.emit(
            "poll-state",
            serde_json::json!({ "polling": polling, "foreground": foreground }),
        );
    }

    /// Called when the main window gains or loses the foreground.
    pub fn set_foreground(&self, foreground: bool) {
        let changed = {
            let mut p = self.poll_state.lock().unwrap();
            let changed = p.foreground != foreground;
            p.foreground = foreground;
            changed
        };
        self.poll_cv.notify_all();
        if changed {
            self.emit_poll_state();
        }
    }

    /// Ask the poller to run a round immediately.
    pub fn trigger_poll(&self) {
        {
            let mut p = self.poll_state.lock().unwrap();
            p.force = true;
        }
        self.poll_cv.notify_all();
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
                poll_state: Mutex::new(PollState::default()),
                poll_cv: Condvar::new(),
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

            let window_events = state.clone();
            if let Some(win) = app.get_webview_window("main") {
                let win_ref = win.clone();
                win.on_window_event(move |event| match event {
                    tauri::WindowEvent::CloseRequested { api, .. } => {
                        let hide = window_events
                            .config
                            .lock()
                            .map(|c| c.settings.close_to_tray)
                            .unwrap_or(true);
                        if hide {
                            api.prevent_close();
                            if let Some(w) = window_events.app_handle.get_webview_window("main") {
                                let _ = w.hide();
                            }
                            window_events.set_foreground(false);
                        }
                    }
                    tauri::WindowEvent::Focused(focused) => {
                        let visible = win_ref.is_visible().unwrap_or(false);
                        let minimized = win_ref.is_minimized().unwrap_or(false);
                        window_events.set_foreground(*focused && visible && !minimized);
                    }
                    _ => {}
                });
            }

            // Poll only while the window is in the foreground. The configured
            // interval is measured from the END of one round to the START of
            // the next; a refresh request wakes the thread immediately.
            let poller = state.clone();
            std::thread::Builder::new()
                .name("switchboard-poller".into())
                .spawn(move || loop {
                    {
                        let mut p = poller.poll_state.lock().unwrap();
                        while !p.foreground && !p.force {
                            p = poller.poll_cv.wait(p).unwrap();
                        }
                        p.force = false;
                        p.polling = true;
                    }
                    poller.emit_poll_state();

                    let snapshot = poller.config.lock().unwrap().clone();
                    let mut statuses = HashMap::new();
                    // Build the sysinfo snapshot once per round instead of
                    // once per card.
                    let sys = sysinfo::System::new_all();
                    for item in &snapshot.items {
                        statuses.insert(item.id.clone(), system::check_item_with(&sys, item));
                    }
                    *poller.statuses.lock().unwrap() = statuses.clone();
                    let _ = poller.app_handle.emit("item-statuses", &statuses);
                    poller.refresh_tray();

                    {
                        let mut p = poller.poll_state.lock().unwrap();
                        p.polling = false;
                    }
                    poller.emit_poll_state();

                    let wait = Duration::from_millis(snapshot.settings.poll_interval_ms.max(500));
                    let deadline = Instant::now() + wait;
                    let mut p = poller.poll_state.lock().unwrap();
                    loop {
                        if p.force {
                            p.force = false;
                            break;
                        }
                        if !p.foreground {
                            // Paused: wait until the window is foreground again
                            // or a refresh is explicitly requested.
                            while !p.foreground && !p.force {
                                p = poller.poll_cv.wait(p).unwrap();
                            }
                            continue;
                        }
                        let now = Instant::now();
                        if now >= deadline {
                            break;
                        }
                        let (guard, _) = poller.poll_cv.wait_timeout(p, deadline - now).unwrap();
                        p = guard;
                    }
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
            commands::refresh_now,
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
                        let fg = window.is_visible().unwrap_or(false)
                            && window.is_focused().unwrap_or(false)
                            && !window.is_minimized().unwrap_or(false);
                        if let Some(state) = app_handle.try_state::<Arc<AppState>>() {
                            state.set_foreground(fg);
                        }
                    }
                }
            }
        });
}
