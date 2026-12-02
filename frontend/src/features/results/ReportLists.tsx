// The report's honesty lists (frontend.md §4, §7 "honest data"):
// - AssumptionsList: the discrepancy-register rows (D-xxx) the scenario touched (`CalcReport.touched_rows`,
//   engine.md §10);
// - WarningsList: server warnings (unmodelled, draft, UNVERIFIED, EV-MC deviation …; engine.md §15), rendered from
//   their message keys;
// - ViolationsList: spec 09 rule violations with severity and the slots involved (09 §1.5: they never block the
//   calculation; the loadout highlights the slots).
import type { Message, Violation } from "../../api/generated";
import { useServerMessage, useT } from "../../i18n/I18nProvider";
import { Badge, Chip, type BadgeTone } from "../../design/primitives";
import { Icon } from "../../design/Icon";
import { useNameResolver } from "./ExplainDrawer";

export function AssumptionsList({ rows }: { rows: readonly string[] }) {
  const t = useT();
  return (
    <section className="flex flex-col gap-2 rounded-lg border border-border bg-surface-2 p-3" data-testid="assumptions">
      <h4 className="m-0 text-sm font-semibold text-fg-1">{t("results.assumptions.title")}</h4>
      {rows.length === 0 ? (
        <p className="m-0 text-sm text-fg-3">{t("results.assumptions.none")}</p>
      ) : (
        <>
          <p className="m-0 text-xs text-fg-3">{t("results.assumptions.intro")}</p>
          <ul className="m-0 flex list-none flex-wrap gap-1 p-0">
            {[...rows].sort().map((r) => (
              <li key={r}>
                <Chip>{r}</Chip>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
}

const SEVERITY_TONE: Record<NonNullable<Message["severity"]>, BadgeTone> = { info: "stat", warning: "warning", error: "danger" };

export function WarningsList({ warnings }: { warnings: readonly Message[] }) {
  const t = useT();
  const resolve = useNameResolver();
  const msg = useServerMessage(resolve);
  return (
    <section className="flex flex-col gap-2 rounded-lg border border-border bg-surface-2 p-3" data-testid="warnings">
      <h4 className="m-0 text-sm font-semibold text-fg-1">{t("results.warnings.title")}</h4>
      {warnings.length === 0 ? (
        <p className="m-0 text-sm text-fg-3">{t("results.warnings.none")}</p>
      ) : (
        <ul className="m-0 flex list-none flex-col gap-1 p-0">
          {warnings.map((w, i) => (
            <li key={`${w.key}-${i}`} className="flex items-start gap-2 text-sm" data-key={w.key}>
              <Icon name="warning" size={14} className="mt-0.5 shrink-0 text-warning" />
              <span className="text-fg-1">{msg(w)}</span>
              {w.severity && <Badge tone={SEVERITY_TONE[w.severity]}>{t(`results.severity.${w.severity}`)}</Badge>}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

const RULE_TONE: Record<Violation["severity"], BadgeTone> = { illegal: "danger", illegal_unverified: "warning", warning: "warning" };

export function ViolationsList({ violations }: { violations: readonly Violation[] }) {
  const t = useT();
  const resolve = useNameResolver();
  const msg = useServerMessage(resolve);
  if (violations.length === 0) return null;
  return (
    <section className="flex flex-col gap-2 rounded-lg border border-danger/50 bg-surface-2 p-3" data-testid="violations">
      <h4 className="m-0 text-sm font-semibold text-fg-1">{t("results.violations.title")}</h4>
      <ul className="m-0 flex list-none flex-col gap-2 p-0">
        {violations.map((v, i) => (
          <li key={`${v.key}-${i}`} className="flex flex-col gap-1 text-sm" data-key={v.key}>
            <div className="flex items-start gap-2">
              <Badge tone={RULE_TONE[v.severity]}>{t(`results.violations.severity.${v.severity}`)}</Badge>
              <span className="text-fg-1">{msg({ key: v.key, args: v.args })}</span>
            </div>
            {v.slots.length > 0 && (
              <div className="flex flex-wrap gap-1">
                {v.slots.map((s) => (
                  <Chip key={s}>{t("results.violations.slot", { slot: s })}</Chip>
                ))}
              </div>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
