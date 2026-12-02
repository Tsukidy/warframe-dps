// One card per attack and per group (frontend.md §4 <AttackCard>, parity rows 2, 4, 28): window, burst and sustained
// DPS, the parity columns (the time to kill, EV and MC, on the layered view), a sparkline of the EV series, role badges (heavy, slam, charged …), the EV-MC deviation
// badge, and "Timeline" (HitTimelineDialog). Selecting a card makes it the headline attack.
import { Button as AriaButton } from "react-aria-components";
import type { Message, View, ViewEv, ViewMc } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { Badge, Button, DeltaBadge } from "../../design/primitives";
import { cx, INTERACTIVE } from "../../design/primitives/cx";
import { ExplainButton } from "./ExplainDrawer";
import { ParityColumns, TtkColumns } from "./ParityColumns";
import type { BadgeRole } from "./select";

/** A small line of the EV series (decorative; the chart has the numbers). */
export function Sparkline({ series, className }: { series: readonly number[]; className?: string }) {
  if (series.length < 2) return null;
  const max = Math.max(...series, 1e-9);
  const w = 100;
  const h = 24;
  const pts = series.map((v, i) => `${((i / (series.length - 1)) * w).toFixed(2)},${(h - (v / max) * (h - 2) - 1).toFixed(2)}`);
  return (
    <svg viewBox={`0 0 ${w} ${h}`} preserveAspectRatio="none" className={cx("h-6 w-full", className)} aria-hidden focusable="false">
      <polyline points={pts.join(" ")} fill="none" stroke="var(--accent)" strokeWidth={1.2} vectorEffect="non-scaling-stroke" />
    </svg>
  );
}

export interface AttackCardProps {
  name: string;
  /** Attack card or group card. */
  kind: "attack" | "group";
  roles: readonly BadgeRole[];
  view: View;
  ev: ViewEv;
  mc: ViewMc | undefined;
  /** Window-DPS probe for Explain. */
  probe?: string;
  selected?: boolean;
  onSelect?: () => void;
  onTimeline: () => void;
  deviation?: Message;
  baseDps?: number;
  combined?: boolean;
}

export function AttackCard({ name, kind, roles, view, ev, mc, probe, selected, onSelect, onTimeline, deviation, baseDps, combined }: AttackCardProps) {
  const t = useT();
  const f = useFormat();
  const d = baseDps !== undefined && baseDps !== 0 ? (ev.dps_window - baseDps) / Math.abs(baseDps) : null;
  return (
    <article
      className={cx(
        "flex flex-col gap-2 rounded-lg border bg-surface-2 p-3",
        selected ? "border-accent" : "border-border",
      )}
      aria-label={name}
      data-testid="attack-card"
      data-kind={kind}
    >
      <header className="flex flex-wrap items-center gap-1.5">
        {onSelect ? (
          <AriaButton
            onPress={onSelect}
            aria-pressed={selected}
            className={cx("rounded text-left text-sm font-semibold text-fg-1 data-[hovered]:underline", INTERACTIVE)}
          >
            {name}
          </AriaButton>
        ) : (
          <h4 className="m-0 text-sm font-semibold text-fg-1">{name}</h4>
        )}
        {kind === "group" && <Badge tone="stat">{combined ? t("results.group.combined") : t("results.group.summed")}</Badge>}
        {roles.map((r) => (
          <Badge key={r} tone={r === "heavy" || r === "heavy_slam" ? "stat" : "neutral"}>
            {t(`results.role.${r}`)}
          </Badge>
        ))}
        {deviation && (
          <Badge tone="warning">
            <span data-testid="ev-mc-deviation">{t("results.deviation")}</span>
          </Badge>
        )}
      </header>
      <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1">
        <div className="flex items-baseline gap-1.5">
          <span className="num-card text-fg-1" data-testid="attack-dps">
            {f.damage(ev.dps_window)}
          </span>
          <span className="text-xs text-fg-3">{t("results.unit.dps")}</span>
          {d !== null && <DeltaBadge delta={d} />}
          {probe && <ExplainButton probe={probe} label={t("results.explain.windowOf", { attack: name })} />}
        </div>
        <span className="num-table text-xs text-fg-2">
          {t("results.card.burst", { value: ev.dps_burst !== undefined ? f.damage(ev.dps_burst) : t("results.na") })}
        </span>
        <span className="num-table text-xs text-fg-2">
          {t("results.card.sustained", { value: ev.dps_sustained !== undefined ? f.damage(ev.dps_sustained) : t("results.na") })}
        </span>
      </div>
      <Sparkline series={ev.series} />
      {view === "layered" ? <TtkColumns ev={ev.ttk} mc={mc?.ttk} /> : <ParityColumns parity={mc?.parity} layered={false} />}
      <div className="flex justify-end">
        <Button size="sm" variant="ghost" onPress={onTimeline} aria-label={t("results.timeline.openFor", { attack: name })}>
          {t("results.timeline.open")}
        </Button>
      </div>
    </article>
  );
}
