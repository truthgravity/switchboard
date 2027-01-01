import { invoke } from "@tauri-apps/api/core";
import type {
  AppConfig,
  Bootstrap,
  Item,
  ItemLog,
  ItemStatus,
  ProjectInfo,
  Settings,
} from "./types";

export const api = {
  bootstrap: () => invoke<Bootstrap>("bootstrap"),
  templates: () => invoke<Item[]>("templates"),
  detectProject: (dir: string) => invoke<ProjectInfo>("detect_project", { dir }),
  saveItem: (item: Item) => invoke<AppConfig>("save_item", { item }),
  deleteItem: (id: string) => invoke<AppConfig>("delete_item", { id }),
  deleteStatusGroup: (group: string) =>
    invoke<AppConfig>("delete_status_group", { group }),
  readItemLog: (id: string, lines?: number) =>
    invoke<ItemLog>("read_item_log", { id, lines }),
  updateSettings: (settings: Settings) =>
    invoke<AppConfig>("update_settings", { settings }),
  reorderItems: (ids: string[]) =>
    invoke<AppConfig>("reorder_items", { ids }),
  startItem: (id: string) => invoke<ItemStatus>("start_item", { id }),
  stopItem: (id: string) => invoke<ItemStatus>("stop_item", { id }),
  checkItem: (id: string) => invoke<ItemStatus>("check_item", { id }),
  checkAll: () => invoke<Record<string, ItemStatus>>("check_all"),
  refreshNow: () => invoke<void>("refresh_now"),
  openConfigDir: () => invoke<void>("open_config_dir"),
  openUrl: (url: string) => invoke<void>("open_url", { url }),
};
