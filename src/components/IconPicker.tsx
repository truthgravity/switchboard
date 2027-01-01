import { useState } from "react";
import { ChevronDown } from "lucide-react";
import { iconFor, iconLabels } from "../icons";
import type { Lang, createT } from "../i18n";

type T = ReturnType<typeof createT>;

interface Props {
  value: string;
  onChange: (name: string) => void;
  lang: Lang;
  t: T;
}

export function IconPicker({ value, onChange, lang, t }: Props) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const Current = iconFor(value);
  const q = query.trim().toLowerCase();
  const list = iconLabels(lang).filter(
    (item) =>
      item.name.toLowerCase().includes(q) ||
      item.label.toLowerCase().includes(q),
  );

  return (
    <div>
      <span className="label">{t("icon")}</span>
      <button
        type="button"
        className="flex w-full items-center gap-3 rounded-lg border border-slate-200 bg-white px-3 py-2 text-left dark:border-slate-700 dark:bg-slate-800"
        onClick={() => setOpen((v) => !v)}
      >
        <span className="flex h-9 w-9 items-center justify-center rounded-lg bg-indigo-50 text-indigo-600 dark:bg-indigo-500/15">
          <Current size={18} />
        </span>
        <span className="flex-1 text-sm">{value}</span>
        <ChevronDown size={16} className="text-slate-400" />
      </button>
      {open && (
        <div className="mt-2 rounded-xl border border-slate-200 p-2 dark:border-slate-700">
          <input
            className="input mb-2"
            placeholder={t("iconSearch")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          <div className="grid max-h-56 grid-cols-8 gap-1 overflow-y-auto">
            {list.map((item) => {
              const Icon = iconFor(item.name);
              const selected = item.name === value;
              return (
                <button
                  key={item.name}
                  type="button"
                  title={item.label}
                  className={`flex h-10 items-center justify-center rounded-lg transition ${
                    selected
                      ? "bg-indigo-600 text-white"
                      : "text-slate-500 hover:bg-slate-100 dark:hover:bg-slate-800"
                  }`}
                  onClick={() => {
                    onChange(item.name);
                    setOpen(false);
                  }}
                >
                  <Icon size={18} />
                </button>
              );
            })}
            {list.length === 0 && (
              <p className="col-span-8 py-4 text-center text-xs text-slate-400">—</p>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
