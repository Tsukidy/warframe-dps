// The results pane (frontend.md §3, §4 <ResultsPane>): baseline bar, headline cards with the MC strip, layer tabs
// (present layers only, explanations, focus mode) holding one card per attack and group (or the table), the charts of
// the headline attack, the weapon stats, and the assumptions, warnings and violations. EV and MC come from the shared
// calculator session (features/shell/useCalcSession.ts); the previous result stays visible, dimmed, while the next
// one loads (frontend.md §5). Registered with the shell by file name (features/registry.ts).
import { lazy, Suspense, useState } from "react";
import type { CalcReport, Message, TimelineTarget, View } from "../../api/generated";
import { ApiError } from "../../api/client";
import { drawSeed } from "../../api/seed";
import { useSchema, useWeaponDetail } from "../../api/queries";
import { useDynamicT, useServerMessage, useT } from "../../i18n/I18nProvider";
import { Button, EmptyState, Segmented, Skeleton, Tabs } from "../../design/primitives";
import { cx } from "../../design/primitives/cx";
import { useAppStore } from "../../state/store";
import { useCalcSession } from "../shell/useCalcSession";
import { AttackCard } from "./AttackCard";
import { AttackTable, type AttackRow } from "./AttackTable";
import { BaselineBar } from "./BaselineBar";
import { BreakdownChart, CritTierChart, DpsOverTimeChart, StatusUptimeChart } from "./charts";
import { ExplainHost, useNameResolver } from "./ExplainDrawer";
import { HeadlineCards } from "./HeadlineCards";
import { AssumptionsList, ViolationsList, WarningsList } from "./ReportLists";
import { WeaponStatsPanel } from "./WeaponStatsPanel";
import {
  badgeRoles,
  baselineView,
  clampAttack,
  detailOf,
  deviationOf,
  effectiveView,
  groupLabel,
  mcGroupViewOf,
  mcViewOf,
  presentViews,
  probes,
  reportWarnings,
  viewOf,
} from "./select";

const HitTimelineDialog = lazy(() => import("./HitTimelineDialog").then((m) => ({ default: m.HitTimelineDialog })));

/** `ui.panels` ids of the results pane. */
export const FOCUS_PANEL = "results.focus";
export const TABLE_PANEL = "results.table";

interface TimelineOpen {
  target: TimelineTarget;
  view: View;
  title: string;
  seed: number | undefined;
  /** No simulation result exists: the seed was drawn for the dialog. */
  freshSeed: boolean;
  runs: number;
}

/** The seed the timeline replays: the fixed `eval.seed`, else the last MC report's seed (API-1). */
export function timelineSeed(fixed: number | "auto", mcReport: CalcReport | undefined): number | undefined {
  if (typeof fixed === "number") return fixed;
  const units = [...(mcReport?.attacks ?? []), ...(mcReport?.groups ?? [])];
  return units.flatMap((a) => a.views).find((v) => v.mc)?.mc?.seed;
}

function ViewContent({
  report,
  mcReport,
  warnings,
  view,
  onTimeline,
}: {
  report: CalcReport;
  mcReport: CalcReport | undefined;
  warnings: readonly Message[];
  view: View;
  onTimeline: (o: Pick<TimelineOpen, "target" | "view" | "title">) => void;
}) {
  const t = useT();
  const dt = useDynamicT();
  const weaponKey = useAppStore((s) => s.doc.build.weapon);
  const weapon = useWeaponDetail(weaponKey).data;
  const selected = clampAttack(report, useAppStore((s) => s.ui.selectedAttack));
  const setUi = useAppStore((s) => s.setUi);
  const table = useAppStore((s) => s.ui.panels[TABLE_PANEL] === true);
  const baseline = useAppStore((s) => s.baseline?.report);
  const attacks = report.attacks.filter((a) => viewOf(a, view));
  const groups = report.groups.map((g, i) => ({ g, i })).filter(({ g }) => viewOf(g, view));
  if (attacks.length === 0 && groups.length === 0) return <EmptyState title={t("results.view.empty")} />;
  if (table) {
    const rows: AttackRow[] = [
      ...attacks.map((a) => {
        const idx = report.attacks.indexOf(a);
        return {
          id: `a-${a.key.slug}-${a.key.idx}`,
          name: a.name,
          ev: viewOf(a, view)!.ev,
          mc: mcViewOf(mcReport, a.key, view),
          selected: idx === selected,
          onSelect: () => setUi({ selectedAttack: idx }),
          onTimeline: () => onTimeline({ target: a.key, view, title: a.name }),
        };
      }),
      ...groups.map(({ g, i }) => ({
        id: `g-${i}`,
        name: groupLabel(report, g),
        ev: viewOf(g, view)!.ev,
        mc: mcGroupViewOf(mcReport, i, view),
        onTimeline: () => onTimeline({ target: { group: i }, view, title: groupLabel(report, g) }),
      })),
    ];
    return (
      <AttackTable rows={rows} layered={view === "layered"} label={t("results.table.label", { view: dt(`view.${view}.label`, undefined, view) })} />
    );
  }
  return (
    <div className="grid grid-cols-1 gap-2 2xl:grid-cols-2" data-testid="attack-cards">
      {attacks.map((a) => {
        const idx = report.attacks.indexOf(a);
        const ev = viewOf(a, view)!.ev;
        return (
          <AttackCard
            key={`${a.key.slug}-${a.key.idx}`}
            kind="attack"
            name={a.name}
            roles={badgeRoles(detailOf(weapon?.attacks, a.key))}
            view={view}
            ev={ev}
            mc={mcViewOf(mcReport, a.key, view)}
            probe={probes.view(a.key.slug, view, "dps_window")}
            selected={idx === selected}
            onSelect={() => setUi({ selectedAttack: idx })}
            onTimeline={() => onTimeline({ target: a.key, view, title: a.name })}
            deviation={deviationOf(warnings, [a.name, a.key.slug], view)}
            baseDps={baselineView(baseline, a.key, view)?.dps_window}
          />
        );
      })}
      {groups.map(({ g, i }) => (
        <AttackCard
          key={`group-${i}`}
          kind="group"
          combined={g.combined}
          name={groupLabel(report, g)}
          roles={[]}
          view={view}
          ev={viewOf(g, view)!.ev}
          mc={mcGroupViewOf(mcReport, i, view)}
          onTimeline={() => onTimeline({ target: { group: i }, view, title: groupLabel(report, g) })}
          deviation={deviationOf(warnings, [groupLabel(report, g), i], view)}
        />
      ))}
    </div>
  );
}

export function ResultsPane() {
  const t = useT();
  const dt = useDynamicT();
  const { ev: evQuery, mc: mcQuery, report, mcReport } = useCalcSession();
  const schema = useSchema().data;
  const doc = useAppStore((s) => s.doc);
  const ui = useAppStore((s) => s.ui);
  const setUi = useAppStore((s) => s.setUi);
  const togglePanel = useAppStore((s) => s.togglePanel);
  const baseline = useAppStore((s) => s.baseline);
  const resolve = useNameResolver();
  const msg = useServerMessage(resolve);
  const [timeline, setTimeline] = useState<TimelineOpen | null>(null);

  const view = effectiveView(report, ui.view);
  const idx = clampAttack(report, ui.selectedAttack);
  const attack = report?.attacks[idx];
  const focus = ui.panels[FOCUS_PANEL] === true;
  const table = ui.panels[TABLE_PANEL] === true;

  const error = evQuery.error;
  const errorBox = error ? (
    <div role="alert" className="rounded-lg border border-danger/60 bg-surface-1 p-3 text-sm text-danger" data-testid="results-error">
      {error instanceof ApiError ? msg(error.msg) : t("common.error.unknown")}
      {error instanceof ApiError &&
        error.issues.map((m, i) => (
          <div key={i} className="text-xs text-fg-2">
            {msg(m)}
          </div>
        ))}
    </div>
  ) : null;

  if (!report || !view || !attack) {
    return (
      <div className="flex flex-col gap-3">
        <BaselineBar report={report} attack={attack} view={view} />
        {errorBox}
        {!error && (evQuery.isFetching || evQuery.isPending) ? <Skeleton lines={6} /> : !error && <EmptyState icon="results" title={t("results.empty")} />}
      </div>
    );
  }

  const views = presentViews(report);
  const mcOff = !ui.autoMc;
  const mc = mcViewOf(mcReport, attack.key, view);
  const mcLayered = mcViewOf(mcReport, attack.key, "layered");
  const mcPending = mcQuery.isFetching;
  const ev = viewOf(attack, view)?.ev;
  const helpOf = (v: View) => dt(schema?.views.find((x) => x.view === v)?.help ?? `view.${v}.help`, undefined, "");
  const warnings = reportWarnings(report, mcReport);
  const openTimeline = (o: Pick<TimelineOpen, "target" | "view" | "title">) => {
    const known = timelineSeed(doc.scenario.eval.seed, mcReport);
    // No MC report yet (automatic simulation off, eval.seed "auto"): draw a fresh seed as the MC hook would (API-1).
    const seed = known ?? drawSeed();
    const runs = mcReport?.attacks.flatMap((a) => a.views).find((v) => v.mc)?.mc?.runs ?? doc.scenario.eval.mc_runs;
    setTimeline({ ...o, seed, freshSeed: known === undefined, runs });
  };

  return (
    <div className={cx("flex flex-col gap-3 transition-opacity", evQuery.isPlaceholderData && "opacity-60")} aria-busy={evQuery.isFetching}>
      <BaselineBar report={report} attack={attack} view={view} />
      {errorBox}
      {!focus && (
        <HeadlineCards
          attack={attack}
          view={view}
          mc={mc}
          mcLayered={mcLayered}
          baseline={baseline?.report}
          mcPending={mcPending}
          mcOff={mcOff}
        />
      )}
      <div className="flex flex-wrap items-center justify-end gap-2">
        <Segmented
          label={t("results.display")}
          options={[
            { value: "cards", label: t("results.display.cards") },
            { value: "table", label: t("results.display.table") },
          ]}
          value={table ? "table" : "cards"}
          onChange={(v) => togglePanel(TABLE_PANEL, v === "table")}
        />
        <Button size="sm" variant={focus ? "primary" : "secondary"} aria-pressed={focus} onPress={() => togglePanel(FOCUS_PANEL, !focus)}>
          {focus ? t("results.focus.exit") : t("results.focus.enter")}
        </Button>
      </div>
      <Tabs
        label={t("results.layers")}
        selected={view}
        onSelect={(v) => setUi({ view: v as View })}
        items={views.map((v) => ({
          id: v,
          label: dt(`view.${v}.label`, undefined, v),
          content: (
            <div className="flex flex-col gap-3">
              <p className="m-0 text-xs text-fg-3" data-testid="layer-help">
                {helpOf(v)}
              </p>
              <ViewContent report={report} mcReport={mcReport} warnings={warnings} view={v} onTimeline={openTimeline} />
            </div>
          ),
        }))}
      />
      {!focus && ev && (
        <>
          <h3 className="m-0 mt-2 text-sm font-semibold text-fg-1">{t("results.charts.title", { attack: attack.name })}</h3>
          <div className="grid grid-cols-1 gap-3 2xl:grid-cols-2">
            <DpsOverTimeChart ev={ev} mc={mc} binS={doc.scenario.eval.series_bin_s} />
            <BreakdownChart ev={ev} mc={mc} />
            <StatusUptimeChart ev={ev} mc={mc} binS={doc.scenario.eval.series_bin_s} />
            <CritTierChart ev={ev} mc={mc} />
          </div>
          <WeaponStatsPanel panel={report.weapon} />
          <ViolationsList violations={report.violations} />
          <WarningsList warnings={warnings} />
          <AssumptionsList rows={report.touched_rows} />
        </>
      )}
      {timeline && (
        <Suspense fallback={null}>
          <HitTimelineDialog
            isOpen
            onOpenChange={(o) => !o && setTimeline(null)}
            input={doc}
            target={timeline.target}
            view={timeline.view}
            seed={timeline.seed}
            freshSeed={timeline.freshSeed}
            runs={timeline.runs}
            title={timeline.title}
          />
        </Suspense>
      )}
      <ExplainHost scope="results" />
    </div>
  );
}
