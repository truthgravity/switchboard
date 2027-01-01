# Switchboard 配置说明（简体中文）

Switchboard 只使用**一个 JSON 文件**，不使用数据库。

## 配置文件在哪里

1. **便携模式**：在可执行文件旁边创建空的 `data/` 目录（或直接在旁边放 `config.json`），数据就跟着程序走。
2. 否则使用系统配置目录，路径可在「设置 → 高级设置 → 配置文件」查看。

## 模型：一个状态 = 一张小卡片

`items` 数组里的**每一项就是一张独立小卡片**，有自己的状态、开关按钮：

- 想展示一个程序的多个状态（比如 veee 的「运行」和「连接」），就创建**多张卡片**
- 相同 `group` 的卡片会**分到一组并排显示**
- 相同 `statusGroup` 的卡片属于同一个程序，会**收进一张程序卡片里嵌套显示**，卡片标题自动去掉程序名前缀
- 每张卡片的 `start` / `stop` 只控制自己那一张

```json
{
  "settings": { "language": "auto", "theme": "light", "pollIntervalMs": 5000, "closeToTray": true, "launchAtLogin": true, "hotkey": "" },
  "items": [
    {
      "id": "veee-running", "name": "veee · 运行", "icon": "Shield", "group": "network", "statusGroup": "veee",
      "how": "process", "process": "veee",
      "start": "veee", "stop": "pkill -f veee"
    },
    {
      "id": "veee-connection", "name": "veee · 连接", "icon": "Shield", "group": "network", "statusGroup": "veee",
      "how": "proxy", "port": 7890, "url": "https://www.google.com/generate_204",
      "start": "veee", "stop": "pkill -f veee"
    }
  ]
}
```

`docs/config.schema.json` 是权威 Schema。旧格式（`services` + 单 `how`、或 `checks[]` 多状态）会在启动/导入时自动迁移成这种扁平卡片模型。

### 设置

| 字段 | 取值 | 默认值 |
| --- | --- | --- |
| `language` | `en`、`zh-CN`、`es`、`auto`（跟随系统） | `en` |
| `theme` | `light`、`dark` | `light` |
| `pollIntervalMs` | 整数 ≥ 500 | `5000` |
| `closeToTray` | 布尔 | `true` |
| `launchAtLogin` | 布尔 | `true`，登录系统时自动在托盘静默启动；关闭后删除自启动项 |
| `hotkey` | 全局快捷键字符串，如 `Control+Shift+Space` | `""`（关闭），按下后唤出主窗口 |

### 卡片字段

只有 `id` 和 `name` 必填。

| 字段 | 含义 |
| --- | --- |
| `id` | 稳定唯一 ID。 |
| `name` | 卡片标题，如「veee · 运行」。 |
| `icon` | [lucide-react](https://lucide.dev/icons/) 图标组件名，如 `Shield`、`Server`、`Code2`、`Container`。 |
| `group` | 分组名，相同分组并排显示，如 `network`、`development`，也可自定义。 |
| `statusGroup` | 状态组名，如 `veee`。相同状态组的卡片属于同一程序，会收进一张程序卡片里嵌套显示；留空则作为独立卡片。 |
| `projectDir` | 可选。自动配置时使用的项目绝对路径，用于重新识别脚本。 |
| `projectKind` | 可选。识别出的项目类型：`node`、`compose`、`make`、`cargo`、`django`、`script`、`binary`（脚本/可执行文件路径直接作为启动入口）。 |
| `projectScript` | 可选。选中的运行入口，如 package.json 的 script 名或 Makefile 的 target。 |

端口自动检测：卡片启动后，输出会记录到 `<配置目录>/logs/<id>.log`；启动日志里出现 `localhost:5173`、`0.0.0.0:3000`、`port 8080`、`PORT=4000` 之类的端口时，会自动写入卡片 `port`（自动配置的卡片会覆盖此前猜测的端口），卡片上显示「端口 N 监听中/未监听」，并可一键打开 `http://localhost:N`。
| `how` | 判断**这张卡片**状态的依据，见下表。 |
| `process` | `process` / `processPort` 用的进程名（忽略大小写的子串匹配）。 |
| `port` | `port` / `processPort` / `proxy` 用的本地 TCP 端口。 |
| `command` | `command` 用的 shell 命令，退出码 `0` 为运行中；若同时配置了 `port`，端口在监听也算运行中。 |
| `expect` | 可选。配合 `how: "command"`，要求命令输出必须包含这段文字（忽略空白差异）。适合退出码恒为 `0`、但在输出中报告状态的命令行工具。 |
| `url` | `http` 用的网址（2xx 为运行中）或 `proxy` 的测试目标。 |
| `container` | `container` 用的 Docker 容器名或 ID。 |
| `pidFile` | `pidfile` 用的 PID 文件。 |
| `start` / `stop` | 这张卡片自己的启动/停止 shell 命令，可留空（只看状态）。 |
| `stopSignal` | `term` 或 `kill`，仅 `pidfile` 且 `stop` 为空时生效。 |

### `how` —— 判断依据

| `how` | 什么条件下算运行中 | 需要的字段 |
| --- | --- | --- |
| `process` | 存在这个名字的进程 | `process` |
| `port` | `127.0.0.1:<port>` 可以连接 | `port` |
| `processPort` | 上面两条都满足 | `process`、`port` |
| `command` | 命令退出码为 `0`（且输出包含 `expect`，若配置），或配置的端口正在监听 | `command`、`expect`（可选）、`port`（可选） |
| `http` | 网址返回 HTTP 2xx（通过 `curl`） | `url` |
| `proxy` | 本地代理真的能转发 CONNECT/GET 请求 | `port`、`url` |
| `container` | `docker inspect` 返回 `running` | `container` |
| `pidfile` | 文件里的 PID 仍存活 | `pidFile` |

示例：用通用命令判断 Tailscale 状态（无需专门的判断类型）：

```json
{
  "id": "tailscale", "name": "Tailscale", "icon": "Network", "group": "network",
  "how": "command",
  "command": "tailscale status --json",
  "expect": "\"BackendState\": \"Running\"",
  "start": "sudo tailscale up", "stop": "sudo tailscale down"
}
```

旧配置中的 `how: "tailscale"` 会在加载时自动迁移成这种写法。

## 给 AI agent

可以用「设置 → 高级设置 → 复制 AI 提示词」拿到带真实路径的提示词，或者直接发送：

> 请阅读 `docs/config.schema.json` 和 `docs/CONFIG.zh-CN.md`，然后编辑 Switchboard 配置文件 `<路径>`。模型是扁平的：一张卡片 = 一个状态，自带开关命令；相同 `group` 的卡片显示在同一区域，相同 `statusGroup` 的卡片会收进一张程序卡片里嵌套显示。同一程序的多个状态请建多张卡片并填写相同的 `statusGroup`。除非我另有说明，否则保留已有卡片。请按我的系统写命令，编辑后校验 JSON，并用简体中文简要说明改了什么。
