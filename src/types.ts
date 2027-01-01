export type ItemState = "running" | "stopped";

export type How =
  | "process"
  | "port"
  | "processPort"
  | "command"
  | "http"
  | "proxy"
  | "container"
  | "pidfile";

/** One card = one status, checked and controlled on its own. */
export interface Item {
  id: string;
  name: string;
  icon: string;
  group: string;
  /** Cards with the same non-empty status group are statuses of one program, nested under a single card. */
  statusGroup?: string | null;
  how: How;
  process?: string | null;
  port?: number | null;
  command?: string | null;
  /** Optional substring the command output must contain (used with how = "command"). */
  expect?: string | null;
  url?: string | null;
  container?: string | null;
  pidFile?: string | null;
  start?: string | null;
  stop?: string | null;
  stopSignal?: string;
  /** Project this card was auto-configured from, for re-detection. */
  projectDir?: string | null;
  projectKind?: string | null;
  projectScript?: string | null;
}

export interface ProjectCommand {
  kind: string;
  label: string;
  script?: string | null;
  name?: string | null;
  icon: string;
  group: string;
  how: How;
  process?: string | null;
  port?: number | null;
  command?: string | null;
  start: string;
  stop: string;
  warning?: string | null;
}

export interface ProjectInfo {
  dir: string;
  kind: string;
  name?: string | null;
  manager?: string | null;
  commands: ProjectCommand[];
  warnings: string[];
}

export interface Settings {
  language: string;
  theme: string;
  pollIntervalMs: number;
  closeToTray: boolean;
  launchAtLogin: boolean;
  /** Global shortcut that shows the window, e.g. "Control+Shift+Space". Empty = disabled. */
  hotkey: string;
}

export interface AppConfig {
  settings: Settings;
  items: Item[];
}

export interface ItemStatus {
  id: string;
  state: ItemState;
  detail: string;
  checkedAt: number;
  /** Whether the configured port is listening right now, if one is set. */
  listening?: boolean | null;
  error?: string | null;
}

export interface Bootstrap {
  config: AppConfig;
  statuses: Record<string, ItemStatus>;
  configPath: string;
  polling: boolean;
  foreground: boolean;
}

export interface PollState {
  polling: boolean;
  foreground: boolean;
}

export interface ItemLog {
  /** Where the log came from. */
  source: "switchboard" | "systemd" | "none";
  content: string;
  /** Log file path, or the systemd unit name. */
  path?: string | null;
}

export const emptyItem = (): Item => ({
  id: "",
  name: "",
  icon: "Server",
  group: "other",
  statusGroup: null,
  how: "process",
  process: null,
  port: null,
  command: null,
  url: null,
  container: null,
  pidFile: null,
  start: null,
  stop: null,
  stopSignal: "term",
  projectDir: null,
  projectKind: null,
  projectScript: null,
});
