# Switchboard configuration (English)

Switchboard uses **one JSON file** — no database.

## Where the file lives

1. **Portable mode**: create an empty `data/` folder next to the executable (or put a `config.json` there).
2. Otherwise: the OS config directory (shown in **Settings → Advanced → Config file**).

## Model: one status = one small card

Every entry in `items` is an independent small card with its own status and Start/Stop button:

- To show several statuses of one program (e.g. veee "Running" + "Connection"), create **several cards**
- Cards sharing a `group` are **displayed together**
- Cards sharing the same `statusGroup` are treated as statuses of one program and **nested under a single program card**; the program name prefix is dropped from each status title
- Each card's `start`/`stop` controls only that card

```json
{
  "settings": { "language": "auto", "theme": "light", "pollIntervalMs": 5000, "closeToTray": true, "launchAtLogin": true, "hotkey": "" },
  "items": [
    {
      "id": "veee-running", "name": "veee · Running", "icon": "Shield", "group": "network", "statusGroup": "veee",
      "how": "process", "process": "veee",
      "start": "veee", "stop": "pkill -f veee"
    },
    {
      "id": "veee-connection", "name": "veee · Connection", "icon": "Shield", "group": "network", "statusGroup": "veee",
      "how": "proxy", "port": 7890, "url": "https://www.google.com/generate_204",
      "start": "veee", "stop": "pkill -f veee"
    }
  ]
}
```

`docs/config.schema.json` is the authoritative schema. Older formats are migrated automatically on launch/import.

### Settings

| Field | Values | Default |
| --- | --- | --- |
| `language` | `en`, `zh-CN`, `es`, `auto` (follow OS) | `en` |
| `theme` | `light`, `dark` | `light` |
| `pollIntervalMs` | integer ≥ 500 | `5000` |
| `closeToTray` | boolean | `true` |
| `launchAtLogin` | boolean | `true`; starts hidden in the tray at login. Turning it off removes the autostart entry. |
| `hotkey` | global shortcut string, e.g. `Control+Shift+Space` | `""` (off); shows the main window when pressed. |

### Card fields

Only `id` and `name` are required.

| Field | Meaning |
| --- | --- |
| `id` | Stable unique id. |
| `name` | Card title, e.g. "veee · Running". |
| `icon` | A [lucide-react](https://lucide.dev/icons/) icon component name. |
| `group` | Cards with the same group are displayed together. |
| `statusGroup` | Statuses of the same program share a status group and are nested under one program card, e.g. `veee`. Leave empty for a standalone card. |
| `projectDir` | Optional absolute project directory used by the editor to re-detect scripts. |
| `projectKind` | Optional detected kind: `node`, `compose`, `make`, `cargo`, `django`, `script` or `binary` (a script/binary path is used directly as the startup entry). |
| `projectScript` | Optional selected entry inside the project, e.g. a package.json script or a Makefile target. |

Port auto-detection: once a card starts, its output is written to `<config dir>/logs/<id>.log`; when the log mentions a port (`localhost:5173`, `0.0.0.0:3000`, `port 8080`, `PORT=4000`), it is written back into the card's `port` (auto-configured cards may overwrite a previously guessed port). The card shows "Port N listening / not listening" and can open `http://localhost:N` with one click.
| `how` | The basis for deciding **this card's** status. |
| `process` | Process name for `process` / `processPort`. |
| `port` | Local TCP port for `port` / `processPort` / `proxy`. |
| `command` | Shell command for `command`; exit `0` = running. If `port` is set, a listening port also counts. |
| `expect` | Optional substring that `command`'s output must contain, ignoring whitespace (used with `how: "command"`). Lets you check CLIs that exit `0` even when reporting a stopped state. |
| `url` | URL for `http` (2xx = running) or proxy test target. |
| `container` | Docker container name/id for `container`. |
| `pidFile` | PID file for `pidfile`. |
| `start` / `stop` | This card's own start/stop shell commands; may be empty (watch only). |
| `stopSignal` | `term` or `kill`, only for `pidfile` when `stop` is empty. |

### `how` — check basis

| `how` | Running when | Needs |
| --- | --- | --- |
| `process` | a process with that name exists | `process` |
| `port` | `127.0.0.1:<port>` accepts a connection | `port` |
| `processPort` | both of the above | `process`, `port` |
| `command` | a shell command exits `0` (and prints `expect`, if set), or the configured port is listening | `command`, optional `expect`, optional `port` |
| `http` | a URL answers HTTP 2xx (via `curl`) | `url` |
| `proxy` | the local proxy forwards a real CONNECT/GET | `port`, `url` |
| `container` | `docker inspect` reports `running` | `container` |
| `pidfile` | the PID in the file is alive | `pidFile` |

Example — checking Tailscale with the generic command check (no special case needed):

```json
{
  "id": "tailscale", "name": "Tailscale", "icon": "Network", "group": "network",
  "how": "command",
  "command": "tailscale status --json",
  "expect": "\"BackendState\": \"Running\"",
  "start": "sudo tailscale up", "stop": "sudo tailscale down"
}
```

Older `how: "tailscale"` cards are migrated to this form automatically on load.

## For AI agents

Use **Settings → Advanced → Copy AI prompt**, or send:

> Read `docs/config.schema.json` and `docs/CONFIG.en.md`, then edit the Switchboard config at `<path>`. The model is flat: one card = one status with its own control commands; cards sharing a `group` are displayed together, and cards sharing a `statusGroup` are nested under one program card. For multiple statuses of one program, create multiple cards with the same `statusGroup`. Preserve existing cards unless asked otherwise, use shell commands for the current OS, validate the JSON, and summarize your changes.
