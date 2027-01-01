import { useCallback, useEffect, useRef, useState } from "react";
import {
  Activity, Boxes, Container, FileCode2, FolderOpen, Globe, LoaderCircle, PlugZap, RefreshCw, Shield, Terminal, Trash2,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { api } from "../api";
import { Modal } from "./Modal";
import { IconPicker } from "./IconPicker";
import type { Lang, MessageKey, createT } from "../i18n";
import type { How, Item, ItemLog, ProjectCommand, ProjectInfo } from "../types";

type T = ReturnType<typeof createT>;

const HOWS: Array<{ value: How; label: MessageKey; hint: MessageKey; icon: LucideIcon }> = [
  { value: "process", label: "howProcess", hint: "howProcessHint", icon: Activity },
  { value: "port", label: "howPort", hint: "howPortHint", icon: PlugZap },
  { value: "processPort", label: "howBoth", hint: "howBothHint", icon: Boxes },
  { value: "command", label: "howCommand", hint: "howCommandHint", icon: Terminal },
  { value: "http", label: "howHttp", hint: "howHttpHint", icon: Globe },
  { value: "proxy", label: "howProxy", hint: "howProxyHint", icon: Shield },
  { value: "container", label: "howContainer", hint: "howContainerHint", icon: Container },
  { value: "pidfile", label: "howPid", hint: "howPidHint", icon: FileCode2 },
];

function Field({ label, children, mono }: { label: string; children: React.ReactNode; mono?: boolean }) {
  return (
    <label className="block">
      <span className="label">{label}</span>
      {mono ? <div className="[&>input]:font-mono [&>input]:text-xs">{children}</div> : children}
    </label>
  );
}

const PROJECT_KIND_LABEL: Record<string, MessageKey> = {
  node: "projectTypeNode",
  compose: "projectTypeCompose",
  make: "projectTypeMake",
  cargo: "projectTypeCargo",
  django: "projectTypeDjango",
  script: "projectTypeScript",
  binary: "projectTypeBinary",
  unknown: "projectTypeUnknown",
};

export function projectKindLabel(t: T, kind: string) {
  return t(PROJECT_KIND_LABEL[kind] ?? "projectTypeUnknown");
}

export function commandKey(cmd: ProjectCommand) {
  return `${cmd.kind}:${cmd.script ?? cmd.label}`;
}

function defaultsFor(how: How, item: Item): Partial<Item> {
  if ((how === "process" || how === "processPort") && !item.process) return { process: "app" };
  if ((how === "port" || how === "processPort" || how === "proxy") && !item.port) {
    return { port: how === "proxy" ? 7890 : 3000 };
  }
  if (how === "command" && !item.command) return { command: "" };
  if (how === "http" && !item.url) return { url: "http://127.0.0.1:3000" };
  if (how === "proxy" && !item.url) return { url: "https://www.google.com/generate_204" };
  if (how === "container" && !item.container) return { container: "" };
  if (how === "pidfile" && !item.pidFile) return { pidFile: "" };
  return {};
}

interface Props {
  item: Item;
  isNew: boolean;
  items: Item[];
  templates: Item[];
  lang: Lang;
  t: T;
  onClose: () => void;
  onSave: (item: Item) => void;
  onDelete?: () => void;
}

export function ItemEditor({ item, isNew, items, templates, lang, t, onClose, onSave, onDelete }: Props) {
  const [draft, setDraft] = useState<Item>(item);
  const [tab, setTab] = useState<"basic" | "json" | "log">("basic");
  const [jsonText, setJsonText] = useState(JSON.stringify(item, null, 2));
  const [error, setError] = useState("");
  const [projectDir, setProjectDir] = useState(item.projectDir ?? "");
  const [projectInfo, setProjectInfo] = useState<ProjectInfo | null>(null);
  const [projectError, setProjectError] = useState("");
  const [detecting, setDetecting] = useState(false);
  const [log, setLog] = useState<ItemLog | null>(null);
  const [logLoading, setLogLoading] = useState(false);
  const [logError, setLogError] = useState("");
  const detectRequest = useRef(0);
  const autoName = useRef<string | null>(null);
  const logRef = useRef<HTMLPreElement | null>(null);
  const stickToBottom = useRef(true);

  const patch = (p: Partial<Item>) => setDraft((d) => ({ ...d, ...p }));

  const loadLog = useCallback(async () => {
    if (isNew) return;
    setLogLoading(true);
    try {
      setLog(await api.readItemLog(item.id, 500));
      setLogError("");
    } catch (e) {
      setLogError(String(e));
    } finally {
      setLogLoading(false);
    }
  }, [isNew, item.id]);

  // Poll the run log while its tab is open so it stays current.
  useEffect(() => {
    if (tab !== "log" || isNew) return;
    void loadLog();
    const timer = window.setInterval(() => void loadLog(), 2000);
    return () => window.clearInterval(timer);
  }, [tab, isNew, loadLog]);

  // Keep the newest line in view unless the user scrolled up.
  useEffect(() => {
    const el = logRef.current;
    if (el && stickToBottom.current) el.scrollTop = el.scrollHeight;
  }, [log?.content]);

  const detect = useCallback(async (raw: string) => {
    const dir = raw.trim();
    if (!dir) {
      setProjectInfo(null);
      setProjectError("");
      return;
    }
    if (!dir.startsWith("/") && !dir.startsWith("~")) return;
    const request = ++detectRequest.current;
    setDetecting(true);
    setProjectError("");
    try {
      const info = await api.detectProject(dir);
      if (request !== detectRequest.current) return;
      setProjectInfo(info);
    } catch (e) {
      if (request !== detectRequest.current) return;
      setProjectInfo(null);
      setProjectError(String(e));
    } finally {
      if (request === detectRequest.current) setDetecting(false);
    }
  }, []);

  useEffect(() => {
    if (!projectDir.trim()) {
      setProjectInfo(null);
      return;
    }
    const timer = window.setTimeout(() => void detect(projectDir), 450);
    return () => window.clearTimeout(timer);
  }, [projectDir, detect]);

  const applyProjectCommand = (cmd: ProjectCommand) => {
    const nextName = cmd.name ?? projectInfo?.name ?? draft.name;
    const shouldName = !draft.name.trim() || draft.name === autoName.current;
    if (shouldName) autoName.current = nextName;
    patch({
      name: shouldName ? nextName : draft.name,
      icon: draft.icon && draft.icon !== "Server" ? draft.icon : cmd.icon,
      group: draft.group && draft.group !== "other" ? draft.group : cmd.group,
      projectDir: projectInfo?.dir ?? draft.projectDir ?? projectDir.trim(),
      projectKind: cmd.kind,
      projectScript: cmd.script ?? cmd.label,
      how: cmd.how,
      process: cmd.process ?? null,
      port: cmd.port ?? null,
      command: cmd.command ?? null,
      url: null,
      container: null,
      pidFile: null,
      start: cmd.start || null,
      stop: cmd.stop || null,
    });
  };

  const groups = Array.from(new Set(items.map((i) => i.group || "other")));
  const statusGroups = Array.from(
    new Set(items.map((i) => i.statusGroup?.trim()).filter((g): g is string => Boolean(g))),
  );

  const applyPreset = (tpl: Item) => {
    setDraft({ ...tpl, id: isNew ? tpl.id : draft.id });
    setError("");
    setProjectDir(tpl.projectDir ?? "");
    setProjectInfo(null);
    setProjectError("");
    autoName.current = null;
  };

  const switchTab = (next: "basic" | "json" | "log") => {
    if (tab === "json" && next !== "json") {
      try {
        setDraft(JSON.parse(jsonText) as Item);
        setError("");
      } catch {
        setError(t("invalidJson"));
        return;
      }
    }
    if (next === "json") setJsonText(JSON.stringify(draft, null, 2));
    setTab(next);
  };

  const save = () => {
    let result = draft;
    if (tab === "json") {
      try {
        result = JSON.parse(jsonText) as Item;
      } catch {
        setError(t("invalidJson"));
        return;
      }
    }
    if (!result.name?.trim()) {
      setError(t("nameRequired"));
      return;
    }
    if (!result.id?.trim()) {
      result = { ...result, id: result.name.trim().toLowerCase().replace(/\s+/g, "-") };
    }
    if (items.some((s) => s.id === result.id && s.id !== item.id)) {
      setError(t("idExists"));
      return;
    }
    onSave({
      ...result,
      icon: result.icon || "Server",
      group: result.group || "other",
      statusGroup: result.statusGroup?.trim() || null,
      how: result.how || "process",
      stopSignal: result.stopSignal || "term",
      projectDir: result.projectDir?.trim() || null,
      projectKind: result.projectKind?.trim() || null,
      projectScript: result.projectScript?.trim() || null,
    });
  };

  const footer = (
    <>
      <div>
        {!isNew && onDelete && (
          <button className="flex items-center gap-1 text-xs text-slate-400 hover:text-rose-600" onClick={onDelete}>
            <Trash2 size={13} /> {t("delete")}
          </button>
        )}
        {error && <span className="text-xs text-rose-600">{error}</span>}
      </div>
      <div className="flex gap-2">
        <button className="btn-ghost" onClick={onClose}>{t("cancel")}</button>
        <button className="btn-primary" onClick={save}>{t("save")}</button>
      </div>
    </>
  );

  return (
    <Modal title={isNew ? t("add") : t("edit")} subtitle={isNew ? undefined : draft.name} t={t} onClose={onClose} footer={footer} wide>
      <div className="mb-5 flex gap-1 border-b border-slate-100 dark:border-slate-800">
        <button
          className={`border-b-2 px-3 pb-2 text-sm font-medium ${tab === "basic" ? "border-indigo-600 text-indigo-600" : "border-transparent text-slate-400"}`}
          onClick={() => switchTab("basic")}
        >
          {t("basic")}
        </button>
        <button
          className={`border-b-2 px-3 pb-2 text-sm font-medium ${tab === "json" ? "border-indigo-600 text-indigo-600" : "border-transparent text-slate-400"}`}
          onClick={() => switchTab("json")}
        >
          {t("jsonTab")}
        </button>
        {!isNew && (
          <button
            className={`border-b-2 px-3 pb-2 text-sm font-medium ${tab === "log" ? "border-indigo-600 text-indigo-600" : "border-transparent text-slate-400"}`}
            onClick={() => switchTab("log")}
          >
            {t("logTab")}
          </button>
        )}
      </div>

      {tab === "log" ? (
        <div>
          <div className="mb-2 flex items-center gap-2">
            <span className="min-w-0 truncate text-[11px] text-slate-400">
              {log?.source === "systemd"
                ? t("logSourceSystemd")
                : log?.source === "switchboard"
                  ? t("logSourceSwitchboard")
                  : ""}
              {log?.path ? ` · ${log.path}` : ""}
            </span>
            <button
              className="btn-ghost ml-auto shrink-0 !py-1 !text-xs"
              disabled={logLoading}
              onClick={() => void loadLog()}
            >
              {logLoading ? (
                <LoaderCircle size={13} className="animate-spin" />
              ) : (
                <RefreshCw size={13} />
              )}
              {t("logRefresh")}
            </button>
          </div>
          {logError ? (
            <p className="rounded-xl border border-rose-200 p-4 text-xs text-rose-600 dark:border-rose-500/30">
              {logError}
            </p>
          ) : log && log.content ? (
            <pre
              ref={logRef}
              onScroll={(e) => {
                const el = e.currentTarget;
                stickToBottom.current =
                  el.scrollHeight - el.scrollTop - el.clientHeight < 24;
              }}
              className="max-h-[440px] overflow-auto whitespace-pre-wrap break-words rounded-xl bg-slate-950 p-3 font-mono text-[11px] leading-5 text-slate-200"
            >
              {log.content}
            </pre>
          ) : (
            <p className="rounded-xl border border-dashed border-slate-200 p-6 text-center text-xs text-slate-400 dark:border-slate-700">
              {t("logUnavailable")}
            </p>
          )}
        </div>
      ) : tab === "json" ? (
        <div>
          <p className="mb-2 text-xs text-slate-400">{t("jsonHint")}</p>
          <textarea
            className="input min-h-[420px] font-mono text-xs leading-5"
            spellCheck={false}
            value={jsonText}
            onChange={(e) => setJsonText(e.target.value)}
          />
        </div>
      ) : (
        <div className="space-y-6">
          <section className="rounded-xl border border-slate-200 p-4 dark:border-slate-700">
            <p className="text-xs font-semibold">{t("projectTitle")}</p>
            <div className="mt-3 flex gap-2">
              <input
                className="input flex-1 font-mono text-xs"
                placeholder={t("projectDirPlaceholder")}
                value={projectDir}
                onChange={(e) => setProjectDir(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    void detect(projectDir);
                  }
                }}
              />
              <button
                className="btn-ghost shrink-0 !py-2"
                disabled={detecting || !projectDir.trim()}
                onClick={() => void detect(projectDir)}
              >
                {detecting ? <LoaderCircle size={14} className="animate-spin" /> : <FolderOpen size={14} />}
                <span>{detecting ? t("projectDetecting") : projectInfo ? t("projectRedetect") : t("projectDetect")}</span>
              </button>
            </div>
            <p className="mt-1.5 text-[11px] text-slate-400">{t("projectHint")}</p>

            {projectError && <p className="mt-2 text-xs text-rose-600">{projectError}</p>}

            {projectInfo && (
              <div className="mt-3">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="rounded-full bg-indigo-50 px-2 py-0.5 text-[10px] font-medium text-indigo-600 dark:bg-indigo-500/10 dark:text-indigo-300">
                    {projectKindLabel(t, projectInfo.kind)}
                  </span>
                  {projectInfo.manager && (
                    <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] text-slate-500 dark:bg-slate-800 dark:text-slate-400">
                      {t("projectManager")}: {projectInfo.manager}
                    </span>
                  )}
                  {projectInfo.name && <span className="text-[11px] text-slate-400">{projectInfo.name}</span>}
                </div>

                {projectInfo.commands.length > 0 ? (
                  <div className="mt-2 max-h-64 space-y-1.5 overflow-y-auto pr-1">
                    {projectInfo.commands.map((cmd) => {
                      const selected =
                        draft.projectKind === cmd.kind &&
                        draft.projectScript === (cmd.script ?? cmd.label);
                      const recommended =
                        cmd.kind === "node" && (cmd.label === "dev" || cmd.label === "start");
                      return (
                        <button
                          key={commandKey(cmd)}
                          className={`w-full rounded-lg border px-3 py-2 text-left transition ${
                            selected
                              ? "border-indigo-400 bg-indigo-50 ring-1 ring-indigo-200 dark:bg-indigo-500/10 dark:ring-indigo-500/30"
                              : "border-slate-200 hover:border-indigo-200 hover:bg-slate-50 dark:border-slate-700 dark:hover:bg-slate-800"
                          }`}
                          onClick={() => applyProjectCommand(cmd)}
                        >
                          <div className="flex items-center gap-2">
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

                {projectInfo.warnings.length > 0 && (
                  <div className="mt-2 space-y-1">
                    {projectInfo.warnings.map((warning) => (
                      <p key={warning} className="text-[10px] text-amber-600 dark:text-amber-400">{warning}</p>
                    ))}
                  </div>
                )}
              </div>
            )}
          </section>

          {isNew && templates.length > 0 && (
            <section>
              <p className="label">{t("presetsTitle")}</p>
              <div className="flex flex-wrap gap-2">
                {templates.map((tpl) => (
                  <button
                    key={tpl.id}
                    className="rounded-full border border-slate-200 px-3 py-1.5 text-xs hover:border-indigo-300 hover:bg-indigo-50 dark:border-slate-700 dark:hover:bg-indigo-500/10"
                    onClick={() => applyPreset(tpl)}
                  >
                    {tpl.name}
                  </button>
                ))}
              </div>
            </section>
          )}

          <section className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <Field label={t("name")}>
              <input className="input" value={draft.name} placeholder={t("namePlaceholder")} onChange={(e) => patch({ name: e.target.value })} />
            </Field>
            <Field label={t("group")}>
              <input
                className="input"
                list="switchboard-groups"
                value={draft.group}
                onChange={(e) => patch({ group: e.target.value })}
              />
              <datalist id="switchboard-groups">
                {groups.map((g) => (
                  <option key={g} value={g} />
                ))}
                <option value="network" />
                <option value="development" />
                <option value="other" />
              </datalist>
            </Field>
            <Field label={t("statusGroup")}>
              <input
                className="input"
                list="switchboard-status-groups"
                placeholder={t("statusGroupPlaceholder")}
                value={draft.statusGroup ?? ""}
                onChange={(e) => patch({ statusGroup: e.target.value || null })}
              />
              <datalist id="switchboard-status-groups">
                {statusGroups.map((g) => (
                  <option key={g} value={g} />
                ))}
              </datalist>
            </Field>
          </section>
          <div className="-mt-4 space-y-1">
            <p className="text-[11px] text-slate-400">{t("groupHint")}</p>
            <p className="text-[11px] text-slate-400">{t("statusGroupHint")}</p>
          </div>

          <IconPicker value={draft.icon} onChange={(icon) => patch({ icon })} lang={lang} t={t} />

          <section>
            <p className="label">{t("howTitle")}</p>
            <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
              {HOWS.map((how) => {
                const Icon = how.icon;
                const selected = draft.how === how.value;
                return (
                  <button
                    key={how.value}
                    className={`rounded-xl border p-3 text-left transition ${
                      selected
                        ? "border-indigo-400 bg-indigo-50 ring-1 ring-indigo-200 dark:bg-indigo-500/10 dark:ring-indigo-500/30"
                        : "border-slate-200 hover:border-indigo-200 dark:border-slate-700"
                    }`}
                    onClick={() => patch({ how: how.value, ...defaultsFor(how.value, draft) })}
                  >
                    <Icon size={18} className={selected ? "text-indigo-600" : "text-slate-400"} />
                    <p className="mt-2 text-xs font-semibold">{t(how.label)}</p>
                    <p className="mt-0.5 text-[10px] leading-4 text-slate-400">{t(how.hint)}</p>
                  </button>
                );
              })}
            </div>
          </section>

          <section className="rounded-xl border border-slate-200 p-4 dark:border-slate-700">
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              {(draft.how === "process" || draft.how === "processPort") && (
                <Field label={t("processName")}>
                  <input className="input" value={draft.process ?? ""} onChange={(e) => patch({ process: e.target.value || null })} />
                </Field>
              )}
              {(draft.how === "port" || draft.how === "processPort" || draft.how === "proxy") && (
                <Field label={t("portNumber")}>
                  <input type="number" className="input" value={draft.port ?? ""} onChange={(e) => patch({ port: e.target.value ? Number(e.target.value) : null })} />
                </Field>
              )}
              {draft.how === "command" && (
                <>
                  <Field label={t("commandToRun")} mono>
                    <input className="input" value={draft.command ?? ""} onChange={(e) => patch({ command: e.target.value || null })} />
                  </Field>
                  <Field label={t("expectOutput")} mono>
                    <input
                      className="input"
                      placeholder={t("expectOutputPlaceholder")}
                      value={draft.expect ?? ""}
                      onChange={(e) => patch({ expect: e.target.value || null })}
                    />
                  </Field>
                </>
              )}
              {(draft.how === "http" || draft.how === "proxy") && (
                <Field label={t("urlAddress")} mono>
                  <input className="input" value={draft.url ?? ""} onChange={(e) => patch({ url: e.target.value || null })} />
                </Field>
              )}
              {draft.how === "container" && (
                <Field label={t("containerName")} mono>
                  <input className="input" value={draft.container ?? ""} onChange={(e) => patch({ container: e.target.value || null })} />
                </Field>
              )}
              {draft.how === "pidfile" && (
                <Field label={t("pidFilePath")} mono>
                  <input className="input" value={draft.pidFile ?? ""} onChange={(e) => patch({ pidFile: e.target.value || null })} />
                </Field>
              )}
            </div>
            {draft.how === "command" && <p className="mt-3 text-xs text-slate-400">{t("expectOutputHint")}</p>}
          </section>

          <section className="rounded-xl border border-slate-200 p-4 dark:border-slate-700">
            <p className="mb-1 text-xs text-slate-400">{t("commandHint")}</p>
            <div className="mt-3 grid grid-cols-1 gap-4 sm:grid-cols-2">
              <Field label={t("startCommand")} mono>
                <input className="input" placeholder="npm start" value={draft.start ?? ""} onChange={(e) => patch({ start: e.target.value || null })} />
              </Field>
              <Field label={t("stopCommand")} mono>
                <input className="input" placeholder="pkill -f app" value={draft.stop ?? ""} onChange={(e) => patch({ stop: e.target.value || null })} />
              </Field>
            </div>
          </section>
        </div>
      )}
    </Modal>
  );
}
