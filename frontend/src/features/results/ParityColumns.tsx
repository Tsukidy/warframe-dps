// The inspiration's per-attack columns (frontend.md §6 rows 25, 26, 28; 08 E-8.22): queue DPS (one random queue per
// run, with the min-max over the runs), average damage per bullet (direct, status, total), median per bullet and the
// TTK of the parity passes: pass L0 median for the Health, Shield and Overguard rows, pass L median for the Armor row
// (D-802); null = not killed. MC with `want.parity` fills them; the layered view has none.
import type { ParityOut } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";

export type ParityKey = "queue" | "avgDirect" | "avgStatus" | "avgTotal" | "median" | "ttk";
export const PARITY_KEYS: readonly ParityKey[] = ["queue", "avgDirect", "avgStatus", "avgTotal", "median", "ttk"];

/** The display value of one parity column ("–" when absent). */
export function useParityCell() {
  const t = useT();
  const f = useFormat();
  return (p: ParityOut | undefined, k: ParityKey): string => {
    if (!p) return t("results.na");
    switch (k) {
      case "queue":
        return f.damage(p.queue_dps);
      case "avgDirect":
        return f.damage(p.avg_direct);
      case "avgStatus":
        return f.damage(p.avg_status);
      case "avgTotal":
        return f.damage(p.avg_total);
      case "median":
        return f.damage(p.median_total);
      case "ttk":
        if (p.ttk === undefined) return t("results.na");
        return p.ttk === null ? t("results.ttk.notKilled") : f.seconds(p.ttk);
    }
  };
}

export function ParityColumns({ parity, layered }: { parity: ParityOut | undefined; layered: boolean }) {
  const t = useT();
  const f = useFormat();
  const cell = useParityCell();
  if (layered) return <p className="m-0 text-xs text-fg-3">{t("results.parity.layered")}</p>;
  if (!parity) return <p className="m-0 text-xs text-fg-3">{t("results.parity.needsMc")}</p>;
  return (
    <div className="flex flex-col gap-1" data-testid="parity">
      <dl className="m-0 grid grid-cols-2 gap-x-3 gap-y-0.5 text-xs sm:grid-cols-3">
        {PARITY_KEYS.map((k) => (
          <div key={k} className="flex items-baseline justify-between gap-2" data-parity={k}>
            <dt className="text-fg-2">{t(`results.parity.${k}`)}</dt>
            <dd className="num-table m-0 text-fg-1">{cell(parity, k)}</dd>
          </div>
        ))}
      </dl>
      <p className="m-0 text-xs text-fg-3" data-parity="queueRange">
        {t("results.parity.queueRange", { min: f.damage(parity.queue_dps_min), max: f.damage(parity.queue_dps_max) })}
      </p>
    </div>
  );
}
