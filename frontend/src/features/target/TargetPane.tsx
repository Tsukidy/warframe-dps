// The target pane (frontend.md §3, §4 <TargetPane>): enemy picker and panel, schema-driven options and buffs,
// conditions, custom stats and combine-attacks dialogs, and the simulation settings. Registered with the shell by
// file name (features/registry.ts).
import { useState, type ReactNode } from "react";
import { useT } from "../../i18n/I18nProvider";
import { Button, Card, Skeleton } from "../../design/primitives";
import { useCalcSession } from "../shell/useCalcSession";
import { ExplainHost } from "../results/ExplainDrawer";
import { EnemyPicker } from "./EnemyPicker";
import { EnemyPanel } from "./EnemyPanel";
import { OptionsPanel } from "./OptionsPanel";
import { BuffsPanel } from "./BuffsPanel";
import { ConditionsControl } from "./ConditionsControl";
import { CustomStatsDialog, useCustomCount } from "./CustomStatsDialog";
import { CombineAttacksDialog } from "./CombineAttacksDialog";
import { SimulationPanel } from "./SimulationPanel";
import { useTargetData } from "./useTargetData";

function Section({ title, children, testId }: { title: string; children: ReactNode; testId?: string }) {
  return (
    <Card title={title} level={3} className="bg-surface-1">
      <div data-testid={testId}>{children}</div>
    </Card>
  );
}

export function TargetPane() {
  const t = useT();
  const { schema, catalog, weapon, enemy, context } = useTargetData();
  const { report } = useCalcSession();
  const [dialog, setDialog] = useState<"custom" | "combine" | null>(null);
  const customCount = useCustomCount(schema?.custom_stats ?? []);
  const combinable = (weapon?.groups ?? []).some((g) => g.combinable);
  if (!schema || !catalog) return <Skeleton lines={6} />;
  return (
    <div className="flex flex-col gap-3">
      <p className="m-0 text-xs text-fg-3">{t("target.pane.intro")}</p>
      <Section title={t("target.section.enemy")} testId="enemy-section">
        <div className="flex flex-col gap-3">
          <EnemyPicker catalog={catalog} />
          <EnemyPanel detail={enemy} panel={report?.enemy} />
        </div>
      </Section>
      <Section title={t("target.section.options")}>
        <OptionsPanel toggles={schema.toggles} plans={schema.melee_plans} context={context} weapon={weapon} />
      </Section>
      <Section title={t("target.section.buffs")}>
        <BuffsPanel buffs={schema.buffs} />
      </Section>
      <Section title={t("target.section.conditions")}>
        <ConditionsControl schema={schema.conditions} conditions={report?.conditions ?? []} />
      </Section>
      <div className="flex flex-wrap gap-2">
        <Button onPress={() => setDialog("custom")}>
          {customCount > 0 ? t("target.custom.openCount", { n: customCount }) : t("target.custom.open")}
        </Button>
        <Button onPress={() => setDialog("combine")} isDisabled={!combinable}>
          {t("target.combine.open")}
        </Button>
      </div>
      <Section title={t("target.section.simulation")}>
        <SimulationPanel />
      </Section>
      <CustomStatsDialog stats={schema.custom_stats} isOpen={dialog === "custom"} onOpenChange={(o) => setDialog(o ? "custom" : null)} />
      <CombineAttacksDialog weapon={weapon} isOpen={dialog === "combine"} onOpenChange={(o) => setDialog(o ? "combine" : null)} />
      <ExplainHost scope="target" />
    </div>
  );
}
