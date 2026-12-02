// Headline cards (frontend.md §3, §4 <HeadlineCards>, §10 "hierarchy"): window DPS (EV, 08 E-8.13) in large tabular
// figures with the MC range strip under it, burst and sustained DPS (08 E-8.14; absent for gauge-gated attacks), and
// TTK from the layered view (EV 08 E-8.21 with its band; MC kill probability, 08 E-8.20), each with Δ against the
// pinned baseline.
import type { ReactNode } from "react";
import type { AttackReport, CalcReport, View, ViewEv, ViewMc } from "../../api/generated";
import { useDynamicT, useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { DeltaBadge } from "../../design/primitives";
import { baselineView, delta, probes, viewOf } from "./select";
import { ExplainButton } from "./ExplainDrawer";
import { McRangeStrip } from "./McRangeStrip";

export interface HeadlineCardsProps {
  attack: AttackReport;
  view: View;
  mc: ViewMc | undefined;
  /** MC of the layered view (TTK distribution). */
  mcLayered: ViewMc | undefined;
  baseline: CalcReport | null | undefined;
  mcPending: boolean;
  mcOff: boolean;
}

function Metric({
  label,
  value,
  probe,
  d,
  lowerIsBetter,
  testId,
  children,
}: {
  label: string;
  value: string;
  probe?: string;
  d: number | null;
  lowerIsBetter?: boolean;
  testId: string;
  children?: ReactNode;
}) {
  return (
    <div className="flex min-w-0 flex-col gap-0.5 rounded-lg border border-border bg-surface-2 p-3" data-testid={testId}>
      <div className="flex items-center justify-between gap-1">
        <span className="text-xs text-fg-2">{label}</span>
        {probe && <ExplainButton probe={probe} label={label} />}
      </div>
      <div className="flex items-baseline gap-2">
        <span className="num-card text-fg-1" data-testid={`${testId}-value`}>
          {value}
        </span>
        {d !== null && <DeltaBadge delta={d} lowerIsBetter={lowerIsBetter} />}
      </div>
      {children}
    </div>
  );
}

/** The TTK text of the EV layered view: seconds, "beyond the horizon" or "never". */
function useTtkText(ev: ViewEv | undefined): string {
  const t = useT();
  const f = useFormat();
  const ttk = ev?.ttk;
  if (!ttk) return t("results.na");
  if (ttk.band === "never" || ttk.seconds === null) return t("results.ttk.never");
  return ttk.band === "extrapolated" ? t("results.ttk.extrapolated", { s: f.seconds(ttk.seconds) }) : f.seconds(ttk.seconds);
}

export function HeadlineCards({ attack, view, mc, mcLayered, baseline, mcPending, mcOff }: HeadlineCardsProps) {
  const t = useT();
  const dt = useDynamicT();
  const f = useFormat();
  const ev = viewOf(attack, view)?.ev;
  const layered = viewOf(attack, "layered")?.ev;
  const base = baselineView(baseline, attack.key, view);
  const baseLayered = baselineView(baseline, attack.key, "layered");
  const ttkText = useTtkText(layered);
  if (!ev) return null;
  const slug = attack.key.slug;
  const viewLabel = dt(`view.${view}.label`, undefined, view);
  return (
    <div className="flex flex-col gap-3" data-testid="headline">
      <div className="rounded-lg border border-border bg-surface-2 p-4">
        <div className="flex items-center justify-between gap-2">
          <span className="text-sm text-fg-2">{t("results.headline.window", { attack: attack.name, view: viewLabel })}</span>
          <ExplainButton probe={probes.view(slug, view, "dps_window")} label={t("results.metric.window")} />
        </div>
        <div className="flex flex-wrap items-baseline gap-3">
          <span className="num-headline text-accent" data-testid="headline-dps">
            {f.damage(ev.dps_window)}
          </span>
          <span className="text-sm text-fg-3">{t("results.unit.dps")}</span>
          {base && delta(ev.dps_window, base.dps_window) !== null && (
            <DeltaBadge delta={delta(ev.dps_window, base.dps_window) as number} />
          )}
        </div>
        <div className="mt-2">
          <McRangeStrip summary={mc?.dps_window} runs={mc?.runs} seed={mc?.seed} pending={mcPending} off={mcOff} />
        </div>
      </div>
      <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
        <Metric
          label={t("results.metric.burst")}
          value={ev.dps_burst !== undefined ? f.damage(ev.dps_burst) : t("results.na")}
          probe={ev.dps_burst !== undefined ? probes.view(slug, view, "dps_burst") : undefined}
          d={delta(ev.dps_burst, base?.dps_burst)}
          testId="headline-burst"
        />
        <Metric
          label={t("results.metric.sustained")}
          value={ev.dps_sustained !== undefined ? f.damage(ev.dps_sustained) : t("results.na")}
          probe={ev.dps_sustained !== undefined ? probes.view(slug, view, "dps_sustained") : undefined}
          d={delta(ev.dps_sustained, base?.dps_sustained)}
          testId="headline-sustained"
        />
        <Metric
          label={t("results.metric.ttk")}
          value={ttkText}
          probe={layered?.ttk ? probes.view(slug, "layered", "ttk") : undefined}
          d={delta(layered?.ttk?.seconds, baseLayered?.ttk?.seconds)}
          lowerIsBetter
          testId="headline-ttk"
        >
          {mcLayered?.ttk && (
            <span className="text-xs text-fg-3">
              {t("results.ttk.killProbability", { p: f.percent(mcLayered.ttk.kill_probability) })}
            </span>
          )}
          {layered?.ttk?.shots_to_kill !== undefined && (
            <span className="text-xs text-fg-3">{t("results.ttk.shots", { n: f.number(layered.ttk.shots_to_kill, 1) })}</span>
          )}
        </Metric>
      </div>
      {ev.per_use !== undefined && (
        <p className="m-0 text-xs text-fg-3">{t("results.gaugeGated", { damage: f.damage(ev.per_use) })}</p>
      )}
    </div>
  );
}
