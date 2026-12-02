// Options panel (frontend.md §4 <OptionsPanel>, parity row 20 with its option table): renders
// `ScenarioSchema.toggles` grouped by `group`, through the generic schema control for bool / number / percent /
// select / optional-number toggles (AD-17) and a component of its own for the `custom` ones this pane owns.
//
// Not rendered here (another component owns the value): buff toggles (`buffs`, BuffsPanel), conditions (T-02,
// ConditionsControl), the evaluation group (T-01, T-29, SimulationPanel; T-22, CombineAttacksDialog), the enemy
// (T-23, EnemyPicker/EnemyPanel), unique DR (T-28, EnemyPanel), custom stats (T-26, CustomStatsDialog), the build
// group (T-24, T-25, T-35: the loadout) and optimizer-request fields (`opt.`, T-36; T03b-R5).
import type { ReactNode } from "react";
import type { MeleePlanSchema, ToggleSchema, WeaponDetail } from "../../api/generated";
import { SchemaControl } from "../../schema/SchemaControl";
import { isGenericField, isVisible, type VisibilityContext } from "../../schema/visibility";
import { useDynamicT, useT } from "../../i18n/I18nProvider";
import { Badge, Toggle } from "../../design/primitives";
import { useAppStore } from "../../state/store";
import { useCalcSession } from "../shell/useCalcSession";
import { clampAttack, detailOf, isExplicitHeavy } from "../results/select";
import { ADVANCED_PANEL } from "./useTargetData";
import {
  CoStatusCountControl,
  ExternalStatusesControl,
  MeleePlanControl,
  OptionalSelectControl,
  PelletHitControl,
  StrengthModeControl,
  ZoomControl,
} from "./customControls";

/** Groups rendered elsewhere. */
const OTHER_GROUPS = new Set(["buffs", "conditions", "evaluation", "enemy", "build", "optimizer", "custom"]);
/** Toggle ids rendered elsewhere although their group is shown here. */
const OTHER_IDS = new Set(["T-28"]);
/** Group order; unknown groups follow in schema order. */
const GROUP_ORDER = ["target", "weapon", "melee", "ability"];

/** Whether the options panel renders this toggle (before visibility). */
export function isOptionsToggle(t: ToggleSchema): boolean {
  if (OTHER_GROUPS.has(t.group) || OTHER_IDS.has(t.id)) return false;
  if (t.field === "buffs" || t.field.startsWith("buffs.") || t.field.startsWith("opt.") || t.field.startsWith("build.")) {
    return false;
  }
  return true;
}

/** The toggles of the panel grouped in display order. */
export function groupToggles(toggles: readonly ToggleSchema[], ctx: VisibilityContext): [string, ToggleSchema[]][] {
  const groups = new Map<string, ToggleSchema[]>();
  for (const t of toggles) {
    if (!isOptionsToggle(t) || !isVisible(t.visible_if, t.advanced, ctx)) continue;
    const list = groups.get(t.group) ?? [];
    list.push(t);
    groups.set(t.group, list);
  }
  const rank = (g: string) => {
    const i = GROUP_ORDER.indexOf(g);
    return i < 0 ? GROUP_ORDER.length : i;
  };
  return [...groups.entries()].sort((a, b) => rank(a[0]) - rank(b[0]));
}

/**
 * T-09 heavy attack: on an explicit heavy attack (row 4) the attack is always heavy, which the note says; the control
 * stays, because T-09's start multiplier sets the start combo c(0) of every heavy attack, explicit ones included
 * (07 E-7.31: c(0) = max(IC, k_tier·(M_start − 1)) while T-09 is on).
 */
function HeavyControl({ toggle, weapon }: { toggle: ToggleSchema; weapon: WeaponDetail | undefined }) {
  const t = useT();
  const { report } = useCalcSession();
  const selected = useAppStore((s) => s.ui.selectedAttack);
  const idx = clampAttack(report, selected);
  const key = report?.attacks[idx]?.key;
  const attack = key ? detailOf(weapon?.attacks, key) : weapon?.attacks[idx];
  return (
    <div className="flex flex-col gap-1" data-toggle={toggle.id}>
      {isExplicitHeavy(attack) && (
        <div className="flex flex-col gap-0.5" data-testid="always-heavy">
          <Badge tone="stat" className="self-start">
            {t("target.options.heavy.always")}
          </Badge>
          <span className="text-xs text-fg-3">{t("target.options.heavy.alwaysHelp", { attack: attack?.name ?? "" })}</span>
        </div>
      )}
      <SchemaControl toggle={toggle} />
    </div>
  );
}

function renderToggle(t: ToggleSchema, weapon: WeaponDetail | undefined, plans: readonly MeleePlanSchema[]): ReactNode {
  if (t.control.kind === "custom") {
    switch (t.id) {
      case "T-05":
        return <CoStatusCountControl toggle={t} />;
      case "T-30":
        return <MeleePlanControl toggle={t} plans={plans} />;
      case "T-33":
        return <StrengthModeControl toggle={t} />;
      case "T-38":
        return <ZoomControl toggle={t} weapon={weapon} />;
      case "T-41":
        return <PelletHitControl toggle={t} weapon={weapon} />;
      case "T-43":
        return <ExternalStatusesControl toggle={t} />;
      default:
        return null;
    }
  }
  if (t.id === "T-09") return <HeavyControl toggle={t} weapon={weapon} />;
  if (t.control.kind === "select" && t.default === null && (t.control.options?.length ?? 0) > 0) {
    return <OptionalSelectControl toggle={t} />;
  }
  if (!isGenericField(t)) return null;
  return (
    <div data-toggle={t.id}>
      <SchemaControl toggle={t} />
    </div>
  );
}

export interface OptionsPanelProps {
  toggles: readonly ToggleSchema[];
  plans: readonly MeleePlanSchema[];
  context: VisibilityContext;
  weapon: WeaponDetail | undefined;
}

export function OptionsPanel({ toggles, plans, context, weapon }: OptionsPanelProps) {
  const t = useT();
  const dt = useDynamicT();
  const advanced = useAppStore((s) => s.ui.panels[ADVANCED_PANEL] === true);
  const togglePanel = useAppStore((s) => s.togglePanel);
  const groups = groupToggles(toggles, context);
  return (
    <div className="flex flex-col gap-4" data-testid="options-panel">
      {groups.map(([g, list]) => (
        <section key={g} className="flex flex-col gap-3">
          <h4 className="m-0 text-[11px] font-semibold tracking-wide text-fg-3 uppercase">
            {dt(`target.options.group.${g}`, undefined, g)}
          </h4>
          {list.map((x) => (
            <div key={x.id}>{renderToggle(x, weapon, plans)}</div>
          ))}
        </section>
      ))}
      <Toggle label={t("target.options.advanced")} isSelected={advanced} onChange={(v) => togglePanel(ADVANCED_PANEL, v)} />
    </div>
  );
}
