import { Trash2 } from "lucide-react";
import { iconFor } from "../icons";
import type { createT } from "../i18n";
import type { Item, ItemStatus } from "../types";
import { Modal } from "./Modal";

type T = ReturnType<typeof createT>;

interface Props {
  name: string;
  items: Item[];
  statuses: Record<string, ItemStatus>;
  t: T;
  onClose: () => void;
  onEdit: (item: Item) => void;
  onDelete: () => void;
}

/** Detail dialog for one status group. Deleting lives here so it is not a misclick away. */
export function StatusGroupDetail({ name, items, statuses, t, onClose, onEdit, onDelete }: Props) {
  const footer = (
    <>
      <button
        className="flex items-center gap-1 text-xs text-rose-600 hover:text-rose-700"
        onClick={onDelete}
      >
        <Trash2 size={13} /> {t("deleteGroup")}
      </button>
      <button className="btn-ghost" onClick={onClose}>
        {t("close")}
      </button>
    </>
  );

  return (
    <Modal
      title={name}
      subtitle={t("groupStatuses", { n: items.length })}
      t={t}
      onClose={onClose}
      footer={footer}
    >
      <p className="mb-3 text-xs text-slate-400">{t("groupDetailHint")}</p>
      <div className="space-y-2">
        {items.map((item) => {
          const running = statuses[item.id]?.state === "running";
          const listening = statuses[item.id]?.listening;
          const Icon = iconFor(item.icon);
          return (
            <button
              key={item.id}
              className="flex w-full items-center gap-3 rounded-xl border border-slate-200 px-3 py-2.5 text-left transition hover:border-indigo-300 hover:bg-indigo-50/50 dark:border-slate-700 dark:hover:border-indigo-500/40 dark:hover:bg-indigo-500/5"
              title={t("editHint")}
              onClick={() => onEdit(item)}
            >
              <span
                className={`flex h-9 w-9 shrink-0 items-center justify-center rounded-lg ${
                  running
                    ? "bg-emerald-100 text-emerald-600 dark:bg-emerald-500/15 dark:text-emerald-300"
                    : "bg-slate-100 text-slate-400 dark:bg-slate-800"
                }`}
              >
                <Icon size={17} strokeWidth={2} />
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate text-sm font-medium">{item.name}</span>
                <span className="mt-0.5 flex flex-wrap items-center gap-1.5 text-[11px] text-slate-400">
                  <span
                    className={`h-1.5 w-1.5 rounded-full ${running ? "bg-emerald-500" : "bg-slate-400"}`}
                  />
                  <span className={running ? "text-emerald-600" : ""}>
                    {running ? t("running") : t("stopped")}
                  </span>
                  {item.port && (listening === true || listening === false) && (
                    <span
                      className={`rounded-full px-1.5 py-0.5 ${
                        listening
                          ? "bg-emerald-50 text-emerald-600 dark:bg-emerald-500/10 dark:text-emerald-300"
                          : "bg-slate-100 text-slate-500 dark:bg-slate-800"
                      }`}
                    >
                      {listening
                        ? t("portListening", { port: item.port })
                        : t("portNotListening", { port: item.port })}
                    </span>
                  )}
                </span>
              </span>
            </button>
          );
        })}
      </div>
    </Modal>
  );
}
