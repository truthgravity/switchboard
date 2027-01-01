use std::process::Command;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

/// Replaces the registered global shortcut with `hotkey`
/// (e.g. `"Control+Shift+Space"`). An empty value disables it.
///
/// On Hyprland the X11 grab used by the global-shortcut plugin never fires
/// while a native Wayland window has focus, so the shortcut is registered with
/// the compositor's own Lua binding API instead.
pub fn apply(app: &AppHandle, previous: &str, hotkey: &str) -> Result<(), String> {
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        return apply_hyprland(previous, hotkey);
    }
    apply_plugin(app, previous, hotkey)
}

fn apply_plugin(app: &AppHandle, previous: &str, hotkey: &str) -> Result<(), String> {
    let manager = app.global_shortcut();
    let next = hotkey.trim();
    if next == previous.trim() {
        return Ok(());
    }

    manager
        .unregister_all()
        .map_err(|err| format!("cannot reset global shortcut: {err}"))?;
    if next.is_empty() {
        return Ok(());
    }

    if let Err(err) = manager.register(next) {
        if !previous.trim().is_empty() {
            let _ = manager.register(previous.trim());
        }
        return Err(format!("cannot register “{next}”: {err}"));
    }
    Ok(())
}

/// Hyprland keeps keybinds in Lua; `hyprctl eval` runs against the live config,
/// so the bind can be added or removed without touching the user's files.
fn apply_hyprland(previous: &str, hotkey: &str) -> Result<(), String> {
    let next = hotkey.trim();
    if next == previous.trim() {
        return Ok(());
    }

    if next.is_empty() {
        if let Some(keys) = hypr_keys(previous.trim()) {
            hypr_eval(&format!("hl.unbind({})", lua_string(&keys)))?;
        }
        return Ok(());
    }

    let keys = hypr_keys(next)
        .ok_or_else(|| format!("this key combination is not supported on Hyprland: {next}"))?;
    let exe = std::env::current_exe()
        .map_err(|err| format!("cannot locate the executable: {err}"))?;
    let command = shell_quote(&exe.to_string_lossy());
    hypr_eval(&format!(
        "hl.bind({}, hl.dsp.exec_cmd({}), {{ description = \"Show Switchboard\" }})",
        lua_string(&keys),
        lua_string(&command)
    ))?;

    // Drop the old binding only after the new one was accepted.
    if let Some(old) = hypr_keys(previous.trim()) {
        let _ = hypr_eval(&format!("hl.unbind({})", lua_string(&old)));
    }
    Ok(())
}

fn hypr_eval(code: &str) -> Result<(), String> {
    let output = Command::new("hyprctl")
        .args(["eval", code])
        .output()
        .map_err(|err| format!("cannot run hyprctl: {err}"))?;
    if output.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
    Err(if err.is_empty() {
        "hyprctl could not apply the shortcut".into()
    } else {
        err
    })
}

/// `Control+Shift+KeyS` (the accelerator written by the settings UI) to
/// Hyprland's `CTRL + SHIFT + S`.
fn hypr_keys(accelerator: &str) -> Option<String> {
    if accelerator.is_empty() {
        return None;
    }
    let mut mods: Vec<&str> = Vec::new();
    let mut key: Option<String> = None;
    for part in accelerator.split('+') {
        match part {
            "Control" => mods.push("CTRL"),
            "Alt" => mods.push("ALT"),
            "Shift" => mods.push("SHIFT"),
            "Super" | "Meta" => mods.push("SUPER"),
            other => key = Some(hypr_key_name(other)?),
        }
    }
    let mut parts: Vec<String> = mods.iter().map(|m| (*m).to_string()).collect();
    parts.push(key?);
    Some(parts.join(" + "))
}

fn hypr_key_name(code: &str) -> Option<String> {
    if let Some(rest) = code.strip_prefix("Key") {
        if rest.len() == 1 && rest.chars().all(|c| c.is_ascii_uppercase()) {
            return Some(rest.to_string());
        }
    }
    if let Some(rest) = code.strip_prefix("Digit") {
        if rest.len() == 1 {
            return Some(rest.to_string());
        }
    }
    if code.starts_with('F') && code.len() > 1 && code[1..].chars().all(|c| c.is_ascii_digit()) {
        return Some(code.to_string());
    }
    let name = match code {
        "Space" => "SPACE",
        "Enter" => "RETURN",
        "Tab" => "TAB",
        "Escape" => "ESCAPE",
        "Backspace" => "BACKSPACE",
        "Delete" => "DELETE",
        "Insert" => "INSERT",
        "Home" => "HOME",
        "End" => "END",
        "PageUp" => "PRIOR",
        "PageDown" => "NEXT",
        "ArrowUp" => "UP",
        "ArrowDown" => "DOWN",
        "ArrowLeft" => "LEFT",
        "ArrowRight" => "RIGHT",
        "Backquote" => "GRAVE",
        "Minus" => "MINUS",
        "Equal" => "EQUAL",
        "BracketLeft" => "BRACKETLEFT",
        "BracketRight" => "BRACKETRIGHT",
        "Semicolon" => "SEMICOLON",
        "Quote" => "APOSTROPHE",
        "Comma" => "COMMA",
        "Period" => "PERIOD",
        "Slash" => "SLASH",
        "Backslash" => "BACKSLASH",
        _ => return None,
    };
    Some(name.to_string())
}

fn lua_string(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Brings the main window back to the foreground, from any workspace.
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_accelerators_to_hyprland_keys() {
        assert_eq!(hypr_keys("Control+Shift+KeyS").as_deref(), Some("CTRL + SHIFT + S"));
        assert_eq!(hypr_keys("Control+Shift+F12").as_deref(), Some("CTRL + SHIFT + F12"));
        assert_eq!(hypr_keys("Super+Space").as_deref(), Some("SUPER + SPACE"));
        assert_eq!(hypr_keys("Alt+Digit1").as_deref(), Some("ALT + 1"));
        assert_eq!(hypr_keys("Control+Shift+UnknownKey"), None);
        assert_eq!(hypr_keys(""), None);
    }

    #[test]
    fn quotes_lua_and_shell_strings() {
        assert_eq!(lua_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(shell_quote("/tmp/a b"), "'/tmp/a b'");
    }
}
