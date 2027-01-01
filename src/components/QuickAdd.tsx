import { useCallback, useEffect, useRef, useState } from "react";
import { FolderSearch, LoaderCircle, Plus } from "lucide-react";
import { api } from "../api";
import { emptyItem, type Item, type ProjectCommand, type ProjectInfo } from "../types";
import type { createT } from "../i18n";
import { commandKey, projectKindLabel } from "./ItemEditor";

type T = ReturnType<typeof createT>;

interface Props {
  items: Item[];
  t: T;
  onAdd: (item: Item) => Promise<void>;
}

/** Keeps ids unique when several cards are auto-added from the same project. */
function uniqueId(name: string, items: Item[]): string {
  const base =
    name
      .trim()
      .toLowerCase()
      .replace(/\s+/g, "-")
      .replace(/[^a-z0-9\-_.]/g, "") || "service";
  const taken = new Set(items.map((item) => item.id));
  if (!taken.has(base)) return base;
  let index = 2;
  while (taken.has(`${base}-${index}`)) index += 1;
  return `${base}-${index}`;
}

export function QuickAdd({ items, t, onAdd }: Props) {
  const [path, setPath] = useState("");
  const [info, setInfo] = useState<ProjectInfo | null>(null);
  const [error, setError] = useState("");
  const [detecting, setDetecting] = useState(false);
  const [adding, setAdding] = useState<string | null>(null);
  const requestRef = useRef(0);

  const detect = useCallback(async (raw: string) => {
    const value = raw.trim();
    if (!value) {
      setInfo(null);
      setError("");
      return;
    }
    if (!value.startsWith("/") && !value.startsWith("~")) return;
    const request = ++requestRef.current;
    setDetecting(true);
    setError("");
    try {
      const result = await api.detectProject(value);
      if (request !== requestRef.current) return;
      setInfo(result);
    } catch (e) {
      if (request !== requestRef.current) return;
      setInfo(null);
      setError(String(e));
    } finally {
      if (request === requestRef.current) setDetecting(false);
    }
  }, []);

  useEffect(() => {
    if (!path.trim()) {
      setInfo(null);
      setError("");
      return;
    }
    const timer = window.setTimeout(() => void detect(path), 450);
    return () => window.clearTimeout(timer);
  }, [path, detect]);

  const add = async (cmd: ProjectCommand) => {
    if (!info) return;
    const name = cmd.name ?? info.name ?? cmd.label;
    const item: Item = {
      ...emptyItem(),
      id: uniqueId(name, items),
      name,
      icon: cmd.icon || "Server",
      group: cmd.group || "other",
      how: cmd.how,
      process: cmd.process ?? null,
      port: cmd.port ?? null,
      command: cmd.command ?? null,
      start: cmd.start || null,
      stop: cmd.stop || null,
      projectDir: info.dir,
      projectKind: cmd.kind,
      projectScript: cmd.script ?? cmd.label,
    };
    setAdding(commandKey(cmd));
    try {
      await onAdd(item);
      setPath("");
      setInfo(null);
      setError("");
    } catch (e) {
      setError(String(e));
    } finally {
      setAdding(null);
    }
  };

  return (
    <section className="card mb-8 p-4">
      <div className="flex items-center gap-2">
        <FolderSearch size={17} className="text-indigo-600" />
        <p className="text-sm font-semibold">{t("quickAddTitle")}</p>
      </div>
      <div className="mt-3 flex gap-2">
        <input
          className="input flex-1 font-mono text-xs"
          placeholder={t("projectDirPlaceholder")}
          value={path}
          autoFocus
          onChange={(e) => setPath(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              void detect(path);
            }
          }}
        />
        <button
          className="btn-ghost shrink-0 !py-2"
          disabled={detecting || !path.trim()}
          onClick={() => void detect(path)}
        >
          {detecting ? <LoaderCircle size={14} className="animate-spin" /> : <FolderSearch size={14} />}
          <span>{detecting ? t("projectDetecting") : info ? t("projectRedetect") : t("projectDetect")}</span>
        </button>
      </div>
      <p className="mt-1.5 text-[11px] text-slate-400">{t("quickAddHint")}</p>

      {error && <p className="mt-2 text-xs text-rose-600">{error}</p>}

      {info && (
        <div className="mt-3">
          <div className="flex flex-wrap items-center gap-2">
            <span className="rounded-full bg-indigo-50 px-2 py-0.5 text-[10px] font-medium text-indigo-600 dark:bg-indigo-500/10 dark:text-indigo-300">
              {projectKindLabel(t, info.kind)}
            </span>
            {info.manager && (
              <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] text-slate-500 dark:bg-slate-800 dark:text-slate-400">
                {t("projectManager")}: {info.manager}
              </span>
            )}
            {info.name && <span className="text-[11px] text-slate-400">{info.name}</span>}
          </div>

          {info.commands.length > 0 ? (
            <div className="mt-2 max-h-64 space-y-1.5 overflow-y-auto pr-1">
              {info.commands.map((cmd) => {
                const key = commandKey(cmd);
                const busy = adding === key;
                const recommended =
                  cmd.kind === "node" && (cmd.label === "dev" || cmd.label === "start");
                return (
                  <button
                    key={key}
                    className="w-full rounded-lg border border-slate-200 px-3 py-2 text-left transition hover:border-indigo-300 hover:bg-indigo-50/60 disabled:opacity-60 dark:border-slate-700 dark:hover:bg-indigo-500/10"
                    disabled={adding !== null}
                    onClick={() => void add(cmd)}
                  >
                    <div className="flex items-center gap-2">
                      {busy ? (
                        <LoaderCircle size={13} className="animate-spin text-indigo-600" />
                      ) : (
                        <Plus size={13} className="text-indigo-600" />
                      )}
                      <span className="text-xs font-semibold">{cmd.label}</span>
                      {recommended && (
                        <span className="rounded-full bg-emerald-50 px-1.5 py-0.5 text-[9px] font-medium text-emerald-600 dark:bg-emerald-500/10 dark:text-emerald-300">
                          {t("projectRecommended")}
                        </span>
                      )}
                      <span className="ml-auto text-[9px] text-slate-400">
                        {projectKindLabel(t, cmd.kind)}
                      </span>
                    </div>
                    <p className="mt-0.5 truncate font-mono text-[10px] text-slate-400">{cmd.start}</p>
                    {cmd.warning && (
                      <p className="mt-0.5 text-[10px] text-amber-600 dark:text-amber-400">{cmd.warning}</p>
                    )}
                  </button>
                );
              })}
            </div>
          ) : (
            <p className="mt-2 text-xs text-slate-400">{t("projectNoCommands")}</p>
          )}

          {info.warnings.length > 0 && (
            <div className="mt-2 space-y-1">
              {info.warnings.map((warning) => (
                <p key={warning} className="text-[10px] text-amber-600 dark:text-amber-400">
                  {warning}
                </p>
              ))}
            </div>
          )}
        </div>
      )}
    </section>
  );
}
