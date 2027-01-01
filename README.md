<div align="center">

<img src="src-tauri/icons/128x128.png" alt="Switchboard" width="84" height="84" />

# Switchboard

**A tiny desktop dashboard for every local service you run — see its state, start it, stop it.**

Lives in your system tray. One JSON file. No database, no daemon, no cloud.

[![platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-blue)](https://v2.tauri.app/)
[![stack](https://img.shields.io/badge/stack-Tauri%202%20%2B%20Rust%20%2B%20React-orange)](https://v2.tauri.app/)
![license](https://img.shields.io/badge/license-MIT-green)

</div>

![Switchboard overview — light theme](docs/screenshots/overview-light.png)

---

## Why Switchboard?

Most dashboards ask you to think in *apps*. Switchboard lets you think in **statuses**.

- **One status = one small card.** Each card has its own check basis (process, port, command, HTTP, proxy, Docker, PID file) and its own Start / Stop buttons.
- **Group by meaning, not by program.** Cards with the same `group` show up together; cards with the same `statusGroup` nest under a single program card — so `veee · Running` and `veee · Connection` become one tidy `veee` card with two status rows.
- **Rows that fit.** Cards of similar height are automatically packed into the same row, so tall status groups never stretch short standalone cards.
- **Zero ceremony.** Click a card to edit, `Esc` or click the backdrop to close. Everything is in a single human-readable `config.json`.

### At a glance

| | |
| --- | --- |
| **Instant status** | Checks only while the window is in the foreground (5s interval by default), and on demand with the refresh button. |
| **System tray** | Live status in the tray menu — start/stop services without even opening the window. |
| **Auto setup** | Paste a project path, startup script, or binary; Switchboard detects `package.json`, Docker Compose, Makefile, Cargo.toml, `manage.py`, and captures the listening port from the start log. |
| **8 check bases** | Process · Port · Process + Port · Command (with optional output match) · HTTP · Proxy · Docker container · PID file. |
| **English / 中文 / Español** | Default English, switchable to Simplified Chinese, Spanish, or follow OS; light & dark themes. |
| **Portable** | Put a `data/` folder next to the executable to carry your config with you. |
| **AI-friendly** | JSON Schema + bilingual config docs + one-click "Copy AI prompt" + JSON editor / import / export. |

## Screenshots

<table>
  <tr>
    <td width="50%" align="center"><b>Light overview</b><br/><img src="docs/screenshots/overview-light.png" alt="Light theme overview" /></td>
    <td width="50%" align="center"><b>Dark overview</b><br/><img src="docs/screenshots/overview-dark.png" alt="Dark theme overview" /></td>
  </tr>
  <tr>
    <td width="50%" align="center"><b>Card editor — pick a check basis</b><br/><img src="docs/screenshots/editor.png" alt="Add service editor" /></td>
    <td width="50%" align="center"><b>Settings — language, theme, hotkey</b><br/><img src="docs/screenshots/settings.png" alt="Settings panel" /></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><b>中文界面</b><br/><img src="docs/screenshots/overview-zh.png" alt="Chinese UI" width="65%" /></td>
  </tr>
</table>

## Quick start

Prerequisites: Node.js 18+, [pnpm](https://pnpm.io/), Rust stable, and [Tauri v2 system dependencies](https://v2.tauri.app/start/prerequisites/).

```bash
pnpm install
pnpm tauri dev      # development
pnpm tauri build    # production binary in src-tauri/target/release/
```

The first launch ships with example cards and auto-migrates older config formats. Press the tray icon (or your configured global hotkey, e.g. `F8`) to bring the window back — closing the window only hides it to the tray.

## Configuration

Switchboard stores everything in **one JSON file**:

- **Portable mode** — create an empty `data/` folder next to the executable (or place `config.json` there).
- **Normal mode** — OS config directory; the exact path is shown in *Settings → Advanced → Config file*.

```json
{
  "settings": {
    "language": "en",
    "theme": "light",
    "pollIntervalMs": 5000,
    "closeToTray": true,
    "launchAtLogin": true,
    "hotkey": "F8"
  },
  "items": [
    {
      "id": "veee-running",
      "name": "veee · Running",
      "icon": "Shield",
      "group": "network",
      "statusGroup": "veee",
      "how": "process",
      "process": "veee",
      "start": "veee",
      "stop": "pkill -f veee"
    },
    {
      "id": "veee-connection",
      "name": "veee · Connection",
      "icon": "Shield",
      "group": "network",
      "statusGroup": "veee",
      "how": "proxy",
      "port": 7890,
      "url": "https://www.google.com/generate_204",
      "start": "veee",
      "stop": "pkill -f veee"
    }
  ]
}
```

Full reference: [English](docs/CONFIG.en.md) · [简体中文](docs/CONFIG.zh-CN.md) · [JSON Schema](docs/config.schema.json).

> **Tip for AI agents:** click the ✨ button in the header to copy a ready-to-use prompt, or point your agent at `docs/config.schema.json` and `docs/CONFIG.en.md`.

## Project layout

```text
src/
  App.tsx                    Dashboard overview
  components/
    HeightGroupedGrid.tsx    Height-aware shelf packing layout
    QuickAdd.tsx             One-click project setup
    ItemTile.tsx             Standalone & nested status cards
    ItemEditor.tsx           Card editor (Basic / JSON)
    SettingsPanel.tsx        Language, theme, hotkey, advanced
    IconPicker.tsx           Searchable lucide icon picker
  icons.ts                   Localized icon label registry
  i18n.ts                    en / zh-CN / es dictionaries + AI prompt
src-tauri/src/
  config.rs                  Data model, defaults, config migration
  system.rs                  Status checks & start/stop commands
  hotkey.rs                  Global shortcut registration
  tray.rs                    Localized tray menu
  commands.rs                Tauri IPC commands
  lib.rs                     App state & foreground polling loop
docs/                        Config schema, guides & screenshots
```

## Notes

- Commands run via `sh -c` on Unix and `cmd /C` on Windows — only configure commands you trust.
- Closing the window hides it to the tray; use **Quit Switchboard** in the tray menu to exit.

## License

MIT
