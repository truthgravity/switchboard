use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
const APP_ID: &str = "com.truthgravity.switchboard";

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn current_exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("cannot locate executable: {}", e))
}

fn write_if_changed(path: &Path, content: &str) -> Result<(), String> {
    if let Ok(existing) = std::fs::read_to_string(path) {
        if existing == content {
            return Ok(());
        }
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {}", parent.display(), e))?;
    }
    std::fs::write(path, content).map_err(|e| format!("cannot write {}: {}", path.display(), e))
}

#[cfg(target_os = "linux")]
fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home_dir().join(".config"))
}

/// Quotes a path for the `Exec=` line of a desktop entry.
fn exec_quote(path: &Path) -> String {
    let text = path.to_string_lossy();
    format!(
        "\"{}\"",
        text.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('$', "\\$")
            .replace('`', "\\`")
    )
}

#[cfg(target_os = "linux")]
fn autostart_path() -> PathBuf {
    config_dir().join("autostart/switchboard.desktop")
}

#[cfg(target_os = "linux")]
fn launcher_path() -> PathBuf {
    home_dir().join(".local/share/applications/switchboard.desktop")
}

#[cfg(target_os = "linux")]
fn icon_path() -> PathBuf {
    home_dir().join(".local/share/icons/hicolor/256x256/apps/switchboard.png")
}

/// Creates or removes the "launch at login" entry for the current platform.
pub fn apply(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let path = autostart_path();
        if enabled {
            let exe = current_exe()?;
            let content = format!(
                "[Desktop Entry]\n\
                 Type=Application\n\
                 Name=Switchboard\n\
                 Comment=Local service dashboard\n\
                 Exec={} --hidden\n\
                 Icon=switchboard\n\
                 Terminal=false\n\
                 StartupNotify=false\n\
                 X-GNOME-Autostart-enabled=true\n",
                exec_quote(&exe)
            );
            write_if_changed(&path, &content)
        } else if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|e| format!("cannot remove {}: {}", path.display(), e))
        } else {
            Ok(())
        }
    }
    #[cfg(target_os = "macos")]
    {
        let path = home_dir()
            .join("Library/LaunchAgents")
            .join(format!("{}.plist", APP_ID));
        if enabled {
            let exe = current_exe()?
                .to_string_lossy()
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            let content = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
                 <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
                 <plist version=\"1.0\"><dict>\n\
                 <key>Label</key><string>{}</string>\n\
                 <key>ProgramArguments</key><array><string>{}</string><string>--hidden</string></array>\n\
                 <key>RunAtLoad</key><true/>\n\
                 </dict></plist>\n",
                APP_ID, exe
            );
            write_if_changed(&path, &content)
        } else if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|e| format!("cannot remove {}: {}", path.display(), e))
        } else {
            Ok(())
        }
    }
    #[cfg(target_os = "windows")]
    {
        let exe = current_exe()?;
        let value = format!("\"{}\" --hidden", exe.display());
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let output = if enabled {
            std::process::Command::new("reg")
                .args(["add", key, "/v", "Switchboard", "/t", "REG_SZ", "/d", &value, "/f"])
                .output()
        } else {
            std::process::Command::new("reg")
                .args(["delete", key, "/v", "Switchboard", "/f"])
                .output()
        }
        .map_err(|e| format!("cannot run reg.exe: {}", e))?;
        if enabled && !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        Ok(())
    }
}

/// Ensures a desktop entry (Omarchy menu / application launcher) exists.
/// No-op outside Linux.
pub fn ensure_launcher() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let exe = current_exe()?;
        let icon = icon_path();
        if let Some(parent) = icon.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {}", parent.display(), e))?;
        }
        std::fs::write(&icon, include_bytes!("../icons/128x128@2x.png"))
            .map_err(|e| format!("cannot write icon: {}", e))?;
        let content = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name=Switchboard\n\
             Comment=Local service dashboard\n\
             Exec={}\n\
             Icon=switchboard\n\
             Terminal=false\n\
             Categories=Development;\n\
             StartupNotify=true\n\
             StartupWMClass=switchboard\n",
            exec_quote(&exe)
        );
        write_if_changed(&launcher_path(), &content)
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(())
    }
}
