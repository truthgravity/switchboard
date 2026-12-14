#[cfg(unix)]
use std::path::PathBuf;

#[cfg(unix)]
fn socket_path() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(std::env::temp_dir)
        .join("switchboard.sock")
}

/// Keeps a single running instance. A second launch asks the first one to show
/// its window (unless it was started hidden) and then exits.
#[cfg(unix)]
pub fn try_acquire(app: &tauri::AppHandle, start_hidden: bool) -> bool {
    use std::io::{Read, Write};
    use std::os::unix::net::{UnixListener, UnixStream};

    let path = socket_path();
    if let Ok(mut stream) = UnixStream::connect(&path) {
        let _ = stream.write_all(if start_hidden { b"ping" } else { b"show" });
        std::process::exit(0);
    }
    // A stale socket from a crashed instance would block bind.
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else {
        return true;
    };

    let handle = app.clone();
    std::thread::Builder::new()
        .name("switchboard-single-instance".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let mut buf = [0u8; 8];
                let read = stream.read(&mut buf).unwrap_or(0);
                if &buf[..read] == b"show" {
                    focus_main(&handle);
                }
            }
        })
        .ok();
    true
}

#[cfg(unix)]
fn focus_main(app: &tauri::AppHandle) {
    use tauri::Manager;
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[cfg(not(unix))]
pub fn try_acquire(_app: &tauri::AppHandle, _start_hidden: bool) -> bool {
    true
}
