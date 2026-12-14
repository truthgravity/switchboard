import { useState } from "react";
import { FolderOpen } from "lucide-react";
import { Modal } from "./Modal";
import type { createT } from "../i18n";
import type { Settings } from "../types";

type T = ReturnType<typeof createT>;

interface Props {
  settings: Settings;
  configPath: string;
  t: T;
  onClose: () => void;
  onUpdate: (settings: Settings) => void;
  onOpenFolder: () => void;
}

export function SettingsPanel({
  settings, configPath, t, onClose, onUpdate, onOpenFolder,
}: Props) {
  const [draft, setDraft] = useState(settings);
  const patch = (p: Partial<Settings>) => {
    const next = { ...draft, ...p };
    setDraft(next);
    onUpdate(next);
  };

  return (
    <Modal title={t("settingsTitle")} t={t} onClose={onClose}>
      <div className="space-y-5">
        <label className="block">
          <span className="label">{t("language")}</span>
          <select className="input" value={draft.language} onChange={(e) => patch({ language: e.target.value })}>
            <option value="auto">{t("auto")}</option>
            <option value="en">English</option>
            <option value="zh-CN">简体中文</option>
          </select>
        </label>

        <label className="block">
          <span className="label">{t("theme")}</span>
          <select className="input" value={draft.theme} onChange={(e) => patch({ theme: e.target.value })}>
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
            onChange={(e) => patch({ closeToTray: e.target.checked })}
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
            onChange={(e) => patch({ launchAtLogin: e.target.checked })}
          />
        </label>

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
                onChange={(e) => patch({ pollIntervalMs: Math.max(500, Number(e.target.value)) })}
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
