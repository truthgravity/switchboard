use crate::config::{self, AppConfig, Item, ItemStatus, Settings};
use crate::{system, AppState};
use serde_json::json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{Emitter, State};

fn emit_status(state: &Arc<AppState>, status: ItemStatus) {
    state.statuses.lock().unwrap().insert(status.id.clone(), status);
    let snapshot = state.statuses.lock().unwrap().clone();
    let _ = state.app_handle.emit("item-statuses", &snapshot);
    state.refresh_tray();
}

/// Removes ANSI colour/control sequences so captured CLI output is readable.
fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(&next) = chars.peek() {
                    chars.next();
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
                continue;
            }
        }
        out.push(ch);
    }
    out
}

/// Last `max` lines of `text`, so a huge log does not flood the viewer.
fn tail_lines(text: &str, max: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(max);
    lines[start..].join("\n")
}

/// Best-effort systemd unit from a `systemctl start|restart|stop <unit>` command,
/// so the log viewer can read `journalctl`. The unit is validated to a safe
/// character set before it is ever interpolated into a shell command.
fn systemd_unit(item: &Item) -> Option<(String, bool)> {
    for cmd in [item.start.as_deref(), item.stop.as_deref()].into_iter().flatten() {
        let tokens: Vec<&str> = cmd.split_whitespace().collect();
        let Some(pos) = tokens.iter().position(|t| t.ends_with("systemctl")) else {
            continue;
        };
        let user = tokens.iter().any(|t| *t == "--user");
        for token in &tokens[pos + 1..] {
            let token = token.trim_matches(|c| c == '"' || c == '\'');
            if token.starts_with('-') {
                continue;
            }
            if matches!(
                token,
                "start"
                    | "stop"
                    | "restart"
                    | "reload"
                    | "try-restart"
                    | "force-reload"
                    | "enable"
                    | "disable"
                    | "status"
                    | "is-active"
                    | "is-enabled"
                    | "daemon-reload"
                    | "mask"
                    | "unmask"
            ) {
                continue;
            }
            if token
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | '-' | ':'))
            {
                return Some((token.to_string(), user));
            }
            break;
        }
    }
    None
}

fn find_item(state: &AppState, id: &str) -> Result<Item, String> {
    state
        .config
        .lock()
        .unwrap()
        .items
        .iter()
        .find(|s| s.id == id)
        .cloned()
        .ok_or_else(|| format!("Item '{}' not found", id))
}

fn log_path(state: &AppState, id: &str) -> PathBuf {
    state
        .config_path
        .parent()
        .unwrap_or(&state.config_path)
        .join("logs")
        .join(format!("{}.log", id))
}

/// Watches the freshly truncated start log for a dev-server port and writes
/// it back into the card config once it shows up (auto-configured cards are
/// allowed to overwrite a previously guessed port).
fn schedule_port_scan(state: Arc<AppState>, id: String, log: PathBuf) {
    std::thread::spawn(move || {
        let mut detected = None;
        for _ in 0..24 {
            std::thread::sleep(Duration::from_millis(500));
            let tail = system::read_tail(&log, 256 * 1024);
            if let Some(port) = system::extract_port(&tail) {
                detected = Some(port);
                break;
            }
        }
        let Some(port) = detected else { return };
        let (config, status) = {
            let mut cfg = state.config.lock().unwrap();
            let Some(item) = cfg.items.iter_mut().find(|s| s.id == id) else { return };
            let auto_managed = item.project_dir.as_deref().is_some();
            if item.port.is_some() && !auto_managed {
                return;
            }
            if item.port == Some(port) {
                return;
            }
            item.port = Some(port);
            let item = item.clone();
            let cfg = cfg.clone();
            (cfg, system::check_item(&item))
        };
        if config::save(&state.config_path, &config).is_err() {
            return;
        }
        state.statuses.lock().unwrap().insert(id.clone(), status);
        let _ = state.app_handle.emit("config-changed", &config);
        let snapshot = state.statuses.lock().unwrap().clone();
        let _ = state.app_handle.emit("item-statuses", &snapshot);
        state.refresh_tray();
    });
}

#[tauri::command]
pub fn bootstrap(state: State<'_, Arc<AppState>>) -> serde_json::Value {
    let cfg = state.config.lock().unwrap().clone();
    let statuses = state.statuses.lock().unwrap().clone();
    let (polling, foreground) = state.poll_flags();
    json!({
        "config": cfg,
        "statuses": statuses,
        "configPath": state.config_path.to_string_lossy(),
        "polling": polling,
        "foreground": foreground,
    })
}

/// Wakes the poller so the refresh button triggers an immediate round.
#[tauri::command]
pub fn refresh_now(state: State<'_, Arc<AppState>>) {
    state.trigger_poll();
}

#[tauri::command]
pub fn templates(state: State<'_, Arc<AppState>>) -> Vec<Item> {
    let language = state.config.lock().unwrap().settings.language.clone();
    config::template_items(&language)
}

#[tauri::command]
pub fn check_all(state: State<'_, Arc<AppState>>) -> HashMap<String, ItemStatus> {
    let cfg = state.config.lock().unwrap().clone();
    let mut result = HashMap::new();
    for item in &cfg.items {
        result.insert(item.id.clone(), system::check_item(item));
    }
    *state.statuses.lock().unwrap() = result.clone();
    state.refresh_tray();
    result
}

#[tauri::command]
pub fn check_item(id: String, state: State<'_, Arc<AppState>>) -> Result<ItemStatus, String> {
    let item = find_item(&state, &id)?;
    let status = system::check_item(&item);
    state.statuses.lock().unwrap().insert(id, status.clone());
    state.refresh_tray();
    Ok(status)
}

/// Sends the start command, then waits until the service is confirmed running
/// (or the command exits / times out) before returning, so the UI can show a
/// loading state and update the moment the real result is known.
#[tauri::command]
pub async fn start_item(id: String, state: State<'_, Arc<AppState>>) -> Result<ItemStatus, String> {
    let state = state.inner().clone();
    let item = find_item(&state, &id)?;
    let log = log_path(&state, &id);
    let mut child = system::start_item(&item, &log)?;
    schedule_port_scan(state.clone(), id.clone(), log);

    let result = tauri::async_runtime::spawn_blocking(move || -> Result<ItemStatus, String> {
        let mut deadline = Instant::now() + Duration::from_secs(15);
        let mut launcher_done = false;
        loop {
            let status = system::check_item(&item);
            if status.state == "running" {
                return Ok(status);
            }
            if !launcher_done {
                match child.try_wait() {
                    Ok(Some(exit)) => {
                        if !exit.success() {
                            let code = exit
                                .code()
                                .map(|c| format!("code {}", c))
                                .unwrap_or_else(|| "signal".into());
                            return Err(format!(
                                "Start command exited ({code}) before the service came up. Check the run log."
                            ));
                        }
                        // The launcher exited cleanly (e.g. a daemonizer or
                        // `systemctl start`); give the service a short grace
                        // period to show up in the status check.
                        launcher_done = true;
                        let grace = Instant::now() + Duration::from_secs(4);
                        if grace < deadline {
                            deadline = grace;
                        }
                    }
                    _ => {}
                }
            }
            if Instant::now() >= deadline {
                return Ok(status);
            }
            std::thread::sleep(Duration::from_millis(350));
        }
    })
    .await
    .map_err(|e| e.to_string())??;

    emit_status(&state, result.clone());
    Ok(result)
}

/// Sends the stop command and waits briefly until the service is down.
#[tauri::command]
pub async fn stop_item(id: String, state: State<'_, Arc<AppState>>) -> Result<ItemStatus, String> {
    let state = state.inner().clone();
    let item = find_item(&state, &id)?;
    let stop_error = system::stop_item(&item).err();
    // With no port to fall back on, report a failed/missing stop command right away.
    if let (Some(err), None) = (&stop_error, item.port) {
        return Err(err.clone());
    }

    let result = tauri::async_runtime::spawn_blocking(move || {
        let deadline = Instant::now() + Duration::from_secs(8);
        // Give the configured stop command (or pidfile signal) a moment to work.
        let grace = (Instant::now() + Duration::from_millis(1500)).min(deadline);
        loop {
            let status = system::check_item(&item);
            if status.state != "running" {
                return status;
            }
            if Instant::now() >= grace {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }

        // The stop command could not find the process (common for launchers like
        // `go run .` / `manage.py runserver`, where the cmdline has no project
        // path). If this card declares a port, terminate whoever listens there.
        if let Some(port) = item.port {
            let signalled = system::kill_port_listeners(port, false);
            if !signalled.is_empty() {
                let soft = (Instant::now() + Duration::from_secs(3)).min(deadline);
                loop {
                    let status = system::check_item(&item);
                    if status.state != "running" {
                        return status;
                    }
                    if Instant::now() >= soft {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(200));
                }
                system::kill_port_listeners(port, true);
            }
        }

        loop {
            let status = system::check_item(&item);
            if status.state != "running" || Instant::now() >= deadline {
                return status;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    })
    .await
    .map_err(|e| e.to_string())?;

    if result.state == "running" {
        if let Some(err) = stop_error {
            return Err(err);
        }
    }
    emit_status(&state, result.clone());
    Ok(result)
}

#[tauri::command]
pub fn save_item(item: Item, state: State<'_, Arc<AppState>>) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg = state.config.lock().unwrap();
        if let Some(index) = cfg.items.iter().position(|s| s.id == item.id) {
            cfg.items[index] = item;
        } else {
            cfg.items.push(item);
        }
        cfg.clone()
    };
    config::save(&state.config_path, &cfg)?;
    *state.statuses.lock().unwrap() = HashMap::new();
    let _ = state.app_handle.emit("config-changed", &cfg);
    state.refresh_tray();
    Ok(cfg)
}

#[tauri::command]
pub fn delete_item(id: String, state: State<'_, Arc<AppState>>) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg = state.config.lock().unwrap();
        cfg.items.retain(|s| s.id != id);
        cfg.clone()
    };
    config::save(&state.config_path, &cfg)?;
    state.statuses.lock().unwrap().remove(&id);
    let _ = state.app_handle.emit("config-changed", &cfg);
    state.refresh_tray();
    Ok(cfg)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemLog {
    /// switchboard | systemd | none
    pub source: String,
    pub content: String,
    pub path: Option<String>,
}

/// Returns the most recent run log for a card: the log Switchboard captured
/// when it started the service, or the systemd journal if the start/stop
/// command drives a unit.
#[tauri::command]
pub fn read_item_log(
    id: String,
    lines: Option<usize>,
    state: State<'_, Arc<AppState>>,
) -> Result<ItemLog, String> {
    let item = find_item(&state, &id)?;
    let max = lines.unwrap_or(400).clamp(20, 5000);

    if let Some((unit, user)) = systemd_unit(&item) {
        let user_flag = if user { "--user " } else { "" };
        let out = system::run_shell(&format!(
            "journalctl {}-u {} -n {} --no-pager -o cat 2>/dev/null",
            user_flag, unit, max
        ))?;
        let content = String::from_utf8_lossy(&out.stdout).to_string();
        if !content.trim().is_empty() {
            return Ok(ItemLog {
                source: "systemd".into(),
                content: tail_lines(&strip_ansi(&content), max),
                path: Some(unit),
            });
        }
    }

    let log = log_path(&state, &id);
    if log.is_file() {
        let text = system::read_tail(&log, 1024 * 1024);
        return Ok(ItemLog {
            source: "switchboard".into(),
            content: tail_lines(&strip_ansi(&text), max),
            path: Some(log.to_string_lossy().to_string()),
        });
    }

    Ok(ItemLog {
        source: "none".into(),
        content: String::new(),
        path: None,
    })
}

/// Deletes every card that belongs to a status group.
#[tauri::command]
pub fn delete_status_group(
    group: String,
    state: State<'_, Arc<AppState>>,
) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg = state.config.lock().unwrap();
        cfg.items
            .retain(|s| s.status_group.as_deref() != Some(group.as_str()));
        cfg.clone()
    };
    config::save(&state.config_path, &cfg)?;
    *state.statuses.lock().unwrap() = HashMap::new();
    let _ = state.app_handle.emit("config-changed", &cfg);
    state.refresh_tray();
    Ok(cfg)
}

#[tauri::command]
pub fn reorder_items(ids: Vec<String>, state: State<'_, Arc<AppState>>) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg = state.config.lock().unwrap();
        let mut ordered = Vec::new();
        for id in &ids {
            if let Some(item) = cfg.items.iter().find(|s| &s.id == id).cloned() {
                ordered.push(item);
            }
        }
        for item in &cfg.items {
            if !ids.contains(&item.id) {
                ordered.push(item.clone());
            }
        }
        cfg.items = ordered;
        cfg.clone()
    };
    config::save(&state.config_path, &cfg)?;
    let _ = state.app_handle.emit("config-changed", &cfg);
    state.refresh_tray();
    Ok(cfg)
}

#[tauri::command]
pub fn update_settings(settings: Settings, state: State<'_, Arc<AppState>>) -> Result<AppConfig, String> {
    crate::autostart::apply(settings.launch_at_login)?;
    let previous_hotkey = state.config.lock().unwrap().settings.hotkey.clone();
    crate::hotkey::apply(&state.app_handle, &previous_hotkey, &settings.hotkey)?;
    let cfg = {
        let mut cfg = state.config.lock().unwrap();
        cfg.settings = settings;
        cfg.clone()
    };
    config::save(&state.config_path, &cfg)?;
    let _ = state.app_handle.emit("config-changed", &cfg);
    state.refresh_tray();
    Ok(cfg)
}

#[tauri::command]
pub fn open_config_dir(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let path = state.config_path.clone();
    let dir = path.parent().unwrap_or(&path);
    open_path(&dir)
}

#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("Only http(s) URLs can be opened".into());
    }
    open_path(&url)
}

fn open_path(target: &impl AsRef<std::ffi::OsStr>) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let result = std::process::Command::new("explorer").arg(target).spawn();
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(target).spawn();
    #[cfg(target_os = "linux")]
    let result = std::process::Command::new("xdg-open").arg(target).spawn();
    result.map(|_| ()).map_err(|e| e.to_string())
}
