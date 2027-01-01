import type { MouseEvent } from "react";
import { ExternalLink, LoaderCircle, Play, Square } from "lucide-react";
import { api } from "../api";
import { iconFor } from "../icons";
import type { createT } from "../i18n";
import type { Item, ItemStatus } from "../types";

type T = ReturnType<typeof createT>;

interface Props {
  item: Item;
  status?: ItemStatus;
  t: T;
  busy: boolean;
  /** Title override, used when the card is nested under a status group. */
  displayName?: string;
  /** Compact style for cards nested inside a status group. */
  nested?: boolean;
  onToggle: () => void;
  onEdit: () => void;
}

/** One small card = one status, with its own Start/Stop button. */
export function ItemTile({ item, status, t, busy, displayName, nested, onToggle, onEdit }: Props) {
  const running = status?.state === "running";
  const listening = status?.listening;
  const listeningKnown = listening === true || listening === false;
  const Icon = iconFor(item.icon);

  const openListeningUrl = (e: MouseEvent) => {
    e.stopPropagation();
    if (item.port) void api.openUrl(`http://localhost:${item.port}`);
  };

  return (
    <div
      role="button"
      tabIndex={0}
      title={t("editHint")}
      onClick={onEdit}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") onEdit();
      }}
      className={
        nested
          ? `flex cursor-pointer items-center gap-2.5 rounded-xl border px-2.5 py-2 transition ${
              running
                ? "border-emerald-200 bg-emerald-50/50 dark:border-emerald-500/30 dark:bg-emerald-500/5"
                : "border-slate-200 bg-slate-50/60 hover:bg-white dark:border-slate-700 dark:bg-slate-800/40 dark:hover:bg-slate-800"
            }`
          : `card flex cursor-pointer items-center gap-3 px-4 py-3 hover:shadow-md ${
              running ? "ring-1 ring-emerald-200 dark:ring-emerald-500/30" : ""
            }`
      }
    >
      <div
        className={`flex shrink-0 items-center justify-center ${
          nested ? "h-8 w-8 rounded-lg" : "h-11 w-11 rounded-xl"
        } ${
          running
            ? "bg-emerald-100 text-emerald-600 dark:bg-emerald-500/15 dark:text-emerald-300"
            : "bg-slate-100 text-slate-400 dark:bg-slate-800"
        }`}
      >
        <Icon size={nested ? 16 : 20} strokeWidth={2} />
      </div>

      <div className="min-w-0 flex-1">
        <p className={`truncate font-semibold ${nested ? "text-[13px]" : "text-sm"}`}>
          {displayName ?? item.name}
        </p>
        <div className="mt-0.5 flex flex-wrap items-center gap-1.5">
          <span
            className={`h-1.5 w-1.5 shrink-0 rounded-full ${running ? "bg-emerald-500" : "bg-slate-400"}`}
          />
          <span
            className={`whitespace-nowrap text-[11px] font-medium ${running ? "text-emerald-600" : "text-slate-400"}`}
          >
            {running ? t("running") : t("stopped")}
          </span>
          {listeningKnown && (
            <span
              className={`ml-1 inline-flex items-center gap-1 whitespace-nowrap rounded-full px-1.5 py-0.5 text-[10px] font-medium ${
                listening
                  ? "bg-emerald-50 text-emerald-600 dark:bg-emerald-500/10 dark:text-emerald-300"
                  : "bg-slate-100 text-slate-500 dark:bg-slate-800 dark:text-slate-400"
              }`}
            >
              <span
                className={`h-1 w-1 rounded-full ${listening ? "bg-emerald-500" : "bg-slate-400"}`}
              />
              {listening
                ? t("portListening", { port: item.port ?? "" })
                : t("portNotListening", { port: item.port ?? "" })}
            </span>
          )}
        </div>
      </div>

      {listening && (
        <button
          className="btn !px-2 !py-1.5 !text-slate-500 hover:!bg-slate-100 hover:!text-indigo-600 dark:hover:!bg-slate-800"
          title={t("openBrowser", { port: item.port ?? "" })}
          onClick={openListeningUrl}
        >
          <ExternalLink size={13} />
        </button>
      )}

      <button
        className={`${
          running
            ? "btn !bg-rose-50 !text-rose-600 hover:!bg-rose-100 dark:!bg-rose-500/10 dark:hover:!bg-rose-500/20"
            : "btn !bg-emerald-600 !text-white hover:!bg-emerald-700 shadow-sm shadow-emerald-100 dark:shadow-none"
        } ${nested ? "!px-2 !py-1.5 !text-xs" : ""}`}
        disabled={busy}
        onClick={(e) => {
          e.stopPropagation();
          onToggle();
        }}
      >
        {busy ? (
          <LoaderCircle size={13} className="animate-spin" />
        ) : running ? (
          <Square size={13} fill="currentColor" />
        ) : (
          <Play size={13} fill="currentColor" />
        )}
        <span>{busy ? (running ? t("stopping") : t("starting")) : running ? t("stop") : t("start")}</span>
      </button>
    </div>
  );
}
