// Simulation panel (frontend.md §4 <SimulationPanel>, parity rows 24-26): the fight window (T-01: 1-60 s, advanced
// up to 600 s), the TTK horizon, the MC run count and seed (T-29: "auto" draws a fresh seed for every MC request,
// frontend.md §5 "Seed"; a fixed seed is stored in the share code), "re-roll" and the auto-MC switch.
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { Button, NumberField, Segmented, Slider, Toggle } from "../../design/primitives";
import { Icon } from "../../design/Icon";
import { useAppStore } from "../../state/store";
import { MAX_SEED } from "../../api/seed";
import { useCalcSession } from "../shell/useCalcSession";

/** `ui.panels` id of the long-window switch. */
export const LONG_WINDOW_PANEL = "sim.longWindow";
/** T-01 bounds (00 §6.1: 1-60 s, advanced 1-600 s). */
export const WINDOW_MAX = 60;
export const WINDOW_MAX_ADVANCED = 600;

/** The MC seed of the last MC report (any attack and view; every view of one request shares it). */
function useLastSeed(): { seed: number; runs: number } | undefined {
  const { mcReport } = useCalcSession();
  for (const a of mcReport?.attacks ?? []) {
    for (const v of a.views) if (v.mc) return { seed: v.mc.seed, runs: v.mc.runs };
  }
  return undefined;
}

export function SimulationPanel() {
  const t = useT();
  const f = useFormat();
  const ev = useAppStore((s) => s.doc.scenario.eval);
  const setEval = useAppStore((s) => s.setEval);
  const autoMc = useAppStore((s) => s.ui.autoMc);
  const setUi = useAppStore((s) => s.setUi);
  const reroll = useAppStore((s) => s.reroll);
  const longPanel = useAppStore((s) => s.ui.panels[LONG_WINDOW_PANEL] === true);
  const togglePanel = useAppStore((s) => s.togglePanel);
  const last = useLastSeed();
  const long = longPanel || ev.window_s > WINDOW_MAX;
  const max = long ? WINDOW_MAX_ADVANCED : WINDOW_MAX;
  const auto = ev.seed === "auto";
  const setWindow = (n: number) => {
    if (!Number.isNaN(n)) setEval({ window_s: Math.min(max, Math.max(1, n)) });
  };
  return (
    <div className="flex flex-col gap-3" data-testid="simulation-panel">
      <Slider label={t("target.sim.window")} minValue={1} maxValue={max} step={1} value={Math.min(ev.window_s, max)} onChange={setWindow} />
      <NumberField
        label={t("target.sim.windowField")}
        unit={t("common.unit.seconds")}
        value={ev.window_s}
        minValue={1}
        maxValue={max}
        step={1}
        onChange={setWindow}
      />
      <Toggle
        label={t("target.sim.longWindow", { max: WINDOW_MAX_ADVANCED })}
        isSelected={long}
        isDisabled={ev.window_s > WINDOW_MAX}
        onChange={(v) => togglePanel(LONG_WINDOW_PANEL, v)}
      />
      <NumberField
        label={t("target.sim.horizon")}
        description={t("target.sim.horizon.help")}
        unit={t("common.unit.seconds")}
        value={ev.ttk_horizon_s}
        minValue={1}
        maxValue={3600}
        step={1}
        onChange={(n) => !Number.isNaN(n) && setEval({ ttk_horizon_s: n })}
      />
      <NumberField
        label={t("target.sim.runs")}
        value={ev.mc_runs}
        minValue={1}
        maxValue={100000}
        step={1}
        onChange={(n) => !Number.isNaN(n) && setEval({ mc_runs: Math.round(n) })}
      />
      <div className="flex flex-col gap-1">
        <span className="text-xs text-fg-2" aria-hidden>
          {t("target.sim.seed")}
        </span>
        <Segmented
          label={t("target.sim.seed")}
          options={[
            { value: "auto", label: t("target.sim.seed.auto") },
            { value: "fixed", label: t("target.sim.seed.fixed") },
          ]}
          value={auto ? "auto" : "fixed"}
          onChange={(v) => setEval({ seed: v === "auto" ? "auto" : (last?.seed ?? 0) })}
        />
        <span className="text-xs text-fg-3">{auto ? t("target.sim.seed.autoHelp") : t("target.sim.seed.fixedHelp")}</span>
      </div>
      {!auto && typeof ev.seed === "number" && (
        <NumberField
          label={t("target.sim.seedValue")}
          value={ev.seed}
          minValue={0}
          maxValue={MAX_SEED}
          step={1}
          formatOptions={{ useGrouping: false, maximumFractionDigits: 0 }}
          onChange={(n) => !Number.isNaN(n) && setEval({ seed: Math.round(n) })}
        />
      )}
      <div className="flex flex-wrap items-center gap-2">
        <Button size="sm" onPress={reroll} isDisabled={!auto || !autoMc}>
          <Icon name="redo" size={14} />
          {t("target.sim.reroll")}
        </Button>
        {last && (
          <span className="num-table text-xs text-fg-3" data-testid="mc-seed">
            {t("target.sim.lastRun", { seed: String(last.seed), runs: f.number(last.runs, 0) })}
          </span>
        )}
      </div>
      <Toggle label={t("target.sim.autoMc")} isSelected={autoMc} onChange={(v) => setUi({ autoMc: v })} />
    </div>
  );
}
