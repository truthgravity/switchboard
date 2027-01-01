import { useState } from "react";
import { FolderOpen } from "lucide-react";
import { Modal } from "./Modal";
import type { createT } from "../i18n";
import type { Settings } from "../types";

type T = ReturnType<typeof createT>;

const MODIFIER_CODES = new Set([
  "ControlLeft", "ControlRight", "ShiftLeft", "ShiftRight",
  "AltLeft", "AltRight", "MetaLeft", "MetaRight",
]);

/** Builds a global-hotkey accelerator string from a keydown (`e.code` names). */
function hotkeyFromEvent(e: React.KeyboardEvent): string | null {
  if (MODIFIER_CODES.has(e.code) || !e.code) return null;
  const mods: string[] = [];
  if (e.ctrlKey) mods.push("Control");
  if (e.altKey) mods.push("Alt");
  if (e.shiftKey) mods.push("Shift");
  if (e.metaKey) mods.push("Super");
  return [...mods, e.code].join("+");
}

function prettyHotkey(value: string): string {
  return value
    .split("+")
    .map((part) => {
      if (part === "Control") return "Ctrl";
      if (/^Key[A-Z]$/.test(part)) return part.slice(3);
      if (/^Digit\d$/.test(part)) return part.slice(5);
      return part;
    })
    .join(" + ");
}

interface Props {
  settings: Settings;
  configPath: string;
  t: T;
  onClose: () => void;
  onUpdate: (settings: Settings) => Promise<void>;
  onOpenFolder: () => void;
}

export function SettingsPanel({
  settings, configPath, t, onClose, onUpdate, onOpenFolder,
}: Props) {
  const [draft, setDraft] = useState(settings);
  const [recording, setRecording] = useState(false);
  const patch = async (p: Partial<Settings>) => {
    const previous = draft;
    const next = { ...draft, ...p };
    setDraft(next);
    try {
      await onUpdate(next);
    } catch {
      // Keep the pane in sync with what actually got saved.
      setDraft(previous);
    }
  };

  return (
    <Modal title={t("settingsTitle")} t={t} onClose={onClose}>
      <div className="space-y-5">
        <label className="block">
          <span className="label">{t("language")}</span>
          <select className="input" value={draft.language} onChange={(e) => void patch({ language: e.target.value })}>
            <option value="auto">{t("auto")}</option>
            <option value="en">English</option>
            <option value="zh-CN">简体中文</option>
            <option value="es">Español</option>
          </select>
        </label>

        <label className="block">
          <span className="label">{t("theme")}</span>
          <select className="input" value={draft.theme} onChange={(e) => void patch({ theme: e.target.value })}>
            <option value="light">{t("light")}</option>
            <option value="dark">{t("dark")}</option>
          </select>
        </label>

        <label className="flex cursor-pointer items-center justify-between gap-4 rounded-xl border border-slate-200 p-4 text-sm dark:border-slate-700">
          <span>{t("closeToTray")}</span>
          <input
            type="checkbox"
            className="h-4 w-4 accent-indigo-600"
            checked={draft.closeToTray}
            onChange={(e) => void patch({ closeToTray: e.target.checked })}
          />
        </label>

        <label className="flex cursor-pointer items-center justify-between gap-4 rounded-xl border border-slate-200 p-4 text-sm dark:border-slate-700">
          <span className="min-w-0">
            <span className="block">{t("launchAtLogin")}</span>
            <span className="mt-0.5 block text-[11px] text-slate-400">{t("launchAtLoginHint")}</span>
          </span>
          <input
            type="checkbox"
            className="h-4 w-4 shrink-0 accent-indigo-600"
            checked={draft.launchAtLogin}
            onChange={(e) => void patch({ launchAtLogin: e.target.checked })}
          />
        </label>

        <div>
          <span className="label">{t("hotkey")}</span>
          <div className="flex gap-2">
            <div
              tabIndex={0}
              role="button"
              className={`input flex flex-1 cursor-pointer items-center font-mono text-xs ${
                recording ? "ring-2 ring-indigo-300 dark:ring-indigo-500/40" : ""
              }`}
              onFocus={() => setRecording(true)}
              onBlur={() => setRecording(false)}
              onKeyDown={(e) => {
                // Keep Ctrl+W and other app shortcuts from firing while recording.
                e.stopPropagation();
                if (e.key === "Escape") {
                  e.preventDefault();
                  e.currentTarget.blur();
                  return;
                }
                if (e.key === "Backspace" && !e.ctrlKey && !e.altKey && !e.metaKey && !e.shiftKey) {
                  e.preventDefault();
                  void patch({ hotkey: "" });
                  return;
                }
                const combo = hotkeyFromEvent(e);
                if (!combo) return;
                e.preventDefault();
                void patch({ hotkey: combo });
                e.currentTarget.blur();
              }}
            >
              {recording ? (
                <span className="text-slate-400">{t("hotkeyRecording")}</span>
              ) : draft.hotkey ? (
                prettyHotkey(draft.hotkey)
              ) : (
                <span className="text-slate-400">{t("hotkeyEmpty")}</span>
              )}
            </div>
            {draft.hotkey && (
              <button className="btn-ghost shrink-0 !py-2" onClick={() => void patch({ hotkey: "" })}>
                {t("hotkeyClear")}
              </button>
            )}
          </div>
          <p className="mt-1.5 text-[11px] text-slate-400">{t("hotkeyHint")}</p>
        </div>

        <details className="group rounded-xl border border-slate-200 dark:border-slate-700">
          <summary className="cursor-pointer px-4 py-3 text-sm font-medium">
            {t("advancedSettings")}
          </summary>
          <div className="space-y-5 border-t border-slate-100 px-4 py-4 dark:border-slate-800">
            <label className="block">
              <span className="label">{t("refreshInterval")}</span>
              <input
                type="number"
                min={500}
                step={100}
                className="input"
                value={draft.pollIntervalMs}
                onChange={(e) => void patch({ pollIntervalMs: Math.max(500, Number(e.target.value)) })}
              />
            </label>

            <div>
              <p className="label">{t("configPath")}</p>
              <p className="break-all rounded-lg bg-slate-50 p-2 font-mono text-[11px] text-slate-500 dark:bg-slate-800">
                {configPath}
              </p>
              <button className="btn-ghost mt-2 !px-2" onClick={onOpenFolder}>
                <FolderOpen size={15} /> {t("openFolder")}
              </button>
            </div>
          </div>
        </details>
      </div>
    </Modal>
  );
}
