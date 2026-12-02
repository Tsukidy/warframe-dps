// The MC distribution under the headline (frontend.md §7 "deterministic headline", parity rows 25-26): a thin strip
// from min to max with the p5-p95 band and the median, the 95 % CI of the mean, the run count and seed; the tooltip
// gives "Min / Median / Mean / Max". The headline itself stays the EV value, so it does not jitter.
import { Button as AriaButton } from "react-aria-components";
import type { Summary } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { Tooltip } from "../../design/primitives";
import { cx, INTERACTIVE } from "../../design/primitives/cx";

export interface McRangeStripProps {
  summary: Summary | undefined;
  runs?: number;
  seed?: number;
  /** A newer request is running (the strip shows its previous value dimmed). */
  pending?: boolean;
  /** Auto-MC is switched off. */
  off?: boolean;
}

/** Position of `x` on the strip from `lo` to `hi`, in percent. */
export function stripPos(x: number, lo: number, hi: number): number {
  if (!(hi > lo)) return 50;
  return Math.min(100, Math.max(0, ((x - lo) / (hi - lo)) * 100));
}

export function McRangeStrip({ summary, runs, seed, pending, off }: McRangeStripProps) {
  const t = useT();
  const f = useFormat();
  if (off) return <p className="m-0 text-xs text-fg-3">{t("results.mc.off")}</p>;
  if (!summary) return <p className="m-0 text-xs text-fg-3">{pending ? t("results.mc.running") : t("results.mc.none")}</p>;
  const s = summary;
  const lo = s.min;
  const hi = s.max;
  const tip = t("results.mc.tooltip", {
    min: f.damage(s.min),
    median: f.damage(s.median),
    mean: f.damage(s.mean),
    max: f.damage(s.max),
  });
  return (
    <div className={cx("flex flex-col gap-1", pending && "opacity-60")} data-testid="mc-strip" aria-busy={pending}>
      <Tooltip content={<span data-testid="mc-tooltip">{tip}</span>} delay={200}>
        <AriaButton aria-label={tip} className={cx("block w-full cursor-default rounded py-1", INTERACTIVE)}>
          <span className="relative block h-2 w-full rounded-full bg-surface-3" aria-hidden>
            <span
              className="absolute top-0 h-2 rounded-full bg-stat/50"
              style={{ left: `${stripPos(s.p5, lo, hi)}%`, width: `${stripPos(s.p95, lo, hi) - stripPos(s.p5, lo, hi)}%` }}
            />
            <span className="absolute -top-0.5 h-3 w-0.5 bg-stat" style={{ left: `${stripPos(s.median, lo, hi)}%` }} />
          </span>
        </AriaButton>
      </Tooltip>
      <div className="num-table flex flex-wrap gap-x-3 gap-y-0.5 text-xs text-fg-2">
        <span>{t("results.mc.median", { value: f.damage(s.median) })}</span>
        <span>{t("results.mc.range", { lo: f.damage(s.p5), hi: f.damage(s.p95) })}</span>
        {s.ci95 && <span>{t("results.mc.ci", { lo: f.damage(s.ci95[0]), hi: f.damage(s.ci95[1]) })}</span>}
        <span>{t("results.mc.minmax", { min: f.damage(s.min), max: f.damage(s.max) })}</span>
        {runs !== undefined && (
          <span className="text-fg-3">
            {seed !== undefined ? t("results.mc.runsSeed", { runs: f.number(runs, 0), seed: String(seed) }) : t("results.mc.runs", { runs: f.number(runs, 0) })}
          </span>
        )}
      </div>
    </div>
  );
}
