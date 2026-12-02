// Hit timeline (frontend.md §4 <HitTimelineDialog>, parity row 29; server-api.md §6.2; 08 §8.9): one MC run of an
// attack or group as horizontal per-hit cards (virtualized, drag and wheel scroll, keyboard scroll) or as a table;
// reload markers between the hits, live status stacks per hit, Heat episodes (ignition → end) marked on the hits they
// cover and listed. Loaded lazily (code split, frontend.md §12).
import { useMemo, useRef, useState, type PointerEvent, type WheelEvent } from "react";
import { useIntl } from "react-intl";
import { useVirtualizer } from "@tanstack/react-virtual";
import type { CalcInput, HeatEpisode, ReloadRecord, StatusType, Timeline, TimelineHit, TimelineRequest, TimelineTarget, View } from "../../api/generated";
import { useTimeline } from "../../api/queries";
import { ApiError } from "../../api/client";
import { formatServerMessage, useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { DamageGlyph } from "../../design/Icon";
import { Badge, DataTable, Dialog, Segmented, Skeleton } from "../../design/primitives";
import { cx } from "../../design/primitives/cx";

/** Hits shown at most (server default limit, server-api.md §6.2). */
export const TIMELINE_LIMIT = 2000;
const CARD_W = 148;
const MARKER_W = 72;

export type TimelineItem = { kind: "hit"; hit: TimelineHit; heat: boolean } | { kind: "reload"; reload: ReloadRecord };

/** Whether `t` lies in a Heat episode. */
export function inHeat(episodes: readonly HeatEpisode[], t: number): boolean {
  return episodes.some((e) => t >= e.ignition && t <= e.end);
}

/** Hits and reload markers in time order (a reload sorts before a hit at the same instant). */
export function timelineItems(tl: Timeline): TimelineItem[] {
  const items: (TimelineItem & { at: number; order: number })[] = [
    ...tl.hits.map((h) => ({ kind: "hit" as const, hit: h, heat: inHeat(tl.heat_episodes, h.t), at: h.t, order: 1 })),
    ...tl.reloads.map((r) => ({ kind: "reload" as const, reload: r, at: r.start, order: 0 })),
  ];
  items.sort((a, b) => a.at - b.at || a.order - b.order);
  return items.map(({ at: _at, order: _order, ...rest }) => rest);
}

export interface HitTimelineDialogProps {
  isOpen: boolean;
  onOpenChange: (open: boolean) => void;
  input: CalcInput;
  target: TimelineTarget;
  view: View;
  /** The MC seed to replay (required when `eval.seed` is "auto", API-1). */
  seed: number | undefined;
  title: string;
}

function StackList({ stacks }: { stacks: TimelineHit["stacks"] }) {
  const t = useT();
  const entries = Object.entries(stacks).filter(([, n]) => (n ?? 0) > 0) as [StatusType, number][];
  if (entries.length === 0) return null;
  return (
    <ul className="m-0 flex list-none flex-wrap gap-1 p-0" aria-label={t("results.timeline.stacks")}>
      {entries.map(([s, n]) => (
        <li key={s} className="inline-flex items-center gap-0.5 text-[11px] text-fg-2">
          <DamageGlyph type={s} size={11} />
          <span className="num-table">{n}</span>
        </li>
      ))}
    </ul>
  );
}

function HitCard({ hit, heat }: { hit: TimelineHit; heat: boolean }) {
  const t = useT();
  const f = useFormat();
  return (
    <div
      className={cx(
        "flex h-full flex-col gap-1 rounded-md border bg-surface-2 p-2 text-xs",
        heat ? "border-dt-HEA" : "border-border",
        hit.crit_tier > 0 && "shadow-[inset_0_2px_0_var(--accent)]",
      )}
      data-testid="hit-card"
      data-heat={heat || undefined}
    >
      <div className="flex items-baseline justify-between">
        <span className="font-semibold text-fg-1">{t("results.timeline.hitN", { n: hit.n })}</span>
        <span className="num-table text-fg-3">{f.seconds(hit.t)}</span>
      </div>
      <span className="num-card text-fg-1">{f.damage(hit.damage)}</span>
      <span className="text-fg-2">{t("results.timeline.critTier", { tier: hit.crit_tier })}</span>
      {hit.statuses_applied.length > 0 && (
        <span className="inline-flex flex-wrap items-center gap-0.5 text-fg-2">
          {t("results.timeline.procs")}
          {hit.statuses_applied.map((s, i) => (
            <DamageGlyph key={`${s}-${i}`} type={s} size={11} />
          ))}
        </span>
      )}
      <StackList stacks={hit.stacks} />
      <div className="mt-auto flex flex-wrap gap-1">
        {heat && <Badge tone="warning">{t("results.timeline.heat")}</Badge>}
        {hit.flags.map((fl) => (
          <Badge key={fl}>{t(`results.timeline.flag.${fl}`)}</Badge>
        ))}
      </div>
    </div>
  );
}

function ReloadMarker({ r }: { r: ReloadRecord }) {
  const t = useT();
  const f = useFormat();
  return (
    <div
      className="flex h-full flex-col items-center justify-center gap-1 rounded-md border border-dashed border-stat bg-surface-1 p-1 text-center text-[11px] text-stat"
      data-testid="reload-marker"
    >
      <span className="font-semibold">{t("results.timeline.reload", { n: r.n })}</span>
      <span className="num-table">{f.seconds(r.start)}</span>
      <span className="num-table">{f.seconds(r.end)}</span>
    </div>
  );
}

/** The horizontal, virtualized card strip with wheel and drag scrolling. */
function CardStrip({ items, label }: { items: readonly TimelineItem[]; label: string }) {
  const ref = useRef<HTMLDivElement>(null);
  const drag = useRef<{ x: number; left: number } | null>(null);
  // TanStack Virtual returns fresh functions each render; this component is not memoized by the compiler (fine here).
  // eslint-disable-next-line react-hooks/incompatible-library
  const v = useVirtualizer({
    horizontal: true,
    count: items.length,
    getScrollElement: () => ref.current,
    estimateSize: (i) => (items[i]?.kind === "reload" ? MARKER_W : CARD_W) + 8,
    overscan: 6,
  });
  const onWheel = (e: WheelEvent<HTMLDivElement>) => {
    if (ref.current && Math.abs(e.deltaY) > Math.abs(e.deltaX)) ref.current.scrollLeft += e.deltaY;
  };
  const onPointerDown = (e: PointerEvent<HTMLDivElement>) => {
    if (!ref.current || e.pointerType !== "mouse") return;
    drag.current = { x: e.clientX, left: ref.current.scrollLeft };
    ref.current.setPointerCapture(e.pointerId);
  };
  const onPointerMove = (e: PointerEvent<HTMLDivElement>) => {
    if (drag.current && ref.current) ref.current.scrollLeft = drag.current.left - (e.clientX - drag.current.x);
  };
  const onPointerUp = () => {
    drag.current = null;
  };
  return (
    <div
      ref={ref}
      role="region"
      aria-label={label}
      tabIndex={0}
      onWheel={onWheel}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerUp}
      className="h-56 w-full cursor-grab overflow-x-auto overflow-y-hidden rounded-md border border-border bg-surface-1 select-none active:cursor-grabbing"
      data-testid="timeline-strip"
    >
      <div className="relative h-full" style={{ width: v.getTotalSize() }}>
        {v.getVirtualItems().map((vi) => {
          const it = items[vi.index];
          if (!it) return null;
          return (
            <div key={vi.key} className="absolute top-0 h-full p-1" style={{ left: vi.start, width: vi.size }}>
              {it.kind === "hit" ? <HitCard hit={it.hit} heat={it.heat} /> : <ReloadMarker r={it.reload} />}
            </div>
          );
        })}
      </div>
    </div>
  );
}

function HitTable({ tl }: { tl: Timeline }) {
  const t = useT();
  const f = useFormat();
  return (
    <DataTable
      label={t("results.timeline.table")}
      rows={tl.hits}
      rowKey={(h) => h.n}
      columns={[
        { id: "n", header: t("results.timeline.col.n"), cell: (h) => h.n, numeric: true, isRowHeader: true },
        { id: "t", header: t("results.timeline.col.t"), cell: (h) => f.seconds(h.t), numeric: true },
        { id: "damage", header: t("results.timeline.col.damage"), cell: (h) => f.damage(h.damage), numeric: true },
        { id: "crit", header: t("results.timeline.col.crit"), cell: (h) => h.crit_tier, numeric: true },
        {
          id: "procs",
          header: t("results.timeline.col.procs"),
          cell: (h) => h.statuses_applied.map((s) => t(`damage.${s}.short`)).join(", "),
        },
        {
          id: "stacks",
          header: t("results.timeline.col.stacks"),
          cell: (h) =>
            (Object.entries(h.stacks) as [StatusType, number][])
              .filter(([, n]) => n > 0)
              .map(([s, n]) => `${t(`damage.${s}.short`)} ${n}`)
              .join(", "),
        },
        {
          id: "heat",
          header: t("results.timeline.col.heat"),
          cell: (h) => (inHeat(tl.heat_episodes, h.t) ? t("common.on") : ""),
        },
        { id: "flags", header: t("results.timeline.col.flags"), cell: (h) => h.flags.map((fl) => t(`results.timeline.flag.${fl}`)).join(", ") },
      ]}
    />
  );
}

function TimelineBody({ req, title }: { req: TimelineRequest; title: string }) {
  const t = useT();
  const f = useFormat();
  const intl = useIntl();
  const q = useTimeline(req);
  const [mode, setMode] = useState<"cards" | "table">("cards");
  const items = useMemo(() => (q.data ? timelineItems(q.data) : []), [q.data]);
  if (q.isPending) return <Skeleton lines={6} />;
  if (q.isError) {
    return (
      <p role="alert" className="m-0 text-sm text-danger">
        {q.error instanceof ApiError ? formatServerMessage(intl, q.error.msg) : t("common.error.unknown")}
      </p>
    );
  }
  const tl = q.data;
  return (
    <div className="flex flex-col gap-3" data-testid="timeline">
      <div className="flex flex-wrap items-center gap-3 text-sm">
        <span className="text-fg-2">
          {t("results.timeline.summary", { hits: tl.hits.length, reloads: tl.reloads.length, duration: f.seconds(tl.duration) })}
        </span>
        {req.seed !== undefined && <span className="num-table text-xs text-fg-3">{t("results.timeline.seed", { seed: String(req.seed) })}</span>}
        {tl.truncated && <Badge tone="warning">{t("results.timeline.truncated", { n: TIMELINE_LIMIT })}</Badge>}
        <Segmented
          className="ml-auto"
          label={t("results.timeline.mode")}
          options={[
            { value: "cards", label: t("results.timeline.cards") },
            { value: "table", label: t("results.timeline.tableMode") },
          ]}
          value={mode}
          onChange={setMode}
        />
      </div>
      {tl.hits.length === 0 ? (
        <p className="m-0 text-sm text-fg-3">{t("results.timeline.empty")}</p>
      ) : mode === "cards" ? (
        <>
          <CardStrip items={items} label={t("results.timeline.strip", { attack: title })} />
          <p className="m-0 text-xs text-fg-3">{t("results.timeline.scrollHint")}</p>
        </>
      ) : (
        <div className="max-h-[50vh] overflow-auto">
          <HitTable tl={tl} />
        </div>
      )}
      {tl.heat_episodes.length > 0 && (
        <section>
          <h3 className="mt-0 mb-1 text-xs font-semibold text-fg-2">{t("results.timeline.heatEpisodes")}</h3>
          <ul className="m-0 flex list-none flex-wrap gap-1 p-0" data-testid="heat-episodes">
            {tl.heat_episodes.map((e, i) => (
              <li key={i}>
                <Badge tone="warning">{t("results.timeline.episode", { start: f.seconds(e.ignition), end: f.seconds(e.end) })}</Badge>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}

export function HitTimelineDialog({ isOpen, onOpenChange, input, target, view, seed, title }: HitTimelineDialogProps) {
  const t = useT();
  const req = useMemo<TimelineRequest>(
    () => ({ input, attack: target, view, limit: TIMELINE_LIMIT, ...(seed !== undefined ? { seed } : {}) }),
    [input, target, view, seed],
  );
  return (
    <Dialog title={t("results.timeline.title", { attack: title })} isOpen={isOpen} onOpenChange={onOpenChange} size="lg">
      <TimelineBody req={req} title={title} />
    </Dialog>
  );
}
