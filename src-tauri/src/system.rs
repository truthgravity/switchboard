use crate::config::{Item, ItemStatus};
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;
use sysinfo::{Pid, System};

pub fn now_millis() -> u64 {
    chrono::Utc::now().timestamp_millis().max(0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_expect_check_matches_output_and_ignores_warnings() {
        assert!(command_expect_ok_with_output(
            Some("\"BackendState\": \"Running\""),
            true,
            br#"{"BackendState":"Running","Health":["Tailscale can't reach DNS servers."]}"#
        )
        .is_ok());
        assert!(command_expect_ok_with_output(
            Some("\"BackendState\": \"Running\""),
            true,
            br#"{"BackendState":"Stopped","Health":[]}"#
        )
        .is_err());
        assert!(command_expect_ok_with_output(None, true, b"").is_ok());
        assert!(command_expect_ok_with_output(None, false, b"").is_err());
        assert!(command_expect_ok_with_output(
            Some("\"BackendState\": \"Running\""),
            false,
            br#"{"BackendState":"Running"}"#
        )
        .is_err());
    }

    #[test]
    fn extracts_port_from_common_dev_server_logs() {
        assert_eq!(extract_port("➜  Local:   http://localhost:5173/"), Some(5173));
        assert_eq!(extract_port("ready - started server on 0.0.0.0:3000"), Some(3000));
        assert_eq!(extract_port("Uvicorn running on http://127.0.0.1:8000"), Some(8000));
        assert_eq!(extract_port("listening on port 8080"), Some(8080));
        assert_eq!(extract_port("PORT=4000 something"), Some(4000));
        assert_eq!(extract_port("no mention of anything here"), None);
        assert_eq!(extract_port("report supports 2020 items"), None);
    }

    #[test]
    fn ignores_proxy_env_and_reads_the_real_listen_port() {
        // The npm script echoes the proxy setting; the service itself listens on :30001.
        let log = "> HTTP_PROXY=http://127.0.0.1:15236 HTTPS_PROXY=http://127.0.0.1:15236 \
NODE_OPTIONS='--use-env-proxy' tsx watch src/backend/index.ts\n\
[ket-pro-admin] server listening on :30001 (dev, with Vite HMR)\n";
        assert_eq!(extract_port(log), Some(30001));
        assert_eq!(
            extract_port("HTTP_PROXY=http://127.0.0.1:15236 other output only"),
            None
        );
        assert_eq!(
            extract_port("[app] listening on 30001"),
            Some(30001),
            "bare 'on <port>' should be recognized"
        );
    }

    #[cfg(unix)]
    #[test]
    fn finds_the_process_listening_on_a_port() {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let pids = listener_pids(port);
        assert!(pids.contains(&std::process::id()), "pids = {:?}", pids);
        drop(listener);
    }

    #[cfg(unix)]
    #[test]
    fn command_check_falls_back_to_a_listening_port() {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();

        let mut item = Item::new("test-port-fallback", "test", "Server", "other", "command");
        // `pgrep`-style checks miss `go run` because the compiled binary lives
        // outside the project dir; the listening port must still report running.
        item.command = Some("false".into());
        item.port = Some(port);
        let status = check_item(&item);
        assert_eq!(status.state, "running");
        assert!(status.detail.contains("listening"), "detail = {}", status.detail);

        drop(listener);
        let status = check_item(&item);
        assert_eq!(status.state, "stopped");
    }

    #[cfg(unix)]
    #[test]
    fn start_item_captures_log_and_port() {
        use std::fs;
        let dir = std::env::temp_dir().join(format!("switchboard-start-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("serve.sh");
        fs::write(
            &script,
            "#!/usr/bin/env bash\necho 'dev server ready on port 4571'\nsleep 60\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let mut item = Item::new("test-log", "test", "Server", "other", "command");
        item.start = Some(script.to_string_lossy().to_string());
        let log = dir.join("test-log.log");

        start_item(&item, &log).unwrap();

        let mut port = None;
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(250));
            port = extract_port(&read_tail(&log, 4096));
            if port.is_some() {
                break;
            }
        }
        assert_eq!(port, Some(4571));

        // Cleanup the spawned sleeper.
        let _ = run_shell(&format!(
            "pkill -f {} || true",
            format!("'{}'", script.to_string_lossy().replace('\'', "'\\''"))
        ));
        let _ = fs::remove_dir_all(&dir);
    }
}

pub fn expand_tilde(path: &str) -> PathBuf {
    if path == "~" || path.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            let rest = path.strip_prefix('~').unwrap_or(path).trim_start_matches('/');
            return home.join(rest);
        }
    }
    PathBuf::from(path)
}

#[cfg(unix)]
fn shell_command(cmd: &str) -> Command {
    let mut c = Command::new("sh");
    c.arg("-c").arg(cmd);
    c
}

#[cfg(windows)]
fn shell_command(cmd: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut c = Command::new("cmd");
    c.creation_flags(0x0800_0000);
    c.arg("/C").arg(cmd);
    c
}

pub fn run_shell(cmd: &str) -> Result<Output, String> {
    shell_command(cmd).output().map_err(|e| format!("command failed to run: {}", e))
}

fn port_open(port: u16) -> bool {
    let addr = format!("127.0.0.1:{}", port);
    let Ok(addrs) = addr.to_socket_addrs() else {
        return false;
    };
    addrs
        .into_iter()
        .any(|s| TcpStream::connect_timeout(&s, Duration::from_millis(300)).is_ok())
}

fn find_process(sys: &System, name: &str) -> Option<u32> {
    let needle = name.to_lowercase();
    sys.processes().iter().find_map(|(pid, proc_)| {
        proc_.name()
            .to_string_lossy()
            .to_lowercase()
            .contains(&needle)
            .then_some(pid.as_u32())
    })
}

fn pid_from_file(sys: &System, path: &str) -> Option<u32> {
    let text = std::fs::read_to_string(expand_tilde(path)).ok()?;
    let pid: u32 = text.trim().split_whitespace().next()?.parse().ok()?;
    sys.process(Pid::from_u32(pid)).is_some().then_some(pid)
}

fn parse_target(url: &str) -> (String, u16, bool) {
    let is_https = url.starts_with("https://");
    let without_scheme = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let authority = without_scheme.split('/').next().unwrap_or(without_scheme);
    let default_port = if is_https { 443 } else { 80 };
    if let Some((host, port)) = authority.rsplit_once(':') {
        (
            host.trim_matches(&['[', ']'][..]).to_string(),
            port.parse::<u16>().unwrap_or(default_port),
            is_https,
        )
    } else {
        (authority.to_string(), default_port, is_https)
    }
}

fn proxy_test(port: u16, target: &str) -> Result<(), String> {
    let (host, remote_port, is_https) = parse_target(target);
    let addr = format!("127.0.0.1:{}", port);
    let socket = addr
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or("invalid proxy address")?;
    let mut stream = TcpStream::connect_timeout(&socket, Duration::from_millis(3000))
        .map_err(|_| format!("port {} unreachable", port))?;
    stream.set_read_timeout(Some(Duration::from_millis(3000))).ok();
    stream.set_write_timeout(Some(Duration::from_millis(3000))).ok();
    let request = if is_https {
        format!(
            "CONNECT {}:{} HTTP/1.1\r\nHost: {}:{}\r\nProxy-Connection: Keep-Alive\r\n\r\n",
            host, remote_port, host, remote_port
        )
    } else {
        format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\nProxy-Connection: Keep-Alive\r\nConnection: close\r\n\r\n",
            target, host
        )
    };
    stream.write_all(request.as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 512];
    let n = stream.read(&mut buf).map_err(|_| "proxy did not answer".to_string())?;
    let line = String::from_utf8_lossy(&buf[..n]);
    let first = line.lines().next().unwrap_or("").trim();
    if first.contains(" 200 ") || first.ends_with(" 200") {
        Ok(())
    } else {
        Err("proxy refused the connection".into())
    }
}

fn http_ok(url: &str) -> Result<(), String> {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let out = Command::new("curl")
        .args(["-fsS", "--max-time", "6", "-o", null, "-w", "%{http_code}", url])
        .output()
        .map_err(|e| format!("curl unavailable: {}", e))?;
    let code = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && code.starts_with('2') {
        Ok(())
    } else {
        Err(format!("HTTP {}", if code.is_empty() { "error" } else { &code }))
    }
}

/// Generic command check: the command must exit successfully and, when
/// `expect` is set, its output must contain that substring. This covers CLI
/// tools whose exit code stays 0 even when reporting a stopped state
/// (e.g. `tailscale status --json` reports `"BackendState": "Running"`).
fn command_expect_ok_with_output(
    expect: Option<&str>,
    success: bool,
    output: &[u8],
) -> Result<(), String> {
    if !success {
        return Err("command failed".into());
    }
    if let Some(needle) = expect.map(str::trim).filter(|s| !s.is_empty()) {
        // Ignore whitespace differences so a pattern like `"BackendState": "Running"`
        // matches both pretty-printed and compact JSON output.
        let compact = |s: &str| s.chars().filter(|c| !c.is_ascii_whitespace()).collect::<String>();
        let haystack = compact(&String::from_utf8_lossy(output));
        if !haystack.contains(&compact(needle)) {
            return Err("expected output not found".into());
        }
    }
    Ok(())
}

fn command_expect_ok(cmd: &str, expect: Option<&str>) -> Result<(), String> {
    let out = run_shell(cmd)?;
    let combined = [out.stdout, out.stderr].concat();
    command_expect_ok_with_output(expect, out.status.success(), &combined)
}

fn container_ok(container: &str) -> Result<(), String> {
    let out = Command::new("docker")
        .args(["inspect", "--format", "{{.State.Status}}", container])
        .output()
        .map_err(|e| format!("docker CLI unavailable: {}", e))?;
    if !out.status.success() {
        return Err(format!("container '{}' not running", container));
    }
    if String::from_utf8_lossy(&out.stdout).trim() == "running" {
        Ok(())
    } else {
        Err("container stopped".into())
    }
}

fn check_one(sys: &System, check: &Item) -> (bool, String, Option<String>) {
    match check.how.as_str() {
        "process" => match check.process.as_deref() {
            Some(name) => {
                let pid = find_process(sys, name);
                (pid.is_some(), if pid.is_some() { "process found".into() } else { "process not found".into() }, None)
            }
            None => (false, "no process name configured".into(), None),
        },
        "port" => match check.port {
            Some(port) => {
                let open = port_open(port);
                (open, if open { format!("port {} listening", port) } else { format!("port {} closed", port) }, None)
            }
            None => (false, "no port configured".into(), None),
        },
        "processPort" => {
            let process = check.process.as_deref().map(|n| find_process(sys, n).is_some()).unwrap_or(false);
            let port = check.port.map(port_open).unwrap_or(false);
            let configured = check.process.is_some() && check.port.is_some();
            (configured && process && port, if process && port { "process and port ready".into() } else { "process or port missing".into() }, None)
        }
        "command" => match check.command.as_deref() {
            Some(cmd) => match command_expect_ok(cmd, check.expect.as_deref()) {
                Ok(()) => (true, "check passed".into(), None),
                Err(_) => {
                    // `go run` / `cargo run` execute a temporary binary whose
                    // command line never contains the project directory, so a
                    // path-based check can miss a live service. A configured
                    // listening port is a reliable fallback.
                    match check.port {
                        Some(port) if port_open(port) => {
                            (true, format!("port {} listening", port), None)
                        }
                        _ => (false, "check failed".into(), None),
                    }
                }
            },
            None => (false, "no command configured".into(), None),
        },
        "http" => match check.url.as_deref() {
            Some(url) => match http_ok(url) {
                Ok(()) => (true, "site reachable".into(), None),
                Err(e) => (false, e.clone(), Some(e)),
            },
            None => (false, "no URL configured".into(), None),
        },
        "proxy" => match check.port {
            Some(port) => {
                let target = check.url.as_deref().unwrap_or("https://www.google.com/generate_204");
                match proxy_test(port, target) {
                    Ok(()) => (true, "proxy working".into(), None),
                    Err(e) => (false, e.clone(), Some(e)),
                }
            }
            None => (false, "no proxy port configured".into(), None),
        },
        "container" => match check.container.as_deref() {
            Some(name) => match container_ok(name) {
                Ok(()) => (true, "container running".into(), None),
                Err(e) => (false, e.clone(), Some(e)),
            },
            None => (false, "no container configured".into(), None),
        },
        "pidfile" => match check.pid_file.as_deref() {
            Some(path) => {
                let pid = pid_from_file(sys, path);
                (pid.is_some(), if pid.is_some() { "PID alive".into() } else { "PID not alive".into() }, None)
            }
            None => (false, "no PID file configured".into(), None),
        },
        // Backward compatibility for un-migrated configs; handled by the
        // generic command + expect check, with no Tailscale-specific logic.
        "tailscale" => {
            match command_expect_ok(
                crate::config::TAILSCALE_CHECK_COMMAND,
                Some(crate::config::TAILSCALE_CHECK_EXPECT),
            ) {
                Ok(()) => (true, "check passed".into(), None),
                Err(_) => (false, "check failed".into(), None),
            }
        }
        _ => (false, "unknown check method".into(), None),
    }
}

pub fn check_item(item: &Item) -> ItemStatus {
    let sys = System::new_all();
    check_item_with(&sys, item)
}

/// Like [`check_item`], but reuses an already-refreshed process snapshot.
/// The poller builds one `System` per round for all cards.
pub fn check_item_with(sys: &System, item: &Item) -> ItemStatus {
    let (ok, detail, error) = check_one(sys, item);
    let listening = item.port.map(port_open);
    ItemStatus {
        id: item.id.clone(),
        state: if ok { "running" } else { "stopped" }.into(),
        detail,
        checked_at: now_millis(),
        error,
        listening,
    }
}

/// Best-effort dev-server port from process output.
///
/// Lines that only echo a proxy setting (`HTTP_PROXY=http://127.0.0.1:15236`)
/// are ignored, and a line that says the server is listening/bound wins over a
/// stray `host:port`. Bare forms such as `listening on :30001` are supported.
pub fn extract_port(text: &str) -> Option<u16> {
    fn digits_at(line: &str) -> Option<u16> {
        let digits: String = line.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.len() < 2 || digits.len() > 5 {
            return None;
        }
        digits.parse::<u16>().ok().filter(|p| *p > 0)
    }

    const HOSTS: &[&str] = &["localhost:", "127.0.0.1:", "0.0.0.0:", "[::1]:", "[::]:"];
    const SIGNALS: &[&str] = &[
        "listening",
        "listen",
        "serving",
        "started server",
        "server started",
        "running on",
        "bound to",
        "available at",
        "local:",
    ];

    /// `:30001` / `on 30001`, only used on signal lines so a clock time like
    /// `12:30` is never mistaken for a port.
    fn bare_port(line: &str) -> Option<u16> {
        let bytes = line.as_bytes();
        for (i, &byte) in bytes.iter().enumerate() {
            if byte != b':' {
                continue;
            }
            let prev_ok = i == 0
                || bytes[i - 1].is_ascii_whitespace()
                || matches!(bytes[i - 1], b'(' | b'=' | b'>' | b']');
            if prev_ok {
                if let Some(port) = digits_at(&line[i + 1..]) {
                    return Some(port);
                }
            }
        }
        if let Some(pos) = line.find(" on ") {
            let rest = &line[pos + 4..];
            if let Some(port) = digits_at(rest) {
                return Some(port);
            }
        }
        None
    }

    /// `port 8080` / `port=8080` / `PORT=4000`.
    fn named_port(line: &str) -> Option<u16> {
        let mut search = 0;
        while let Some(pos) = line[search..].find("port") {
            let abs = search + pos;
            search = abs + 4;
            let before_ok = abs == 0 || !line.as_bytes()[abs - 1].is_ascii_alphanumeric();
            if !before_ok {
                continue;
            }
            let rest = &line[search..];
            let trimmed = rest.trim_start_matches([':', '=', ' ', '\t', '"', '\'']);
            let separated = trimmed.len() != rest.len()
                || rest.chars().next().is_some_and(|c| c.is_ascii_digit());
            if !separated {
                continue;
            }
            if let Some(port) = digits_at(trimmed) {
                return Some(port);
            }
        }
        None
    }

    let mut best: Option<(u8, u16)> = None;
    for line in text.lines() {
        let lower = line.to_lowercase();
        // Proxy settings are connection details, not the port the service serves on.
        if lower.contains("_proxy=") || lower.contains("proxy=") {
            continue;
        }
        let signaled = SIGNALS.iter().any(|keyword| lower.contains(keyword));

        if let Some(port) = HOSTS.iter().find_map(|host| {
            lower
                .find(host)
                .and_then(|i| digits_at(&lower[i + host.len()..]))
        }) {
            let priority = if signaled { 3 } else { 2 };
            if best.is_none_or(|(p, _)| priority > p) {
                best = Some((priority, port));
            }
            continue;
        }
        if signaled {
            if let Some(port) = bare_port(&lower) {
                if best.is_none_or(|(p, _)| 3 > p) {
                    best = Some((3, port));
                }
                continue;
            }
        }
        if let Some(port) = named_port(&lower) {
            let priority = if signaled { 3 } else { 1 };
            if best.is_none_or(|(p, _)| priority > p) {
                best = Some((priority, port));
            }
        }
    }
    best.map(|(_, port)| port)
}

/// Reads at most the last `max_bytes` of a file without loading all of it.
pub fn read_tail(path: &Path, max_bytes: u64) -> String {
    let Ok(mut file) = std::fs::File::open(path) else {
        return String::new();
    };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let start = len.saturating_sub(max_bytes);
    if file.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut text = String::new();
    if file.read_to_string(&mut text).is_err() {
        return String::new();
    }
    if start > 0 {
        if let Some(pos) = text.find('\n') {
            text.drain(..=pos);
        }
    }
    text
}

/// PIDs currently listening on local TCP `port` (via `lsof`, then `ss` on
/// Unix; `netstat` on Windows).
pub fn listener_pids(port: u16) -> Vec<u32> {
    let mut pids: Vec<u32> = Vec::new();
    #[cfg(unix)]
    {
        if let Ok(out) = Command::new("lsof")
            .args(["-nP", &format!("-iTCP:{}", port), "-sTCP:LISTEN", "-t"])
            .output()
        {
            if out.status.success() {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    if let Ok(pid) = line.trim().parse::<u32>() {
                        if !pids.contains(&pid) {
                            pids.push(pid);
                        }
                    }
                }
            }
        }
        if pids.is_empty() {
            if let Ok(out) = Command::new("ss")
                .args(["-ltnpH", &format!("sport = :{}", port)])
                .output()
            {
                if out.status.success() {
                    let text = String::from_utf8_lossy(&out.stdout);
                    for chunk in text.split("pid=").skip(1) {
                        let digits: String = chunk
                            .chars()
                            .take_while(|c| c.is_ascii_digit())
                            .collect();
                        if let Ok(pid) = digits.parse::<u32>() {
                            if !pids.contains(&pid) {
                                pids.push(pid);
                            }
                        }
                    }
                }
            }
        }
    }
    #[cfg(windows)]
    {
        if let Ok(out) = Command::new("netstat").args(["-ano", "-p", "TCP"]).output() {
            let text = String::from_utf8_lossy(&out.stdout);
            let suffix = format!(":{}", port);
            for line in text.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 5
                    && cols[1].ends_with(&suffix)
                    && cols[3].eq_ignore_ascii_case("LISTENING")
                {
                    if let Ok(pid) = cols[4].parse::<u32>() {
                        if pid > 0 && !pids.contains(&pid) {
                            pids.push(pid);
                        }
                    }
                }
            }
        }
    }
    pids
}

/// Signals every process listening on `port`. Used as a fallback when a card's
/// stop command cannot find the real process, e.g. `go run .` starts a temporary
/// binary in the build cache whose command line has no project directory.
pub fn kill_port_listeners(port: u16, force: bool) -> Vec<u32> {
    let pids = listener_pids(port);
    for pid in &pids {
        let _ = kill_process(*pid, force);
    }
    pids
}

fn kill_process(pid: u32, force: bool) -> Result<(), String> {
    #[cfg(unix)]
    {
        let status = Command::new("kill")
            .arg(if force { "-9" } else { "-TERM" })
            .arg(pid.to_string())
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() { Ok(()) } else { Err(format!("cannot signal PID {}", pid)) }
    }
    #[cfg(windows)]
    {
        let mut c = Command::new("taskkill");
        c.arg("/PID").arg(pid.to_string());
        if force { c.arg("/F"); }
        let status = c.status().map_err(|e| e.to_string())?;
        if status.success() { Ok(()) } else { Err(format!("cannot kill PID {}", pid)) }
    }
}

/// Starts the item with stdout/stderr captured into `log`, so the port
/// detector, the log viewer and future log views can read what the process printed.
/// The child is returned so callers can watch it exit while confirming the status.
pub fn start_item(item: &Item, log: &Path) -> Result<std::process::Child, String> {
    let cmd = item.start.as_ref().ok_or("No start command configured")?;
    if let Some(parent) = log.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(log)
        .map_err(|e| format!("cannot open log file: {}", e))?;
    let mut child = shell_command(cmd)
        .stdout(file.try_clone().map_err(|e| e.to_string())?)
        .stderr(file)
        .spawn()
        .map_err(|e| format!("command failed to start: {}", e))?;
    let _ = child.stdin.take();
    Ok(child)
}

pub fn stop_item(item: &Item) -> Result<(), String> {
    if let Some(cmd) = &item.stop {
        let out = run_shell(cmd)?;
        if out.status.success() {
            return Ok(());
        }
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { "Stop command failed".into() } else { err });
    }
    if item.how == "pidfile" {
        if let Some(path) = &item.pid_file {
            let text = std::fs::read_to_string(expand_tilde(path))
                .map_err(|e| format!("Cannot read PID file: {}", e))?;
            let pid: u32 = text.trim().split_whitespace().next()
                .and_then(|s| s.parse().ok())
                .ok_or("Invalid PID file")?;
            return kill_process(pid, item.stop_signal.eq_ignore_ascii_case("kill"));
        }
    }
    Err("No stop command configured".into())
}
