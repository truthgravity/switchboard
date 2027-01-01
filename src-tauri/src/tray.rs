use crate::{config, AppState};
use std::sync::Arc;
use tauri::menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, Emitter, Manager, Runtime};

fn tr<'a>(lang: &str, en: &'a str, zh: &'a str, es: &'a str) -> &'a str {
    match lang {
        "zh-CN" => zh,
        "es" => es,
        _ => en,
    }
}

fn build_menu<R: Runtime>(
    manager: &impl Manager<R>,
    state: &AppState,
) -> Result<Menu<R>, tauri::Error> {
    let lang = {
        let cfg = state.config.lock().unwrap();
        config::resolve_lang(&cfg.settings.language)
    };
    let show = MenuItem::with_id(
        manager,
        "show",
        tr(lang, "Open dashboard", "打开面板", "Abrir panel"),
        true,
        None::<&str>,
    )?;
    let refresh = MenuItem::with_id(
        manager,
        "refresh",
        tr(lang, "Refresh now", "立即刷新", "Actualizar ahora"),
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(manager)?;

    // Snapshot first: building menu items dispatches to the main thread, so we
    // must not hold the config/status locks while doing it.
    let (items, statuses) = {
        let cfg = state.config.lock().unwrap();
        let statuses = state.statuses.lock().unwrap();
        (cfg.items.clone(), statuses.clone())
    };
    let mut service_items: Vec<MenuItem<R>> = Vec::new();

    // Group cards so each group heading appears exactly once, in config order.
    let mut group_order: Vec<String> = Vec::new();
    let mut buckets: std::collections::HashMap<String, Vec<&crate::config::Item>> =
        std::collections::HashMap::new();
    for item in &items {
        if !buckets.contains_key(&item.group) {
            group_order.push(item.group.clone());
        }
        buckets.entry(item.group.clone()).or_default().push(item);
    }

    for group in &group_order {
        let label = match group.as_str() {
            "network" => tr(lang, "Network", "网络", "Red"),
            "development" => tr(lang, "Development", "开发", "Desarrollo"),
            "other" => tr(lang, "Other", "其他", "Otros"),
            other => other,
        };
        service_items.push(MenuItem::with_id(
            manager,
            format!("group:{}", group),
            label.to_string(),
            false,
            None::<&str>,
        )?);
        for item in &buckets[group] {
            let running = statuses.get(&item.id).map(|s| s.state == "running").unwrap_or(false);
            let mark = if running { "●" } else { "○" };
            let action = if running {
                tr(lang, "Stop", "结束", "Detener")
            } else {
                tr(lang, "Start", "开启", "Iniciar")
            };
            service_items.push(MenuItem::with_id(
                manager,
                format!("item:{}", item.id),
                format!("{} {}  ·  {}", mark, item.name, action),
                true,
                None::<&str>,
            )?);
        }
    }

    let separator2 = PredefinedMenuItem::separator(manager)?;
    let quit = MenuItem::with_id(
        manager,
        "quit",
        tr(lang, "Quit Switchboard", "退出 Switchboard", "Salir de Switchboard"),
        true,
        None::<&str>,
    )?;

    let mut refs: Vec<&dyn IsMenuItem<R>> = vec![&show, &refresh, &separator];
    for item in &service_items {
        refs.push(item);
    }
    refs.push(&separator2);
    refs.push(&quit);
    Menu::with_items(manager, &refs)
}

fn signature(state: &AppState) -> String {
    let cfg = state.config.lock().unwrap();
    let statuses = state.statuses.lock().unwrap();
    let lang = config::resolve_lang(&cfg.settings.language);
    format!(
        "{}|{}",
        lang,
        cfg.items
            .iter()
            .map(|s| {
                let st = statuses.get(&s.id).map(|x| x.state.as_str()).unwrap_or("");
                format!("{}:{}:{}", s.group, s.id, st)
            })
            .collect::<Vec<_>>()
            .join("|")
    )
}

fn toggle(id: &str, state: &AppState) {
    let item = state
        .config
        .lock()
        .unwrap()
        .items
        .iter()
        .find(|s| s.id == id)
        .cloned();
    let Some(item) = item else { return };

    let running = state
        .statuses
        .lock()
        .unwrap()
        .get(id)
        .map(|s| s.state == "running")
        .unwrap_or(false);

    let result = if running {
        crate::system::stop_item(&item)
    } else {
        let log = state
            .config_path
            .parent()
            .unwrap_or(&state.config_path)
            .join("logs")
            .join(format!("{}.log", id));
        crate::system::start_item(&item, &log).map(|_| ())
    };
    if let Err(e) = result {
        eprintln!("[Switchboard] tray action failed for {}: {}", id, e);
    }

    let status = crate::system::check_item(&item);
    state.statuses.lock().unwrap().insert(id.to_string(), status);
    let snapshot = state.statuses.lock().unwrap().clone();
    let _ = state.app_handle.emit("item-statuses", &snapshot);
    refresh(state);
}

pub fn setup(app: &mut App, state: Arc<AppState>) -> Result<(), Box<dyn std::error::Error>> {
    let menu = build_menu(app, &state)?;
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png"))?;
    let tray = TrayIconBuilder::new()
        .icon(icon)
        .tooltip("Switchboard")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let handle = tray.app_handle();
                if let Some(w) = handle.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.set_focus();
                }
            }
        })
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            match id {
                "show" => {
                    if let Some(w) = app.get_webview_window("main") {
                        let _ = w.show();
                        let _ = w.set_focus();
                    }
                }
                "refresh" => {
                    if let Some(state) = app.try_state::<Arc<AppState>>() {
                        state.trigger_poll();
                    }
                }
                "quit" => app.exit(0),
                _ => {
                    if let Some(sid) = id.strip_prefix("item:") {
                        if let Some(s) = app.try_state::<Arc<AppState>>() {
                            toggle(sid, s.inner());
                        }
                    }
                }
            }
        })
        .build(app)?;

    *state.tray.lock().unwrap() = Some(tray);
    refresh(&state);
    Ok(())
}

pub fn refresh(state: &AppState) {
    let Ok(menu) = build_menu(&state.app_handle, state) else {
        return;
    };
    let sig = signature(state);
    {
        let mut prev = state.tray_signature.lock().unwrap();
        if *prev == sig {
            return;
        }
        *prev = sig;
    }
    if let Some(tray) = state.tray.lock().unwrap().as_ref() {
        let _ = tray.set_menu(Some(menu));
    }
}
