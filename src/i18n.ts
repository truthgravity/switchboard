export type Lang = "en" | "zh-CN";

const en = {
  overview: "Overview",
  summary: "{n} running · {total} in total",
  totalServices: "{n} services in total",
  add: "Add service",
  addFirst: "Add your first service",
  emptyTitle: "Nothing here yet",
  emptyDesc: "Start from an example below, or let an AI agent write your config.",
  refresh: "Refresh",
  settings: "Settings",
  closeWindow: "Close window (Super+W)",
  edit: "Edit service",
  basic: "Basic",
  cancel: "Cancel",
  save: "Save",
  delete: "Delete",
  close: "Close",
  running: "Running",
  stopped: "Stopped",
  start: "Start",
  stop: "Stop",
  editHint: "Click a card to edit",

  starting: "Starting…",
  stopping: "Stopping…",
  logTab: "Logs",
  logRefresh: "Refresh log",
  logUnavailable: "No log yet. Start this service through Switchboard, or point its start command at a systemd unit.",
  logSourceSwitchboard: "Switchboard log",
  logSourceSystemd: "systemd journal",
  deleteGroup: "Delete status group",
  deleteGroupConfirm: "Delete “{name}” and every status under it?",
  groupStatuses: "{n} statuses",
  groupDetailHint: "Click a status to edit it. Deleting removes every status in this group.",

  name: "Name",
  icon: "Icon",
  group: "Group",
  statusGroup: "Status group",
  chooseIcon: "Choose an icon",
  iconSearch: "Search icons",
  groupNetwork: "Network",
  groupDevelopment: "Development",
  groupOther: "Other",

  groupHint: "Cards with the same group share a section. Give the statuses of one program the same status group to nest them under one card, e.g. “veee · Running” and “veee · Connection”.",
  statusGroupHint: "Statuses of the same program share a status group and are shown under one program card. Leave empty to show a standalone card.",
  statusGroupPlaceholder: "e.g. veee",
  groupRunning: "{n}/{total} running",

  projectTitle: "Auto setup",
  projectHint: "Paste a project directory, a startup script or a binary. Switchboard detects package.json, Docker Compose, Makefile, Cargo.toml, manage.py and fills in the card; the listening port is captured from the start log.",
  projectDirPlaceholder: "/home/you/Projects/my-app",
  projectDetect: "Detect",
  projectRedetect: "Detect again",
  projectDetecting: "Detecting…",
  projectNoCommands: "No runnable entries found for this project type.",
  projectManager: "Manager",
  projectRecommended: "Recommended",
  projectTypeNode: "Node.js",
  projectTypeCompose: "Docker Compose",
  projectTypeMake: "Makefile",
  projectTypeCargo: "Cargo",
  projectTypeDjango: "Django",
  projectTypeScript: "Script",
  projectTypeBinary: "Binary",
  projectTypeUnknown: "Unknown",

  quickAddTitle: "Auto setup",
  quickAddHint: "Paste a project directory, a startup script or a binary. Pick an entry to add the card in one click.",
  quickAddAdded: "Added “{name}”",

  portListening: "Port {port} listening",
  portNotListening: "Port {port} not listening",
  openBrowser: "Open http://localhost:{port}",
  cardTitle: "Card",
  presetExistingGroup: "Use an existing group",
  howTitle: "How do we tell if it is running?",
  howProcess: "Process",
  howProcessHint: "A process with this name exists",
  howPort: "Port",
  howPortHint: "This local port is listening",
  howBoth: "Process + port",
  howBothHint: "Both must be ready",
  howCommand: "Command",
  howCommandHint: "A command exits successfully",
  howHttp: "Web address",
  howHttpHint: "An address answers with HTTP 200",
  howProxy: "Proxy",
  howProxyHint: "The local proxy really forwards traffic",
  howContainer: "Docker container",
  howContainerHint: "The container state is running",
  howPid: "PID file",
  howPidHint: "The process in this file is alive",
  howTailscale: "Tailscale",
  howTailscaleHint: "Tailscale reports connected",

  processName: "Process name",
  portNumber: "Port number",
  commandToRun: "Command",
  urlAddress: "Web address",
  containerName: "Container name",
  pidFilePath: "PID file path",
  startCommand: "Start command",
  stopCommand: "Stop command",
  commandHint: "Leave empty if you only want to watch the status.",

  presetsTitle: "Start from an example",
  advanced: "Advanced",
  jsonTab: "JSON",
  jsonHint: "Paste one card (item) object here. Handy when an AI agent writes your config.",
  invalidJson: "Invalid JSON",
  nameRequired: "Please enter a name",
  idRequired: "An ID is required",
  idExists: "That ID is already used",
  deleteConfirm: "Delete “{name}”?",

  toastSaved: "Saved",
  toastDeleted: "Deleted",
  toastStarted: "Started",
  toastStopped: "Stopped",
  toastStartPending: "Start command ran, but the service is not running yet. Check the log.",
  toastStopPending: "Stop command ran, but the service is still running.",
  toastGroupDeleted: "Status group deleted",
  toastRefreshed: "Statuses refreshed",
  toastCopied: "Copied to clipboard",
  toastError: "Something went wrong: {msg}",

  settingsTitle: "Settings",
  language: "Language",
  auto: "Follow system",
  theme: "Theme",
  light: "Light",
  dark: "Dark",
  refreshInterval: "Refresh interval (ms)",
  closeToTray: "Keep running in tray when window is closed",
  launchAtLogin: "Launch at login",
  launchAtLoginHint: "Start Switchboard hidden in the tray when you sign in.",
  hotkey: "Show window shortcut",
  hotkeyHint: "Click and press a key combination (e.g. Ctrl+Shift+Space). Leave empty to disable; works while the window is hidden.",
  hotkeyRecording: "Press keys…",
  hotkeyEmpty: "Not set",
  hotkeyClear: "Clear",
  advancedSettings: "Advanced settings",
  configPath: "Config file",
  openFolder: "Open folder",
  copyPrompt: "Copy AI prompt",
  loading: "Loading…",
  errorTitle: "Could not start Switchboard",
};

const zh: typeof en = {
  overview: "服务总览",
  summary: "{n} 个正在运行 · 共 {total} 个",
  totalServices: "共 {n} 个服务",
  add: "添加服务",
  addFirst: "添加第一个服务",
  emptyTitle: "还没有服务",
  emptyDesc: "从下面的示例开始，或者让 AI agent 帮你写配置。",
  refresh: "刷新",
  settings: "设置",
  closeWindow: "关闭窗口 (Super+W)",
  edit: "编辑服务",
  basic: "基本信息",
  cancel: "取消",
  save: "保存",
  delete: "删除",
  close: "关闭",
  running: "运行中",
  stopped: "已停止",
  start: "开启",
  stop: "结束",
  editHint: "点击卡片可编辑",

  starting: "启动中…",
  stopping: "停止中…",
  logTab: "运行日志",
  logRefresh: "刷新日志",
  logUnavailable: "暂无日志。通过 Switchboard 启动该服务，或让启动命令指向 systemd 服务。",
  logSourceSwitchboard: "Switchboard 日志",
  logSourceSystemd: "systemd 日志",
  deleteGroup: "删除状态组",
  deleteGroupConfirm: "确定删除「{name}」及其下的所有状态吗？",
  groupStatuses: "{n} 个状态",
  groupDetailHint: "点击状态可编辑；删除会移除该组下的所有状态。",

  name: "名称",
  icon: "图标",
  group: "分组",
  statusGroup: "状态组",
  chooseIcon: "选择图标",
  iconSearch: "搜索图标",
  groupNetwork: "网络",
  groupDevelopment: "开发",
  groupOther: "其他",

  groupHint: "相同分组的卡片会显示在同一区域。同一程序的多个状态请填写相同的「状态组」，会收进一张程序卡片里。",
  statusGroupHint: "同一程序的多个状态填同一个状态组，会收进一张程序卡片里；留空则单独显示。",
  statusGroupPlaceholder: "如 veee",
  groupRunning: "{n}/{total} 运行中",

  projectTitle: "自动配置",
  projectHint: "粘贴项目目录、启动脚本或可执行文件的绝对路径，自动识别 package.json、Docker Compose、Makefile、Cargo.toml、manage.py 并填好卡片；监听端口会在启动后从日志自动捕获。",
  projectDirPlaceholder: "/home/你/Projects/my-app",
  projectDetect: "检测",
  projectRedetect: "重新检测",
  projectDetecting: "识别中…",
  projectNoCommands: "没有找到可运行的入口。",
  projectManager: "包管理器",
  projectRecommended: "推荐",
  projectTypeNode: "Node.js",
  projectTypeCompose: "Docker Compose",
  projectTypeMake: "Makefile",
  projectTypeCargo: "Cargo",
  projectTypeDjango: "Django",
  projectTypeScript: "脚本",
  projectTypeBinary: "可执行文件",
  projectTypeUnknown: "未识别",

  quickAddTitle: "自动配置",
  quickAddHint: "粘贴项目目录、启动脚本或可执行文件的路径，选择下面的入口即可一键添加卡片。",
  quickAddAdded: "已添加「{name}」",

  portListening: "端口 {port} 监听中",
  portNotListening: "端口 {port} 未监听",
  openBrowser: "打开 http://localhost:{port}",
  cardTitle: "卡片",
  presetExistingGroup: "使用已有分组",
  howTitle: "怎么判断它在运行？",
  howProcess: "按进程名",
  howProcessHint: "存在这个名字的进程",
  howPort: "按端口",
  howPortHint: "这个本地端口正在监听",
  howBoth: "进程 + 端口",
  howBothHint: "两者都正常才算运行",
  howCommand: "按命令",
  howCommandHint: "命令执行成功就算运行",
  howHttp: "按网址",
  howHttpHint: "网址能正常访问",
  howProxy: "按代理",
  howProxyHint: "本地代理确实能转发流量",
  howContainer: "按容器",
  howContainerHint: "容器状态是运行中",
  howPid: "按 PID 文件",
  howPidHint: "文件里的进程还活着",
  howTailscale: "按 Tailscale 状态",
  howTailscaleHint: "Tailscale 报告已连接",

  processName: "进程名",
  portNumber: "端口号",
  commandToRun: "命令",
  urlAddress: "网址",
  containerName: "容器名",
  pidFilePath: "PID 文件路径",
  startCommand: "启动命令",
  stopCommand: "停止命令",
  commandHint: "留空表示只看状态，不控制它。",

  presetsTitle: "从示例开始",
  advanced: "高级",
  jsonTab: "JSON",
  jsonHint: "在这里粘贴一个卡片（item）对象，适合 AI agent 写配置。",
  invalidJson: "JSON 格式不对",
  nameRequired: "请填写名称",
  idRequired: "缺少 ID",
  idExists: "这个 ID 已经存在",
  deleteConfirm: "确定删除「{name}」吗？",

  toastSaved: "已保存",
  toastDeleted: "已删除",
  toastStarted: "已启动",
  toastStopped: "已停止",
  toastStartPending: "启动命令已执行，但尚未检测到运行状态，请查看运行日志。",
  toastStopPending: "停止命令已执行，但服务仍在运行。",
  toastGroupDeleted: "状态组已删除",
  toastRefreshed: "状态已刷新",
  toastCopied: "已复制到剪贴板",
  toastError: "出错了：{msg}",

  settingsTitle: "设置",
  language: "语言",
  auto: "跟随系统",
  theme: "主题",
  light: "亮色",
  dark: "暗色",
  refreshInterval: "刷新间隔（毫秒）",
  closeToTray: "关闭窗口后继续在托盘运行",
  launchAtLogin: "随系统启动",
  launchAtLoginHint: "登录系统时在托盘中静默启动，不弹窗。",
  hotkey: "唤出窗口热键",
  hotkeyHint: "点击后按下组合键（如 Ctrl+Shift+Space）；留空表示关闭。窗口隐藏时也能唤出。",
  hotkeyRecording: "请按下组合键…",
  hotkeyEmpty: "未设置",
  hotkeyClear: "清除",
  advancedSettings: "高级设置",
  configPath: "配置文件",
  openFolder: "打开目录",
  copyPrompt: "复制 AI 提示词",
  loading: "加载中…",
  errorTitle: "Switchboard 启动失败",
};

export type MessageKey = keyof typeof en;

export function detectLang(setting: string): Lang {
  if (setting === "en" || setting === "zh-CN") return setting;
  return (navigator.language || "en").toLowerCase().startsWith("zh") ? "zh-CN" : "en";
}

export function createT(lang: Lang) {
  const dict = lang === "zh-CN" ? zh : en;
  return (key: MessageKey, vars?: Record<string, string | number>): string => {
    let text: string = dict[key] ?? en[key] ?? key;
    if (vars) {
      for (const [k, v] of Object.entries(vars)) text = text.replaceAll(`{${k}}`, String(v));
    }
    return text;
  };
}

export function groupLabel(t: (key: MessageKey) => string, group: string): string {
  if (group === "network") return t("groupNetwork");
  if (group === "development") return t("groupDevelopment");
  if (group === "other" || !group) return t("groupOther");
  return group;
}

export function aiPrompt(configPath: string, lang: Lang): string {
  const locale = lang === "zh-CN" ? "Simplified Chinese" : "English";
  return `You are helping configure Switchboard, a cross-platform desktop dashboard for local services.

Config file on this machine: ${configPath}
Reference files in the project root: docs/config.schema.json and docs/CONFIG.en.md / docs/CONFIG.zh-CN.md.

Top level: { settings, items }.
settings: language ("auto" | "en" | "zh-CN"), theme ("light" | "dark"), pollIntervalMs, closeToTray (boolean), launchAtLogin (boolean, starts hidden in the tray at login), hotkey (global shortcut that shows the window, e.g. "Control+Shift+Space"; empty = off).

EACH ITEM IS ONE SMALL CARD = ONE STATUS, controlled on its own. An item has:
- id, name, icon (a lucide-react icon name), group ("network" | "development" | "other"), statusGroup (optional). Cards with the same non-empty statusGroup are nested under one program card — e.g. veee "running" + "proxy" use two cards with statusGroup "veee".
- how: process | port | processPort | command | http | proxy | container | pidfile | tailscale, plus only the matching value field:
  process -> process; port -> port; processPort -> process + port; command -> command; http -> url; proxy -> port; container -> container; pidfile -> pidFile + stopSignal ("term" | "kill"); tailscale -> none.
- start and stop are optional shell commands. Use commands for the current OS.
- projectDir, projectKind ("node" | "compose" | "make" | "cargo" | "django" | "script" | "binary") and projectScript are optional metadata written by the UI's auto-setup; preserve them when present.

When a card starts, Switchboard captures stdout/stderr to <config dir>/logs/<id>.log, auto-detects a listening port from that log and writes it back to the card, so you usually do not need to guess a dev-server port.

Task: read the schema and doc, then edit the config file above. Preserve existing cards unless asked otherwise. Validate the JSON and reply in ${locale} with a short summary.`;
}
