use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tauri::Manager;

fn default_language() -> String { "en".into() }
fn default_light() -> String { "light".into() }
fn default_poll() -> u64 { 5000 }
fn default_true() -> bool { true }
fn default_group() -> String { "other".into() }
fn default_how() -> String { "process".into() }
fn default_icon() -> String { "Server".into() }
fn default_signal() -> String { "term".into() }

/// Legacy `how = "tailscale"` cards are migrated to this generic command check.
pub(crate) const TAILSCALE_CHECK_COMMAND: &str = "tailscale status --json";
pub(crate) const TAILSCALE_CHECK_EXPECT: &str = "\"BackendState\": \"Running\"";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    #[serde(default)]
    pub settings: Settings,
    /// One card = one status that can be checked and controlled on its own.
    #[serde(default)]
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_light")]
    pub theme: String,
    #[serde(default = "default_poll")]
    pub poll_interval_ms: u64,
    #[serde(default)]
    pub close_to_tray: bool,
    #[serde(default = "default_true")]
    pub launch_at_login: bool,
    /// Global shortcut that shows the window, e.g. "Control+Shift+Space". Empty = disabled.
    #[serde(default)]
    pub hotkey: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: default_language(),
            theme: default_light(),
            poll_interval_ms: default_poll(),
            close_to_tray: true,
            launch_at_login: true,
            hotkey: String::new(),
        }
    }
}

/// A single dashboard card. Cards with the same `group` are displayed together.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub name: String,
    #[serde(default = "default_icon")]
    pub icon: String,
    #[serde(default = "default_group")]
    pub group: String,
    /// Cards with the same non-empty status group are statuses of one program
    /// and are nested under a single program card.
    #[serde(default)]
    pub status_group: Option<String>,
    /// process | port | processPort | command | http | proxy | container | pidfile
    #[serde(default = "default_how")]
    pub how: String,
    #[serde(default)]
    pub process: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub command: Option<String>,
    /// Optional substring the command output must contain (used with how = "command").
    #[serde(default)]
    pub expect: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub container: Option<String>,
    #[serde(default)]
    pub pid_file: Option<String>,
    #[serde(default)]
    pub start: Option<String>,
    #[serde(default)]
    pub stop: Option<String>,
    #[serde(default = "default_signal")]
    pub stop_signal: String,
    /// Where this card's start/stop/check came from, so it can be re-detected.
    #[serde(default)]
    pub project_dir: Option<String>,
    #[serde(default)]
    pub project_kind: Option<String>,
    #[serde(default)]
    pub project_script: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemStatus {
    pub id: String,
    /// running | stopped
    pub state: String,
    pub detail: String,
    pub checked_at: u64,
    /// Some(true/false) when a port is configured: is it listening right now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listening: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl Item {
    pub(crate) fn new(id: &str, name: &str, icon: &str, group: &str, how: &str) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            icon: icon.into(),
            group: group.into(),
            status_group: None,
            how: how.into(),
            process: None,
            port: None,
            command: None,
            expect: None,
            url: None,
            container: None,
            pid_file: None,
            start: None,
            stop: None,
            stop_signal: default_signal(),
            project_dir: None,
            project_kind: None,
            project_script: None,
        }
    }
}

/// Resolves the configured language code to a supported UI locale.
/// `auto` and unknown values fall back to English (the default language).
pub fn resolve_lang(setting: &str) -> &'static str {
    match setting {
        "zh-CN" => "zh-CN",
        "es" => "es",
        _ => "en",
    }
}

pub fn template_items(language: &str) -> Vec<Item> {
    let (running_label, connection_label, node_label, docker_label) = match resolve_lang(language) {
        "zh-CN" => ("veee · 运行", "veee · 连接", "Node.js 程序", "Docker 容器"),
        "es" => ("veee · En ejecución", "veee · Conexión", "Aplicación Node.js", "Contenedor Docker"),
        _ => ("veee · Running", "veee · Connection", "Node.js app", "Docker container"),
    };

    let mut running = Item::new("veee-running", running_label, "Shield", "network", "process");
    running.status_group = Some("veee".into());
    running.process = Some("veee".into());
    running.start = Some("veee".into());
    running.stop = Some("pkill -f veee".into());

    let mut connection = Item::new("veee-connection", connection_label, "Shield", "network", "proxy");
    connection.status_group = Some("veee".into());
    connection.port = Some(7890);
    connection.url = Some("https://www.google.com/generate_204".into());
    connection.start = Some("veee".into());
    connection.stop = Some("pkill -f veee".into());

    let mut tailscale = Item::new("tailscale", "Tailscale", "Network", "network", "command");
    tailscale.command = Some(TAILSCALE_CHECK_COMMAND.into());
    tailscale.expect = Some(TAILSCALE_CHECK_EXPECT.into());
    tailscale.start = Some("sudo tailscale up".into());
    tailscale.stop = Some("sudo tailscale down".into());

    let mut node = Item::new("node-api", node_label, "Code2", "development", "processPort");
    node.process = Some("node".into());
    node.port = Some(3000);
    node.start = Some("npm start".into());
    node.stop = Some("pkill -f 'node.*server.js'".into());

    let mut docker = Item::new("docker-app", docker_label, "Container", "development", "container");
    docker.container = Some("my-app".into());
    docker.start = Some("docker start my-app".into());
    docker.stop = Some("docker stop my-app".into());

    vec![running, connection, tailscale, node, docker]
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            items: template_items("en"),
        }
    }
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn port_field(v: &Value, key: &str) -> Option<u16> {
    v.get(key)
        .and_then(|x| x.as_u64())
        .and_then(|n| u16::try_from(n).ok())
}

/// Migrates both older formats (single flat `how` and the multi-check
/// `checks[]` format) into the flat, one-card-per-status model.
pub fn migrate(value: &mut Value) -> bool {
    let Some(services) = value.get("services").cloned() else {
        return false;
    };
    let Some(array) = services.as_array() else {
        return false;
    };

    let lang = value
        .get("settings")
        .and_then(|s| s.get("language"))
        .and_then(|v| v.as_str())
        .unwrap_or("en");
    let (service_fallback, running_label, connection_label) = match resolve_lang(lang) {
        "zh-CN" => ("服务", "运行", "连接"),
        "es" => ("Servicio", "En ejecución", "Conexión"),
        _ => ("Service", "Running", "Connection"),
    };

    let mut items: Vec<Value> = Vec::new();
    for svc in array {
        let Some(obj) = svc.as_object() else { continue };
        let name = str_field(svc, "name").unwrap_or_else(|| service_fallback.into());
        let icon_raw = str_field(svc, "icon").unwrap_or_default();
        let icon = if icon_raw.is_empty() {
            "Server".to_string()
        } else if !icon_raw.is_ascii() {
            match icon_raw.as_str() {
                "🛡️" => "Shield".to_string(),
                "🟢" => "Code2".to_string(),
                "🔗" => "Network".to_string(),
                "🐳" => "Container".to_string(),
                _ => "Server".to_string(),
            }
        } else {
            icon_raw
        };
        let group_raw = str_field(svc, "group").unwrap_or_default();
        let group = match group_raw.as_str() {
            "Network" => "network".to_string(),
            "Development" => "development".to_string(),
            "" => "other".to_string(),
            other => other.to_string(),
        };
        let start = str_field(svc, "start");
        let stop = str_field(svc, "stop");
        let stop_signal = str_field(svc, "stopSignal").unwrap_or_else(|| "term".into());

        // Build check objects if this service still uses the old flat fields.
        let mut checks: Vec<Value> = Vec::new();
        if let Some(existing) = svc.get("checks").and_then(|v| v.as_array()) {
            checks = existing.clone();
        } else {
            let mut flat: Value = Value::Object(obj.clone());
            if obj.contains_key("kind") {
                let kind = str_field(svc, "kind").unwrap_or_default();
                let old_check = svc.get("check").cloned().unwrap_or_else(|| json!({}));
                let proxy = svc.get("proxy").cloned().unwrap_or_else(|| json!({}));
                let docker = svc.get("docker").cloned().unwrap_or_else(|| json!({}));
                let process = str_field(&old_check, "process");
                let port = port_field(&old_check, "port");
                let (how, p, port, url) = match kind.as_str() {
                    "proxy" => ("proxy", process, port_field(&proxy, "port").or(port), str_field(&proxy, "testUrl")),
                    "tailscale" => ("command", None, None, None),
                    "docker" => ("container", None, None, None),
                    _ => match (process.is_some(), port.is_some()) {
                        (true, true) => ("processPort", process, port, None),
                        (true, false) => ("process", process, None, None),
                        (false, true) => ("port", None, port, None),
                        _ => ("command", None, None, None),
                    },
                };
                let is_tailscale = kind == "tailscale";
                let old_command = str_field(&old_check, "command");
                flat = json!({
                    "how": how,
                    "process": p,
                    "port": port,
                    "command": if is_tailscale { Some(TAILSCALE_CHECK_COMMAND) } else { old_command.as_deref() },
                    "expect": if is_tailscale { Some(TAILSCALE_CHECK_EXPECT) } else { None },
                    "url": url,
                    "container": str_field(&docker, "container"),
                    "pidFile": str_field(&old_check, "pidFile"),
                });
            }
            let how = str_field(&flat, "how").unwrap_or_else(|| "process".into());
            let process = str_field(&flat, "process");
            let port = port_field(&flat, "port");
            let url = str_field(&flat, "url");
            if how == "proxy" {
                if process.is_some() {
                    checks.push(json!({ "id": "running", "label": running_label, "how": "process", "process": process }));
                }
                checks.push(json!({ "id": "connection", "label": connection_label, "how": "proxy", "port": port, "url": url }));
            } else {
                checks.push(json!({
                    "id": "running", "label": running_label, "how": how,
                    "process": process, "port": port,
                    "command": str_field(&flat, "command"),
                    "url": url,
                    "container": str_field(&flat, "container"),
                    "pidFile": str_field(&flat, "pidFile"),
                }));
            }
        }
        if checks.is_empty() {
            checks.push(json!({ "id": "running", "label": running_label, "how": "process" }));
        }
        let check_count = checks.len();

        for check in checks {
            let check_id = str_field(&check, "id").unwrap_or_else(|| "running".into());
            let label = str_field(&check, "label").unwrap_or_else(|| running_label.into());
            let item_name = if check_count == 1 { name.clone() } else { format!("{} · {}", name, label) };
            let status_group = (check_count > 1).then(|| name.clone());
            let id = if check_count == 1 {
                str_field(svc, "id").unwrap_or_else(|| format!("item-{}", items.len()))
            } else {
                format!("{}-{}", str_field(svc, "id").unwrap_or_else(|| "item".into()), check_id)
            };
            items.push(json!({
                "id": id,
                "name": item_name,
                "icon": icon,
                "group": group,
                "statusGroup": status_group,
                "how": str_field(&check, "how").unwrap_or_else(|| "process".into()),
                "process": str_field(&check, "process"),
                "port": port_field(&check, "port"),
                    "command": str_field(&check, "command"),
                    "expect": str_field(&check, "expect"),
                    "url": str_field(&check, "url"),
                "container": str_field(&check, "container"),
                "pidFile": str_field(&check, "pidFile"),
                "start": start,
                "stop": stop,
                "stopSignal": stop_signal,
            }));
        }
    }

    if let Some(root) = value.as_object_mut() {
        root.remove("services");
        root.insert("items".into(), json!(items));
        if let Some(settings) = root.get_mut("settings").and_then(|v| v.as_object_mut()) {
            settings.remove("showNotifications");
        }
    }
    true
}

pub fn resolve_config_path(app: &tauri::App) -> PathBuf {
    // Portable mode: a `data` directory (or a config.json) next to the executable.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let portable_dir = dir.join("data");
            if portable_dir.is_dir() {
                return portable_dir.join("config.json");
            }
            let direct = dir.join("config.json");
            if direct.is_file() {
                return direct;
            }
        }
    }
    let base = app
        .path()
        .app_config_dir()
        .unwrap_or_else(|_| dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")));
    std::fs::create_dir_all(&base).ok();
    base.join("config.json")
}

/// Converts legacy `how = "tailscale"` cards into generic command checks.
/// Returns true if the config was modified.
fn normalize_items(value: &mut Value) -> bool {
    let Some(items) = value.get_mut("items").and_then(|v| v.as_array_mut()) else {
        return false;
    };
    let mut changed = false;
    for item in items {
        if item.get("how").and_then(|v| v.as_str()) == Some("tailscale") {
            let obj = item.as_object_mut().unwrap();
            obj.insert("how".into(), json!("command"));
            obj.insert("command".into(), json!(TAILSCALE_CHECK_COMMAND));
            obj.insert("expect".into(), json!(TAILSCALE_CHECK_EXPECT));
            changed = true;
        }
    }
    changed
}

pub fn load_or_create(path: &Path) -> AppConfig {
    if let Ok(text) = std::fs::read_to_string(path) {
        if let Ok(mut value) = serde_json::from_str::<Value>(&text) {
            let is_old = value.get("services").is_some();
            if is_old {
                migrate(&mut value);
            }
            let normalized = normalize_items(&mut value);
            if let Ok(cfg) = serde_json::from_value::<AppConfig>(value) {
                if is_old || normalized {
                    let _ = save(path, &cfg);
                }
                return cfg;
            }
        }
        eprintln!("[Switchboard] could not read config at {:?}, using defaults", path);
    }
    let cfg = AppConfig::default();
    let _ = save(path, &cfg);
    cfg
}

pub fn save(path: &Path, cfg: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}
