import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AlertTriangle, LayoutGrid, LoaderCircle, Plus, RefreshCw, Settings as SettingsIcon, Sparkles, ToggleRight, X } from "lucide-react";
import { api } from "./api";
import { HeightGroupedGrid } from "./components/HeightGroupedGrid";
import { ItemTile } from "./components/ItemTile";
import { StatusGroupCard } from "./components/StatusGroupCard";
import { StatusGroupDetail } from "./components/StatusGroupDetail";
import { ItemEditor } from "./components/ItemEditor";
import { QuickAdd } from "./components/QuickAdd";
import { SettingsPanel } from "./components/SettingsPanel";
import { aiPrompt, createT, detectLang, groupLabel } from "./i18n";
import { emptyItem, type AppConfig, type Item, type ItemStatus, type PollState } from "./types";

async function copyText(text: string) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const el = document.createElement("textarea");
    el.value = text;
    document.body.appendChild(el);
    el.select();
    document.execCommand("copy");
    el.remove();
  }
}

type GroupEntry =
  | { kind: "item"; item: Item }
  | { kind: "statusGroup"; name: string; items: Item[] };

/** Keeps standalone cards and status groups in the order they first appear. */
function buildEntries(items: Item[]): GroupEntry[] {
  const entries: GroupEntry[] = [];
  const byStatusGroup = new Map<string, Extract<GroupEntry, { kind: "statusGroup" }>>();
  for (const item of items) {
    const key = item.statusGroup?.trim();
    if (!key) {
      entries.push({ kind: "item", item });
      continue;
    }
    const existing = byStatusGroup.get(key);
    if (existing) {
      existing.items.push(item);
    } else {
      const entry: GroupEntry = { kind: "statusGroup", name: key, items: [item] };
      byStatusGroup.set(key, entry);
      entries.push(entry);
    }
  }
  return entries;
}

export default function App() {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [statuses, setStatuses] = useState<Record<string, ItemStatus>>({});
  const [configPath, setConfigPath] = useState("");
  const [templates, setTemplates] = useState<Item[]>([]);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState("");
  const [panel, setPanel] = useState<"none" | "editor" | "settings">("none");
  const [editing, setEditing] = useState<Item>(emptyItem());
  const [isNew, setIsNew] = useState(false);
  const [busyIds, setBusyIds] = useState<Set<string>>(new Set());
  const [detailName, setDetailName] = useState<string | null>(null);
  const [toast, setToast] = useState("");
  const [polling, setPolling] = useState(false);
  const [foreground, setForeground] = useState(false);
  const [waitTick, setWaitTick] = useState(0);
  const refreshPending = useRef(false);
  const refreshSawPolling = useRef(false);

  const lang = detectLang(config?.settings.language ?? "en");
  const t = createT(lang);
  const tRef = useRef(t);
  tRef.current = t;

  const showToast = useCallback((message: string) => {
    setToast(message);
    window.setTimeout(() => setToast(""), 2600);
  }, []);

  useEffect(() => {
    (async () => {
      try {
        const boot = await api.bootstrap();
        setConfig(boot.config);
        setStatuses(boot.statuses);
        setPolling(boot.polling);
        setForeground(boot.foreground);
        setConfigPath(boot.configPath);
      } catch (e) {
        setLoadError(String(e));
      } finally {
        setLoading(false);
      }
    })();
  }, []);

  useEffect(() => {
    const offs: Array<() => void> = [];
    (async () => {
      offs.push(await listen<Record<string, ItemStatus>>("item-statuses", (e) => setStatuses(e.payload)));
      offs.push(await listen<AppConfig>("config-changed", (e) => setConfig(e.payload)));
      offs.push(
        await listen<PollState>("poll-state", (e) => {
          setPolling(e.payload.polling);
          setForeground(e.payload.foreground);
          if (e.payload.polling) {
            if (refreshPending.current) refreshSawPolling.current = true;
          } else if (refreshPending.current && refreshSawPolling.current) {
            refreshPending.current = false;
            refreshSawPolling.current = false;
            showToast(tRef.current("toastRefreshed"));
          }
        }),
      );
    })();
    return () => offs.forEach((off) => off());
  }, []);

  // While the window is in the foreground and waiting for the next round,
  // rotate the refresh icon by 30° clockwise every second.
  useEffect(() => {
    if (!foreground || polling) return;
    const timer = window.setInterval(() => setWaitTick((n) => n + 1), 1000);
    return () => window.clearInterval(timer);
  }, [foreground, polling]);

  useEffect(() => {
    if (polling) setWaitTick(0);
  }, [polling]);

  useEffect(() => {
    document.documentElement.dataset.theme = config?.settings.theme ?? "light";
    document.documentElement.lang = lang;
  }, [config?.settings.theme, lang]);

  const languageSetting = config?.settings.language;
  useEffect(() => {
    if (!languageSetting) return;
    api.templates().then(setTemplates).catch(() => {});
  }, [languageSetting]);

  /** Let the window close through the normal path (hide to tray or exit, per settings). */
  const closeWindow = useCallback(() => {
    getCurrentWindow().close().catch(() => {});
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      // Hyprland maps SUPER+W to CTRL+W; accept both so the shortcut always works.
      if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === "w") {
        e.preventDefault();
        closeWindow();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [closeWindow]);

  const copyPrompt = useCallback(async () => {
    await copyText(aiPrompt(configPath, lang));
    showToast(t("toastCopied"));
  }, [configPath, lang, showToast, t]);

  const items = config?.items ?? [];
  const grouped = useMemo(() => {
    const map = new Map<string, Item[]>();
    for (const item of items) {
      const key = item.group || "other";
      map.set(key, [...(map.get(key) ?? []), item]);
    }
    const order: Record<string, number> = { network: 0, development: 1, other: 2 };
    return Array.from(map.entries())
      .sort((a, b) => (order[a[0]] ?? 9) - (order[b[0]] ?? 9) || a[0].localeCompare(b[0]))
      .map(([group, groupItems]) => [group, buildEntries(groupItems)] as const);
  }, [items]);

  const runningCount = items.filter((i) => statuses[i.id]?.state === "running").length;

  const refresh = useCallback(async () => {
    try {
      refreshPending.current = true;
      refreshSawPolling.current = false;
      // Wakes the backend poller: the round starts immediately and the
      // "poll-state" events drive the spinner and the completion toast.
      await api.refreshNow();
    } catch (e) {
      refreshPending.current = false;
      refreshSawPolling.current = false;
      showToast(t("toastError", { msg: String(e) }));
    }
  }, [showToast, t]);

  const toggle = async (item: Item) => {
    setBusyIds((prev) => new Set(prev).add(item.id));
    const running = statuses[item.id]?.state === "running";
    try {
      // start/stop wait for the real result on the backend, so the card stays
      // in a loading state until the service actually changes state (or the
      // command fails / times out).
      const status = running
        ? await api.stopItem(item.id)
        : await api.startItem(item.id);
      setStatuses((prev) => ({ ...prev, [item.id]: status }));
      if (running) {
        showToast(status.state === "running" ? t("toastStopPending") : t("toastStopped"));
      } else {
        showToast(status.state === "running" ? t("toastStarted") : t("toastStartPending"));
      }
    } catch (e) {
      showToast(t("toastError", { msg: String(e) }));
    } finally {
      setBusyIds((prev) => {
        const next = new Set(prev);
        next.delete(item.id);
        return next;
      });
    }
  };

  const openNew = () => {
    setEditing(emptyItem());
    setIsNew(true);
    setPanel("editor");
  };

  const openEdit = (item: Item) => {
    setEditing(structuredClone(item));
    setIsNew(false);
    setPanel("editor");
  };

  const saveItem = async (item: Item) => {
    try {
      const cfg = await api.saveItem(item);
      setConfig(cfg);
      setPanel("none");
      showToast(t("toastSaved"));
      try {
        const status = await api.checkItem(item.id);
        setStatuses((prev) => ({ ...prev, [item.id]: status }));
      } catch {
        /* the poller will pick it up */
      }
    } catch (e) {
      showToast(t("toastError", { msg: String(e) }));
    }
  };

  /** Adds a card produced by the homepage auto-setup, then checks its status. */
  const quickAdd = async (item: Item) => {
    const cfg = await api.saveItem(item);
    setConfig(cfg);
    showToast(t("quickAddAdded", { name: item.name }));
    try {
      const status = await api.checkItem(item.id);
      setStatuses((prev) => ({ ...prev, [item.id]: status }));
    } catch {
      /* the poller will pick it up */
    }
  };

  const deleteItem = async (item: Item) => {
    if (!window.confirm(t("deleteConfirm", { name: item.name }))) return;
    try {
      setConfig(await api.deleteItem(item.id));
      setPanel("none");
      showToast(t("toastDeleted"));
    } catch (e) {
      showToast(t("toastError", { msg: String(e) }));
    }
  };

  const deleteStatusGroup = async (name: string) => {
    if (!window.confirm(t("deleteGroupConfirm", { name }))) return;
    try {
      setConfig(await api.deleteStatusGroup(name));
      setDetailName(null);
      showToast(t("toastGroupDeleted"));
    } catch (e) {
      showToast(t("toastError", { msg: String(e) }));
    }
  };

  const detailItems = detailName
    ? items.filter((item) => item.statusGroup?.trim() === detailName)
    : [];

  if (loading) {
    return (
      <div className="flex h-full items-center justify-center gap-2 text-sm text-slate-400">
        <LoaderCircle size={18} className="animate-spin" /> {t("loading")}
      </div>
    );
  }

  if (loadError) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-3 text-sm text-rose-500">
        <AlertTriangle size={28} />
        <span>{t("errorTitle")}</span>
        <span className="font-mono text-xs">{loadError}</span>
      </div>
    );
  }

  return (
    <div className="min-h-full">
      <header className="sticky top-0 z-10 border-b border-slate-200 bg-white/85 backdrop-blur dark:border-slate-800 dark:bg-slate-900/85">
        <div className="mx-auto flex h-16 max-w-6xl items-center gap-3 px-6">
          <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-indigo-600 text-white shadow-sm shadow-indigo-200 dark:shadow-none">
            <ToggleRight size={20} />
          </div>
          <div>
            <h1 className="text-sm font-bold tracking-tight">Switchboard</h1>
            <p className="text-[10px] text-slate-400">{t("editHint")}</p>
          </div>
          <div className="ml-auto flex items-center gap-2">
            <button className="btn-ghost !px-2.5" title={t("copyPrompt")} onClick={copyPrompt}>
              <Sparkles size={17} />
            </button>
            <button
              className="btn-ghost !px-2.5"
              title={polling ? t("refreshing") : foreground ? t("refresh") : t("refreshPaused")}
              aria-label={t("refresh")}
              aria-busy={polling}
              onClick={refresh}
            >
              <RefreshCw
                size={17}
                className={polling ? "animate-spin" : foreground ? "transition-transform duration-300 ease-out" : undefined}
                style={polling ? undefined : { transform: `rotate(${(waitTick % 12) * 30}deg)` }}
              />
            </button>
            <button className="btn-ghost !px-2.5" title={t("settings")} onClick={() => setPanel("settings")}>
              <SettingsIcon size={18} />
            </button>
            <button className="btn-primary" onClick={openNew}>
              <Plus size={16} /> <span className="hidden sm:inline">{t("add")}</span>
            </button>
            <button className="btn-ghost !px-2.5" title={t("closeWindow")} onClick={closeWindow}>
              <X size={18} />
            </button>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-6xl px-6 py-8">
        <div className="mb-8 flex flex-wrap items-end justify-between gap-3">
          <div>
            <div className="flex items-center gap-2">
              <LayoutGrid size={20} className="text-indigo-600" />
              <h2 className="text-2xl font-bold tracking-tight">{t("overview")}</h2>
            </div>
            <p className="mt-2 text-sm text-slate-500 dark:text-slate-400">
              <span className="font-semibold text-emerald-600 dark:text-emerald-400">{runningCount}</span>{" "}
              {t("running")} · {t("totalServices", { n: items.length })}
            </p>
          </div>
        </div>

        <QuickAdd items={items} t={t} onAdd={quickAdd} />

        {grouped.length === 0 ? (
          <div className="card flex flex-col items-center justify-center gap-4 py-24 text-center">
            <div className="flex h-14 w-14 items-center justify-center rounded-2xl bg-indigo-50 text-indigo-500 dark:bg-indigo-500/10">
              <ToggleRight size={28} />
            </div>
            <div>
              <p className="font-semibold">{t("emptyTitle")}</p>
              <p className="mt-1 text-xs text-slate-400">{t("emptyDesc")}</p>
            </div>
            <button className="btn-primary" onClick={openNew}>
              <Plus size={15} /> {t("addFirst")}
            </button>
          </div>
        ) : (
          <div className="space-y-8">
            {grouped.map(([group, entries]) => (
              <section key={group}>
                <div className="mb-3 flex items-center gap-2">
                  <h3 className="text-sm font-semibold">{groupLabel(t, group)}</h3>
                  <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] text-slate-500 dark:bg-slate-800">
                    {entries.reduce((n, e) => n + (e.kind === "item" ? 1 : e.items.length), 0)}
                  </span>
                </div>
                <HeightGroupedGrid>
                  {entries.map((entry) =>
                    entry.kind === "statusGroup" ? (
                      <StatusGroupCard
                        key={`status-group:${entry.name}`}
                        name={entry.name}
                        items={entry.items}
                        statuses={statuses}
                        t={t}
                        busyIds={busyIds}
                        onToggle={toggle}
                        onEdit={openEdit}
                        onOpen={() => setDetailName(entry.name)}
                      />
                    ) : (
                      <ItemTile
                        key={entry.item.id}
                        item={entry.item}
                        status={statuses[entry.item.id]}
                        t={t}
                        busy={busyIds.has(entry.item.id)}
                        onToggle={() => toggle(entry.item)}
                        onEdit={() => openEdit(entry.item)}
                      />
                    ),
                  )}
                </HeightGroupedGrid>
              </section>
            ))}
          </div>
        )}
      </main>

      {panel === "editor" && (
        <ItemEditor
          item={editing}
          isNew={isNew}
          items={items}
          templates={templates}
          lang={lang}
          t={t}
          onClose={() => setPanel("none")}
          onSave={saveItem}
          onDelete={isNew ? undefined : () => deleteItem(editing)}
        />
      )}

      {detailName && detailItems.length > 0 && (
        <StatusGroupDetail
          name={detailName}
          items={detailItems}
          statuses={statuses}
          t={t}
          onClose={() => setDetailName(null)}
          onEdit={(item) => {
            setDetailName(null);
            openEdit(item);
          }}
          onDelete={() => void deleteStatusGroup(detailName)}
        />
      )}

      {panel === "settings" && config && (
        <SettingsPanel
          settings={config.settings}
          configPath={configPath}
          t={t}
          onClose={() => setPanel("none")}
          onUpdate={async (settings) => {
            try {
              setConfig(await api.updateSettings(settings));
            } catch (e) {
              showToast(t("toastError", { msg: String(e) }));
              throw e;
            }
          }}
          onOpenFolder={() => api.openConfigDir().catch((e) => showToast(String(e)))}
        />
      )}

      {toast && (
        <div className="pointer-events-none fixed bottom-6 left-1/2 z-[60] -translate-x-1/2 rounded-full bg-slate-900 px-4 py-2 text-xs text-white shadow-lg dark:bg-slate-100 dark:text-slate-900">
          {toast}
        </div>
      )}
    </div>
  );
}
