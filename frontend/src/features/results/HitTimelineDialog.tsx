// Hit timeline (frontend.md §4 <HitTimelineDialog>, parity row 29; server-api.md §6.2; 08 §8.9): one MC run (run index
// chosen by the user, default 0) of an attack or group as horizontal per-hit cards (virtualized, drag and wheel
// scroll, keyboard scroll) or as a table. Per hit (08 §8.9): number and time, damage on the view, crit tier and crit
// factor c_k, effective armor and armor DR at the hit, stance and heavy-combo multipliers, extra hits by kind (Xata's
// Whisper, Toxic Lash hit and its one tick, flat-per-status, effect keys), statuses applied with Primary
// Debilitate's added component procs marked separately, the one-tick value of each DoT proc applied, and the live
// stacks "before the hit (game order)" (CD-04). Reload markers between the hits; Heat episodes (ignition → end)
// marked on the hits they cover and listed. Loaded lazily (code split, frontend.md §12).
import { useMemo, useRef, useState, type PointerEvent, type WheelEvent } from "react";
import { useIntl } from "react-intl";
import { useVirtualizer } from "@tanstack/react-virtual";
import type { CalcInput, HeatEpisode, ReloadRecord, StatusType, Timeline, TimelineHit, TimelineRequest, TimelineTarget, View } from "../../api/generated";
import { useTimeline } from "../../api/queries";
import { ApiError } from "../../api/client";
import { formatServerMessage, useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { DamageGlyph } from "../../design/Icon";
import { Badge, DataTable, Dialog, NumberField, Segmented, Skeleton } from "../../design/primitives";
import { cx } from "../../design/primitives/cx";
import { useExtraHitLabel } from "./labels";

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
  /** The seed was drawn for this dialog because no simulation result exists yet. */
  freshSeed?: boolean;
  /** MC runs of the request whose seed is replayed (the run index is 0 … runs − 1). */
  runs: number;
  title: string;
}

/** The non-zero entries of a per-status record, in record order. */
function statusEntries(rec: { [key in StatusType]?: number }): [StatusType, number][] {
  return (Object.entries(rec) as [StatusType, number | undefined][]).filter((e): e is [StatusType, number] => (e[1] ?? 0) !== 0);
}

function StackList({ stacks }: { stacks: TimelineHit["stacks"] }) {
  const t = useT();
  const entries = statusEntries(stacks).filter(([, n]) => n > 0);
  if (entries.length === 0) return null;
  return (
    <div className="flex flex-col gap-0.5">
      <span className="text-[10px] text-fg-3">{t("results.timeline.stacks")}</span>
      <ul className="m-0 flex list-none flex-wrap gap-1 p-0" aria-label={t("results.timeline.stacks")}>
        {entries.map(([s, n]) => (
          <li key={s} className="inline-flex items-center gap-0.5 text-[11px] text-fg-2">
            <DamageGlyph type={s} size={11} />
            <span className="num-table">{n}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** The optional per-hit numbers of 08 §8.9 as label/value pairs (absent fields are left out). */
function useHitDetails() {
  const t = useT();
  const f = useFormat();
  return (hit: TimelineHit): [string, string][] => {
    const out: [string, string][] = [];
    if (hit.crit_mult !== undefined) out.push([t("results.timeline.critMult"), t("results.timeline.mult", { x: f.number(hit.crit_mult, 3) })]);
    if (hit.armor_eff !== undefined) out.push([t("results.timeline.armor"), f.number(hit.armor_eff, 1)]);
    if (hit.armor_reduction !== undefined) out.push([t("results.timeline.armorDr"), f.percent(hit.armor_reduction)]);
    if (hit.stance_mult !== undefined) out.push([t("results.timeline.stance"), t("results.timeline.mult", { x: f.number(hit.stance_mult, 3) })]);
    if (hit.heavy_combo_mult !== undefined) {
      out.push([t("results.timeline.heavyCombo"), t("results.timeline.mult", { x: f.number(hit.heavy_combo_mult, 3) })]);
    }
    return out;
  };
}

/** Text of the extra hits of a hit (`Xata's Whisper 120; Toxic Lash 80`). */
function useExtraHitsText() {
  const f = useFormat();
  const label = useExtraHitLabel();
  return (hit: TimelineHit) => hit.extra_hits.map((x) => `${label(x.kind)} ${f.damage(x.damage)}`).join("; ");
}

function HitCard({ hit, heat }: { hit: TimelineHit; heat: boolean }) {
  const t = useT();
  const f = useFormat();
  const details = useHitDetails()(hit);
  const extraLabel = useExtraHitLabel();
  const ticks = statusEntries(hit.tick_values);
  const added = hit.statuses_added ?? [];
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
      {details.length > 0 && (
        <dl className="m-0 grid grid-cols-[auto_1fr] gap-x-1.5 text-[11px]" data-testid="hit-details">
          {details.map(([k, v]) => (
            <div key={k} className="contents">
              <dt className="text-fg-3">{k}</dt>
              <dd className="num-table m-0 text-right text-fg-2">{v}</dd>
            </div>
          ))}
        </dl>
      )}
      {hit.extra_hits.length > 0 && (
        <ul className="m-0 flex list-none flex-col p-0 text-[11px]" aria-label={t("results.timeline.extraHits")} data-testid="extra-hits">
          {hit.extra_hits.map((x, i) => (
            <li key={`${x.kind}-${i}`} className="flex justify-between gap-1 text-fg-2">
              <span className="truncate">{extraLabel(x.kind)}</span>
              <span className="num-table">{f.damage(x.damage)}</span>
            </li>
          ))}
        </ul>
      )}
      {hit.statuses_applied.length > 0 && (
        <span className="inline-flex flex-wrap items-center gap-0.5 text-fg-2">
          {t("results.timeline.procs")}
          {hit.statuses_applied.map((s, i) => (
            <DamageGlyph key={`${s}-${i}`} type={s} size={11} />
          ))}
        </span>
      )}
      {added.length > 0 && (
        <span className="inline-flex flex-wrap items-center gap-0.5 self-start rounded border border-dashed border-border px-1 text-fg-2" data-testid="statuses-added">
          {t("results.timeline.added")}
          {added.map((s, i) => (
            <DamageGlyph key={`${s}-${i}`} type={s} size={11} />
          ))}
        </span>
      )}
      {ticks.length > 0 && (
        <ul className="m-0 flex list-none flex-wrap gap-1 p-0 text-[11px]" aria-label={t("results.timeline.ticks")} data-testid="tick-values">
          {ticks.map(([s, v]) => (
            <li key={s} className="inline-flex items-center gap-0.5 text-fg-2">
              <DamageGlyph type={s} size={11} />
              <span className="num-table">{t("results.timeline.tick", { value: f.damage(v) })}</span>
            </li>
          ))}
        </ul>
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
      className="h-[22rem] w-full cursor-grab overflow-x-auto overflow-y-hidden rounded-md border border-border bg-surface-1 select-none active:cursor-grabbing"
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
  const extraText = useExtraHitsText();
  const opt = (x: number | undefined, show: (v: number) => string) => (x === undefined ? t("results.na") : show(x));
  const mult = (v: number) => t("results.timeline.mult", { x: f.number(v, 3) });
  const statusText = (rec: { [key in StatusType]?: number }, show: (v: number) => string) =>
    statusEntries(rec)
      .map(([s, n]) => `${t(`damage.${s}.short`)} ${show(n)}`)
      .join(", ");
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
        { id: "critMult", header: t("results.timeline.critMult"), cell: (h) => opt(h.crit_mult, mult), numeric: true },
        { id: "armor", header: t("results.timeline.armor"), cell: (h) => opt(h.armor_eff, (v) => f.number(v, 1)), numeric: true },
        { id: "armorDr", header: t("results.timeline.armorDr"), cell: (h) => opt(h.armor_reduction, (v) => f.percent(v)), numeric: true },
        { id: "stance", header: t("results.timeline.stance"), cell: (h) => opt(h.stance_mult, mult), numeric: true },
        { id: "heavy", header: t("results.timeline.heavyCombo"), cell: (h) => opt(h.heavy_combo_mult, mult), numeric: true },
        { id: "extra", header: t("results.timeline.extraHits"), cell: (h) => extraText(h) },
        {
          id: "procs",
          header: t("results.timeline.col.procs"),
          cell: (h) => h.statuses_applied.map((s) => t(`damage.${s}.short`)).join(", "),
        },
        {
          id: "added",
          header: t("results.timeline.added"),
          cell: (h) => (h.statuses_added ?? []).map((s) => t(`damage.${s}.short`)).join(", "),
        },
        { id: "ticks", header: t("results.timeline.ticks"), cell: (h) => statusText(h.tick_values, (v) => f.damage(v)) },
        { id: "stacks", header: t("results.timeline.col.stacks"), cell: (h) => statusText(h.stacks, (v) => String(v)) },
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

function TimelineBody({ req, title, freshSeed }: { req: TimelineRequest; title: string; freshSeed: boolean }) {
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
        {req.seed !== undefined && (
          <span className="num-table text-xs text-fg-3" data-testid="timeline-seed">
            {freshSeed ? t("results.timeline.freshSeed", { seed: String(req.seed) }) : t("results.timeline.seed", { seed: String(req.seed) })}
          </span>
        )}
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

/** The timeline request (08 §8.9: run index default 0, sent only when not 0). */
export function timelineRequest(input: CalcInput, target: TimelineTarget, view: View, seed: number | undefined, run: number): TimelineRequest {
  return { input, attack: target, view, limit: TIMELINE_LIMIT, ...(seed !== undefined ? { seed } : {}), ...(run > 0 ? { run } : {}) };
}

export function HitTimelineDialog({ isOpen, onOpenChange, input, target, view, seed, freshSeed, runs, title }: HitTimelineDialogProps) {
  const t = useT();
  const [run, setRun] = useState(0);
  const maxRun = Math.max(0, runs - 1);
  const req = useMemo(() => timelineRequest(input, target, view, seed, Math.min(run, maxRun)), [input, target, view, seed, run, maxRun]);
  return (
    <Dialog title={t("results.timeline.title", { attack: title })} isOpen={isOpen} onOpenChange={onOpenChange} size="lg">
      <div className="flex flex-col gap-3">
        <NumberField
          className="max-w-48"
          label={t("results.timeline.run")}
          description={t("results.timeline.runHelp", { max: maxRun })}
          value={Math.min(run, maxRun)}
          minValue={0}
          maxValue={maxRun}
          step={1}
          onChange={(n) => setRun(Number.isNaN(n) ? 0 : Math.round(n))}
        />
        <TimelineBody req={req} title={title} freshSeed={freshSeed === true} />
      </div>
    </Dialog>
  );
}
