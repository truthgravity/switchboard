import {
  Children,
  isValidElement,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";

const GAP = 12;
/** A card joins a row when it is at least this tall relative to the tallest card in that row. */
const HEIGHT_TOLERANCE = 0.65;

function columnsFor(width: number): number {
  if (width >= 1024) return 3;
  if (width >= 640) return 2;
  return 1;
}

export interface SizedEntry {
  key: string;
  index: number;
  height: number;
}

/**
 * Packs cards of similar height into the same row (shelf packing):
 * tall status groups land together on one row, short standalone cards on
 * another, instead of stretching short cards to match a tall neighbour.
 * Original config order is restored inside each row, and rows follow the
 * earliest original position of their members.
 */
export function packRows<T extends SizedEntry>(
  entries: T[],
  maxColumns: number,
  tolerance = HEIGHT_TOLERANCE,
): T[][] {
  if (entries.length === 0) return [];
  if (maxColumns <= 1) return [entries];

  const sorted = [...entries].sort((a, b) => b.height - a.height || a.index - b.index);
  const shelves: T[][] = [];
  let current: T[] = [];

  for (const item of sorted) {
    const tallest = current[0]?.height ?? 0;
    if (current.length < maxColumns && (current.length === 0 || item.height >= tallest * tolerance)) {
      current.push(item);
    } else {
      shelves.push(current);
      current = [item];
    }
  }
  if (current.length > 0) shelves.push(current);

  return shelves
    .map((shelf) => shelf.sort((a, b) => a.index - b.index))
    .sort((a, b) => a[0].index - b[0].index);
}

interface Props {
  children: ReactNode;
}

/**
 * Measures each card at the standard single-column width, then arranges
 * similar-height cards into shared rows that divide the available width
 * evenly. Re-measures on resize, status changes and language switches.
 */
export function HeightGroupedGrid({ children }: Props) {
  const containerRef = useRef<HTMLDivElement>(null);
  const measureRef = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  const [heights, setHeights] = useState<Record<string, number>>({});

  const entries = useMemo(
    () =>
      Children.toArray(children).map((node, index) => ({
        key: String((isValidElement(node) ? node.key : null) ?? index),
        index,
        node,
      })),
    [children],
  );
  const entryKeys = entries.map((e) => e.key).join("|");
  const columns = columnsFor(width);
  const refWidth = width > 0 ? (width - (columns - 1) * GAP) / columns : 0;

  useLayoutEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const measure = () => setWidth(el.getBoundingClientRect().width);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  useLayoutEffect(() => {
    const el = measureRef.current;
    if (!el || refWidth <= 0) return;
    const measure = () => {
      const next: Record<string, number> = {};
      for (const child of Array.from(el.children)) {
        const key = child.getAttribute("data-measure-key");
        if (key) next[key] = child.getBoundingClientRect().height;
      }
      setHeights((prev) => {
        const keys = Object.keys(next);
        if (
          keys.length === Object.keys(prev).length &&
          keys.every((k) => Math.abs((prev[k] ?? 0) - next[k]) < 1)
        ) {
          return prev;
        }
        return next;
      });
    };
    measure();
    const observer = new ResizeObserver(measure);
    for (const child of Array.from(el.children)) observer.observe(child);
    return () => observer.disconnect();
  }, [refWidth, entryKeys]);

  const rows = useMemo(
    () =>
      packRows(
        entries.map((e) => ({ key: e.key, index: e.index, height: heights[e.key] ?? 240 })),
        columns,
      ),
    [entries, heights, columns],
  );

  return (
    <div ref={containerRef} className="relative">
      {/* Invisible single-column pass used only to measure natural card heights. */}
      <div
        ref={measureRef}
        aria-hidden="true"
        className="pointer-events-none invisible absolute left-0 top-0 -z-10"
        style={{ width: refWidth > 0 ? refWidth : "100%" }}
      >
        {entries.map((entry) => (
          <div key={entry.key} data-measure-key={entry.key}>
            {entry.node}
          </div>
        ))}
      </div>

      <div className="space-y-3">
        {rows.map((row, rowIndex) => (
          <div key={rowIndex} className="flex items-start gap-3">
            {row.map((entry) => (
              <div key={entry.key} className="min-w-0 flex-1">
                {entries[entry.index].node}
              </div>
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}
