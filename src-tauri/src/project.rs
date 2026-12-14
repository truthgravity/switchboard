use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;

use crate::system::expand_tilde;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInfo {
    pub dir: String,
    /// Primary detected kind: node | compose | make | cargo | django | unknown
    pub kind: String,
    pub name: Option<String>,
    pub manager: Option<String>,
    pub commands: Vec<ProjectCommand>,
    pub warnings: Vec<String>,
}

/// One runnable entry of a project, with everything needed to fill a card.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectCommand {
    pub kind: String,
    pub label: String,
    pub script: Option<String>,
    pub name: Option<String>,
    pub icon: String,
    pub group: String,
    pub how: String,
    pub process: Option<String>,
    pub port: Option<u16>,
    pub command: Option<String>,
    pub start: String,
    pub stop: String,
    pub warning: Option<String>,
}

#[tauri::command]
pub fn detect_project(dir: String) -> Result<ProjectInfo, String> {
    let raw = dir.trim();
    if raw.is_empty() {
        return Err("Please enter a project directory".into());
    }
    let path = expand_tilde(raw);
    if path.is_file() {
        return detect_file(&path);
    }
    if !path.is_dir() {
        return Err(format!("Directory not found: {}", path.display()));
    }
    let path = path
        .canonicalize()
        .map_err(|e| format!("Cannot read directory: {}", e))?;

    let mut info = ProjectInfo {
        dir: path.to_string_lossy().to_string(),
        kind: "unknown".into(),
        name: None,
        manager: None,
        commands: Vec::new(),
        warnings: Vec::new(),
    };

    detect_node(&path, &mut info);
    detect_compose(&path, &mut info);
    detect_make(&path, &mut info);
    detect_cargo(&path, &mut info);
    detect_django(&path, &mut info);

    if info.commands.is_empty() {
        info.warnings.push(
            "No runnable entry found. Supported markers: package.json, Docker Compose, Makefile, Cargo.toml, manage.py."
                .into(),
        );
    }
    Ok(info)
}

/// A plain file path (script or binary) is treated as the startup entry itself.
fn detect_file(path: &Path) -> Result<ProjectInfo, String> {
    let path = path
        .canonicalize()
        .map_err(|e| format!("Cannot read file: {}", e))?;
    let name = path
        .file_stem()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or("Invalid file path")?;
    let label = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| name.clone());
    let dir = path.parent().unwrap_or(path.as_path());

    let executable = {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(&path)
                .map(|m| m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
        }
        #[cfg(windows)]
        {
            matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("exe") | Some("bat") | Some("cmd")
            )
        }
    };
    let shebang = std::fs::read(&path)
        .ok()
        .and_then(|bytes| {
            let head = &bytes[..bytes.len().min(200)];
            String::from_utf8_lossy(head).lines().next().map(str::trim_end).map(str::to_string)
        })
        .filter(|line| line.starts_with("#!"))
        .map(|line| line[2..].trim().to_string());
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let is_script = shebang.is_some()
        || matches!(extension.as_str(), "sh" | "bash" | "py" | "js" | "mjs" | "cjs" | "rb" | "pl");

    let quoted_file = sh_quote(&path.to_string_lossy());
    let start = if cfg!(windows) {
        if !executable {
            return Err(
                "Cannot determine how to run this script on Windows; fill the start command manually."
                    .into(),
            );
        }
        format!("cd /d \"{}\" && \"{}\"", dir.display(), path.display())
    } else if executable {
        cd_and(dir, &quoted_file)
    } else if let Some(shebang) = &shebang {
        let interp = shebang
            .strip_prefix("/usr/bin/env ")
            .and_then(|rest| rest.split_whitespace().next().map(str::to_string))
            .unwrap_or_else(|| shebang.clone());
        cd_and(dir, &format!("{} {}", sh_quote(&interp), quoted_file))
    } else {
        match extension.as_str() {
            "sh" | "bash" => cd_and(dir, &format!("bash {}", quoted_file)),
            "py" => cd_and(dir, &format!("python3 {}", quoted_file)),
            "js" | "mjs" | "cjs" => cd_and(dir, &format!("node {}", quoted_file)),
            _ => {
                return Err(
                    "Cannot determine how to run this file; fill the start command manually.".into(),
                )
            }
        }
    };

    let mut command = ProjectCommand {
        kind: if is_script { "script" } else { "binary" }.into(),
        label,
        script: None,
        name: Some(name.clone()),
        icon: if is_script { "Terminal" } else { "Boxes" }.into(),
        group: "development".into(),
        how: "command".into(),
        process: None,
        port: None,
        command: dir_check(path.as_path()),
        start,
        stop: stop_by_dir(path.as_path()),
        warning: None,
    };
    if command.command.is_none() {
        command.how = "process".into();
        command.process = Some(name.clone());
        command.warning = Some("On Windows the status is matched by the process name".into());
    }

    Ok(ProjectInfo {
        dir: path.to_string_lossy().to_string(),
        kind: command.kind.clone(),
        name: Some(name),
        manager: None,
        commands: vec![command],
        warnings: vec![
            "The listening port is detected automatically from the start log once running."
                .into(),
        ],
    })
}

fn sh_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn regex_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if matches!(
            ch,
            '\\' | '.' | '^' | '$' | '|' | '?' | '*' | '+' | '(' | ')' | '[' | ']' | '{' | '}'
        ) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// `[/]home/user/proj` matches `/home/user/proj` but not the literal pattern
/// itself, so `pgrep`/`pkill` running via `sh -c` never match their own shell.
fn path_pattern(dir: &Path) -> String {
    let text = dir.to_string_lossy();
    format!("[/]{}", regex_escape(text.trim_start_matches('/')))
}

fn cd_and(dir: &Path, cmd: &str) -> String {
    if cfg!(windows) {
        format!("cd /d \"{}\" && {}", dir.display(), cmd)
    } else {
        format!("cd {} && {}", sh_quote(&dir.to_string_lossy()), cmd)
    }
}

fn stop_by_dir(dir: &Path) -> String {
    #[cfg(unix)]
    let stop = format!("pkill -f {} || true", sh_quote(&path_pattern(dir)));
    #[cfg(windows)]
    let stop = {
        let _ = dir;
        String::new()
    };
    stop
}

fn dir_check(dir: &Path) -> Option<String> {
    #[cfg(unix)]
    let check = Some(format!("pgrep -f {}", sh_quote(&path_pattern(dir))));
    #[cfg(windows)]
    let check = {
        let _ = dir;
        None
    };
    check
}

fn dir_name(dir: &Path) -> Option<String> {
    dir.file_name().map(|name| name.to_string_lossy().to_string())
}

fn parse_port(value: &str) -> Option<u16> {
    let digits: String = value.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

fn explicit_port(script: &str) -> Option<u16> {
    let tokens: Vec<&str> = script.split_whitespace().collect();
    for (index, token) in tokens.iter().enumerate() {
        for prefix in ["--port=", "PORT="] {
            if let Some(rest) = token.strip_prefix(prefix) {
                if let Some(port) = parse_port(rest) {
                    return Some(port);
                }
            }
        }
        if *token == "--port" || *token == "-p" {
            if let Some(port) = tokens.get(index + 1).and_then(|next| parse_port(next)) {
                return Some(port);
            }
        }
    }
    None
}

fn framework_port(script: &str, deps: &HashSet<String>) -> Option<u16> {
    // Builds and tests do not listen on a dev port even if the framework is installed.
    if script.contains("build") || script.contains("test") {
        return None;
    }
    const KNOWN: &[(&str, &str, u16)] = &[
        ("next", "next", 3000),
        ("nuxt", "nuxt", 3000),
        ("@remix-run/dev", "remix", 3000),
        ("react-scripts", "react-scripts", 3000),
        ("@angular/cli", "ng serve", 4200),
        ("astro", "astro", 4321),
        ("gatsby", "gatsby", 8000),
        ("parcel", "parcel", 1234),
        ("webpack-dev-server", "webpack", 8080),
        ("vite", "vite", 5173),
        ("svelte", "svelte", 5173),
    ];
    KNOWN
        .iter()
        .find(|(dependency, needle, _)| deps.contains(*dependency) && script.contains(needle))
        .map(|(_, _, port)| *port)
}

fn node_deps(pkg: &Value) -> HashSet<String> {
    let mut deps = HashSet::new();
    for section in ["dependencies", "devDependencies"] {
        if let Some(map) = pkg.get(section).and_then(|v| v.as_object()) {
            for name in map.keys() {
                deps.insert(name.clone());
            }
        }
    }
    deps
}

fn node_manager(dir: &Path, pkg: &Value) -> String {
    if let Some(package_manager) = pkg.get("packageManager").and_then(|v| v.as_str()) {
        let name = package_manager.split('@').next().unwrap_or("");
        if matches!(name, "npm" | "pnpm" | "yarn" | "bun") {
            return name.to_string();
        }
    }
    if dir.join("pnpm-lock.yaml").is_file() {
        "pnpm".into()
    } else if dir.join("yarn.lock").is_file() {
        "yarn".into()
    } else if dir.join("bun.lockb").is_file() || dir.join("bun.lock").is_file() {
        "bun".into()
    } else {
        "npm".into()
    }
}

fn detect_node(dir: &Path, info: &mut ProjectInfo) {
    let Ok(text) = std::fs::read_to_string(dir.join("package.json")) else {
        return;
    };
    let Ok(pkg) = serde_json::from_str::<Value>(&text) else {
        return;
    };
    if info.kind == "unknown" {
        info.kind = "node".into();
    }

    let package_name = pkg
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| name.to_string());
    if info.name.is_none() {
        info.name = package_name.clone().or_else(|| dir_name(dir));
    }
    let manager = node_manager(dir, &pkg);
    info.manager = Some(manager.clone());

    let deps = node_deps(&pkg);
    let mut scripts: Vec<(String, String)> = pkg
        .get("scripts")
        .and_then(|v| v.as_object())
        .map(|map| {
            map.iter()
                .filter_map(|(name, value)| {
                    value.as_str().map(|body| (name.clone(), body.to_string()))
                })
                .collect()
        })
        .unwrap_or_default();
    // `dev` and `start` are the usual entry points; the rest stay alphabetical.
    scripts.sort_by_key(|(name, _)| match name.as_str() {
        "dev" => (0, name.clone()),
        "start" => (1, name.clone()),
        _ => (2, name.clone()),
    });

    let card_name = package_name.or_else(|| dir_name(dir));
    let stop = stop_by_dir(dir);
    let fallback_check = dir_check(dir);

    for (script, body) in scripts {
        let start = cd_and(dir, &format!("{} run {}", manager, script));
        let port = explicit_port(&body).or_else(|| framework_port(&body, &deps));
        let mut command = ProjectCommand {
            kind: "node".into(),
            label: script.clone(),
            script: Some(script),
            name: card_name.clone(),
            icon: "Code2".into(),
            group: "development".into(),
            how: "processPort".into(),
            process: Some("node".into()),
            port,
            command: None,
            start,
            stop: stop.clone(),
            warning: None,
        };
        if port.is_none() {
            command.how = "command".into();
            command.process = None;
            match fallback_check.clone() {
                Some(check) => command.command = Some(check),
                None => {
                    command.how = "process".into();
                    command.process = Some("node".into());
                    command.warning =
                        Some("On Windows the status is matched by the node process".into());
                }
            }
        }
        info.commands.push(command);
    }
}

fn detect_compose(dir: &Path, info: &mut ProjectInfo) {
    const FILES: &[&str] = &[
        "compose.yml",
        "compose.yaml",
        "docker-compose.yml",
        "docker-compose.yaml",
    ];
    if !FILES.iter().any(|file| dir.join(file).is_file()) {
        return;
    }
    if info.kind == "unknown" {
        info.kind = "compose".into();
    }
    if info.name.is_none() {
        info.name = dir_name(dir);
    }

    let check = if cfg!(windows) {
        format!(
            "cd /d \"{}\" && docker compose ps -q | findstr .",
            dir.display()
        )
    } else {
        format!(
            "cd {} && [ -n \"$(docker compose ps -q)\" ]",
            sh_quote(&dir.to_string_lossy())
        )
    };
    info.commands.push(ProjectCommand {
        kind: "compose".into(),
        label: "docker compose up".into(),
        script: None,
        name: dir_name(dir),
        icon: "Container".into(),
        group: "development".into(),
        how: "command".into(),
        process: None,
        port: None,
        command: Some(check),
        start: cd_and(dir, "docker compose up -d"),
        stop: cd_and(dir, "docker compose down"),
        warning: None,
    });
}

fn make_targets(text: &str) -> Vec<String> {
    let mut targets: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }
        let Some((head, _)) = line.split_once(':') else {
            continue;
        };
        let target = head.trim();
        if target.is_empty()
            || target.starts_with('.')
            || target.contains('=')
            || target.contains('%')
            || !target
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            continue;
        }
        if !targets.iter().any(|existing| existing == target) {
            targets.push(target.to_string());
        }
    }
    targets
}

fn detect_make(dir: &Path, info: &mut ProjectInfo) {
    let Ok(text) = std::fs::read_to_string(dir.join("Makefile")) else {
        return;
    };
    let targets = make_targets(&text);
    if targets.is_empty() {
        return;
    }
    if info.kind == "unknown" {
        info.kind = "make".into();
    }
    if info.name.is_none() {
        info.name = dir_name(dir);
    }

    let check = dir_check(dir);
    let stop = stop_by_dir(dir);
    info.warnings.push(
        "Make targets can start anything; the status matches processes containing the project directory."
            .into(),
    );

    for target in targets {
        let mut command = ProjectCommand {
            kind: "make".into(),
            label: format!("make {}", target),
            script: Some(target.clone()),
            name: dir_name(dir),
            icon: "Terminal".into(),
            group: "development".into(),
            how: "command".into(),
            process: None,
            port: None,
            command: check.clone(),
            start: cd_and(dir, &format!("make {}", target)),
            stop: stop.clone(),
            warning: None,
        };
        if command.command.is_none() {
            command.how = "process".into();
            command.process = Some("make".into());
            command.warning =
                Some("On Windows the status is matched by the make process".into());
        }
        info.commands.push(command);
    }
}

fn cargo_names(text: &str) -> (Option<String>, Option<String>) {
    let mut section = "";
    let mut package = None;
    let mut binary = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            section = trimmed;
            continue;
        }
        let Some(rest) = trimmed.strip_prefix("name") else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix('=') else {
            continue;
        };
        let value = rest.trim().trim_matches('"').trim_matches('\'').to_string();
        if value.is_empty() {
            continue;
        }
        if section == "[package]" && package.is_none() {
            package = Some(value);
        } else if section == "[[bin]]" && binary.is_none() {
            binary = Some(value);
        }
    }
    (package, binary)
}

fn detect_cargo(dir: &Path, info: &mut ProjectInfo) {
    let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
        return;
    };
    let (package, binary) = cargo_names(&text);
    if package.is_none() && binary.is_none() {
        return;
    }
    if info.kind == "unknown" {
        info.kind = "cargo".into();
    }
    if info.name.is_none() {
        info.name = package.clone().or_else(|| dir_name(dir));
    }

    let default_binary = binary
        .clone()
        .or_else(|| package.clone())
        .or_else(|| dir_name(dir))
        .unwrap_or_else(|| "app".into());
    #[cfg(unix)]
    let stop = format!("pkill -x {} || true", sh_quote(&default_binary));
    #[cfg(windows)]
    let stop = format!("taskkill /F /IM {}.exe", default_binary);

    info.commands.push(ProjectCommand {
        kind: "cargo".into(),
        label: "cargo run".into(),
        script: None,
        name: package.clone(),
        icon: "Boxes".into(),
        group: "development".into(),
        how: "process".into(),
        process: Some(default_binary),
        port: None,
        command: None,
        start: cd_and(dir, "cargo run"),
        stop,
        warning: None,
    });
}

fn detect_django(dir: &Path, info: &mut ProjectInfo) {
    if !dir.join("manage.py").is_file() {
        return;
    }
    if info.kind == "unknown" {
        info.kind = "django".into();
    }
    if info.name.is_none() {
        info.name = dir_name(dir);
    }

    info.commands.push(ProjectCommand {
        kind: "django".into(),
        label: "python manage.py runserver".into(),
        script: None,
        name: dir_name(dir),
        icon: "Server".into(),
        group: "development".into(),
        how: "processPort".into(),
        process: Some("python".into()),
        port: Some(8000),
        command: None,
        start: cd_and(dir, "python3 manage.py runserver"),
        stop: stop_by_dir(dir),
        warning: Some("Runs on the default port 8000; change it if your project differs.".into()),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn project(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "switchboard-detect-{}-{}",
            name,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn detects_node_scripts_and_ports() {
        let dir = project("node");
        fs::write(
            dir.join("package.json"),
            r#"{
                "name": "demo-app",
                "packageManager": "pnpm@9.0.0",
                "scripts": {
                    "build": "vite build",
                    "start": "node server.js",
                    "dev": "vite"
                },
                "devDependencies": { "vite": "^7.0.0" }
            }"#,
        )
        .unwrap();
        fs::write(dir.join("pnpm-lock.yaml"), "").unwrap();

        let info = detect_project(dir.to_string_lossy().into_owned()).unwrap();
        assert_eq!(info.kind, "node");
        assert_eq!(info.manager.as_deref(), Some("pnpm"));
        assert_eq!(info.name.as_deref(), Some("demo-app"));

        let dev = info.commands.iter().find(|c| c.label == "dev").expect("dev");
        assert_eq!(dev.how, "processPort");
        assert_eq!(dev.port, Some(5173));
        assert!(dev.start.contains("pnpm run dev"));
        assert!(dev.stop.contains("pkill -f"));
        assert!(dev.stop.contains("[/]"));

        let start = info.commands.iter().find(|c| c.label == "start").expect("start");
        assert_eq!(start.how, "command");
        assert_eq!(start.port, None);
        assert!(start.command.as_deref().unwrap_or("").contains("pgrep -f"));

        let build = info.commands.iter().find(|c| c.label == "build").expect("build");
        assert_eq!(build.port, None);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_compose() {
        let dir = project("compose");
        fs::write(dir.join("docker-compose.yml"), "services:\n  web:\n    image: nginx\n").unwrap();

        let info = detect_project(dir.to_string_lossy().into_owned()).unwrap();
        assert_eq!(info.kind, "compose");
        let command = &info.commands[0];
        assert!(command.start.contains("docker compose up -d"));
        assert!(command.start.starts_with("cd "));
        assert!(command.warning.is_none());
        assert!(command.stop.contains("docker compose down"));
        assert!(command.command.as_deref().unwrap_or("").contains("docker compose ps -q"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_make_targets() {
        let dir = project("make");
        fs::write(
            dir.join("Makefile"),
            ".PHONY: dev build\n\ndev:\n\techo dev\n\nbuild: dev\n\techo build\n",
        )
        .unwrap();

        let info = detect_project(dir.to_string_lossy().into_owned()).unwrap();
        assert_eq!(info.kind, "make");
        let labels: Vec<&str> = info.commands.iter().map(|c| c.label.as_str()).collect();
        assert!(labels.contains(&"make dev"));
        assert!(labels.contains(&"make build"));
        assert!(info.commands.iter().any(|c| c.start.contains("make dev")));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_cargo_binary() {
        let dir = project("cargo");
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"demo-package\"\n\n[[bin]]\nname = \"demo\"\n",
        )
        .unwrap();

        let info = detect_project(dir.to_string_lossy().into_owned()).unwrap();
        assert_eq!(info.kind, "cargo");
        let command = &info.commands[0];
        assert_eq!(command.how, "process");
        assert_eq!(command.process.as_deref(), Some("demo"));
        assert!(command.start.contains("cargo run"));
        assert!(command.stop.contains("pkill -x"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_django() {
        let dir = project("django");
        fs::write(dir.join("manage.py"), "print('ok')\n").unwrap();

        let info = detect_project(dir.to_string_lossy().into_owned()).unwrap();
        assert_eq!(info.kind, "django");
        assert_eq!(info.commands[0].port, Some(8000));
        assert!(info.commands[0].start.contains("manage.py runserver"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_project_has_no_commands() {
        let dir = project("unknown");
        let info = detect_project(dir.to_string_lossy().into_owned()).unwrap();
        assert_eq!(info.kind, "unknown");
        assert!(info.commands.is_empty());
        assert!(!info.warnings.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_executable_script_file() {
        let dir = project("script-file");
        let file = dir.join("serve.sh");
        fs::write(&file, "#!/usr/bin/env bash\nwhile true; do sleep 1; done\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let info = detect_project(file.to_string_lossy().into_owned()).unwrap();
        assert_eq!(info.kind, "script");
        let command = &info.commands[0];
        assert!(command.start.contains(&file.to_string_lossy().to_string()));
        assert!(command.start.starts_with("cd "));
        assert_eq!(command.how, "command");
        assert!(command.command.as_deref().unwrap_or("").contains("pgrep -f"));
        assert!(command.stop.contains("pkill -f"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_non_executable_script_via_shebang() {
        let dir = project("script-file2");
        let file = dir.join("run.py");
        fs::write(&file, "#!/usr/bin/env python3\nprint('hi')\n").unwrap();

        let info = detect_project(file.to_string_lossy().into_owned()).unwrap();
        assert_eq!(info.kind, "script");
        assert!(
            info.commands[0].start.contains("python3"),
            "start = {}",
            info.commands[0].start
        );
        assert!(info.commands[0].stop.contains("pkill -f"));
        let _ = fs::remove_dir_all(&dir);
    }
}
