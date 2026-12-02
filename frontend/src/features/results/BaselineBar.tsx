// Baseline bar (frontend.md §4 <BaselineBar>, §5 "Baseline", §7): shown while a baseline is pinned; the baseline's
// window DPS for the headline attack and view, Δ of the current build, re-pin and clear. Every headline number and
// attack card shows its own Δ against the same baseline.
import type { AttackReport, CalcReport, View } from "../../api/generated";
import { useIntl } from "react-intl";
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { Button, DeltaBadge } from "../../design/primitives";
import { Icon } from "../../design/Icon";
import { useAppStore } from "../../state/store";
import { baselineView, delta, viewOf } from "./select";

export function BaselineBar({ report, attack, view }: { report: CalcReport | undefined; attack: AttackReport | undefined; view: View | undefined }) {
  const t = useT();
  const f = useFormat();
  const intl = useIntl();
  const baseline = useAppStore((s) => s.baseline);
  const pin = useAppStore((s) => s.pinBaseline);
  const clear = useAppStore((s) => s.clearBaseline);
  if (!baseline) return null;
  const base = baselineView(baseline.report, attack?.key, view);
  const cur = viewOf(attack, view)?.ev;
  const d = delta(cur?.dps_window, base?.dps_window);
  const time = intl.formatTime(new Date(baseline.pinnedAt), { hour: "2-digit", minute: "2-digit", second: "2-digit" });
  return (
    <div
      role="status"
      className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-lg border border-accent/60 bg-surface-1 px-3 py-2 text-sm"
      data-testid="baseline-bar"
    >
      <Icon name="pin" size={14} className="text-accent" />
      <span className="text-fg-2">{t("results.baseline.pinned", { time })}</span>
      {base ? (
        <span className="num-table text-fg-1">{t("results.baseline.window", { dps: f.damage(base.dps_window) })}</span>
      ) : (
        <span className="text-fg-3">{t("results.baseline.noResult")}</span>
      )}
      {d !== null && <DeltaBadge delta={d} />}
      <span className="ml-auto flex gap-1">
        <Button size="sm" variant="ghost" isDisabled={!report} onPress={() => pin(report ?? null)}>
          {t("results.baseline.repin")}
        </Button>
        <Button size="sm" variant="ghost" onPress={clear}>
          {t("results.baseline.clear")}
        </Button>
      </span>
    </div>
  );
}
