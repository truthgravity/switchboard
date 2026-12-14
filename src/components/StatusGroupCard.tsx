import { ChevronRight } from "lucide-react";
import { iconFor } from "../icons";
import type { createT } from "../i18n";
import type { Item, ItemStatus } from "../types";
import { ItemTile } from "./ItemTile";

type T = ReturnType<typeof createT>;

interface Props {
  name: string;
  items: Item[];
  statuses: Record<string, ItemStatus>;
  t: T;
  busyIds: Set<string>;
  onToggle: (item: Item) => void;
  onEdit: (item: Item) => void;
  onOpen: () => void;
}

/** Strips the program name prefix, e.g. “veee Proxy · 运行” → “运行”. */
function shortName(item: Item, groupName: string) {
  if (!item.name.startsWith(groupName)) return item.name;
  const rest = item.name
    .slice(groupName.length)
    .replace(/^[\s·•:：\-|]+/, "")
    .trim();
  return rest || item.name;
}

/** One program card that nests the statuses sharing the same status group. */
export function StatusGroupCard({ name, items, statuses, t, busyIds, onToggle, onEdit, onOpen }: Props) {
  const runningCount = items.filter((item) => statuses[item.id]?.state === "running").length;
  const allRunning = items.length > 0 && runningCount === items.length;
  const anyRunning = runningCount > 0;
  const Icon = iconFor(items[0]?.icon ?? "Server");

  const tone = allRunning
    ? "bg-emerald-100 text-emerald-600 dark:bg-emerald-500/15 dark:text-emerald-300"
    : anyRunning
      ? "bg-amber-100 text-amber-600 dark:bg-amber-500/15 dark:text-amber-300"
      : "bg-slate-100 text-slate-400 dark:bg-slate-800";

  return (
    <div className={`card flex flex-col gap-2.5 p-3 ${allRunning ? "ring-1 ring-emerald-200 dark:ring-emerald-500/30" : ""}`}>
      <button
        className="flex items-center gap-2.5 rounded-lg px-0.5 py-1 text-left transition hover:bg-slate-50 dark:hover:bg-slate-800"
        title={t("groupDetailHint")}
        onClick={onOpen}
      >
        <div className={`flex h-8 w-8 shrink-0 items-center justify-center rounded-lg ${tone}`}>
          <Icon size={16} strokeWidth={2} />
        </div>
        <p className="min-w-0 flex-1 truncate text-sm font-semibold">{name}</p>
        <span
          className={`rounded-full px-2 py-0.5 text-[10px] font-medium ${
            allRunning
              ? "bg-emerald-50 text-emerald-600 dark:bg-emerald-500/10 dark:text-emerald-300"
              : anyRunning
                ? "bg-amber-50 text-amber-600 dark:bg-amber-500/10 dark:text-amber-300"
                : "bg-slate-100 text-slate-500 dark:bg-slate-800 dark:text-slate-400"
          }`}
        >
          {t("groupRunning", { n: runningCount, total: items.length })}
        </span>
        <ChevronRight size={15} className="shrink-0 text-slate-300 dark:text-slate-600" />
      </button>

      <div className="space-y-2">
        {items.map((item) => (
          <ItemTile
            key={item.id}
            item={item}
            status={statuses[item.id]}
            t={t}
            busy={busyIds.has(item.id)}
            displayName={shortName(item, name)}
            nested
            onToggle={() => onToggle(item)}
            onEdit={() => onEdit(item)}
          />
        ))}
      </div>
    </div>
  );
}
