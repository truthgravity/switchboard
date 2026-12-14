#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Tauri's Linux tray uses libayatana-appindicator (X11/XWayland). Forcing the
    // GDK X11 backend avoids a Wayland protocol crash on compositors like Hyprland.
    #[cfg(target_os = "linux")]
    {
        let backend = std::env::var("GDK_BACKEND").unwrap_or_default();
        if backend.is_empty() || backend.contains("wayland") {
            std::env::set_var("GDK_BACKEND", "x11");
        }
        // Some virtual / Wayland-native GPU stacks cannot create WebKit's
        // dmabuf buffers, which leaves the webview blank. Software rendering
        // is safer for a small dashboard like this.
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }
    switchboard_lib::run()
}
