// Chart or table (frontend.md §11 "every chart has a show as table toggle"): a titled figure whose mode lives in the
// store's `ui.chartModes[id]`, so it survives re-renders and is shared by every attack.
import type { ReactNode } from "react";
import { useId } from "react";
import { useT } from "../../i18n/I18nProvider";
import { Button } from "../../design/primitives";
import { useAppStore } from "../../state/store";

export function ChartTableToggle({
  id,
  title,
  chart,
  table,
  empty,
}: {
  id: string;
  title: string;
  chart: () => ReactNode;
  table: () => ReactNode;
  /** Shown instead of both when there is no data. */
  empty?: string;
}) {
  const t = useT();
  const headingId = useId();
  const mode = useAppStore((s) => s.ui.chartModes[id] ?? "chart");
  const setMode = useAppStore((s) => s.setChartMode);
  return (
    <section aria-labelledby={headingId} className="flex flex-col gap-2 rounded-lg border border-border bg-surface-2 p-3" data-chart={id}>
      <div className="flex items-center justify-between gap-2">
        <h4 id={headingId} className="m-0 text-sm font-semibold text-fg-1">
          {title}
        </h4>
        {empty === undefined && (
          <Button size="sm" variant="ghost" onPress={() => setMode(id, mode === "chart" ? "table" : "chart")}>
            {mode === "chart" ? t("common.showTable") : t("common.showChart")}
          </Button>
        )}
      </div>
      {empty !== undefined ? (
        <p className="m-0 text-sm text-fg-3">{empty}</p>
      ) : mode === "chart" ? (
        <div role="img" aria-label={t("results.chart.label", { title })} className="h-48 w-full">
          {chart()}
        </div>
      ) : (
        <div className="max-h-72 overflow-auto">{table()}</div>
      )}
    </section>
  );
}
