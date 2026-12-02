// Custom stats dialog (frontend.md §4 <CustomStatsDialog>, parity row 21; spec 00 §6.3, T-26): one field per
// `ScenarioSchema.custom_stats` entry, grouped (damage, crit, status, weapon, melee, target), with "Reset all". A
// custom stat with `toggle` is an alias of that toggle, not an effect (M-18: abilityCombo = T-11): its field edits
// the toggle. Values are in model units; an empty field removes the stat.
import type { CustomStatSchema } from "../../api/generated";
import { useDynamicT, useT } from "../../i18n/I18nProvider";
import { Button, Dialog, NumberField, PercentField } from "../../design/primitives";
import { useAppStore, type StoreState } from "../../state/store";
import { getPath } from "../../state/paths";

export const CUSTOM_GROUPS = ["damage", "crit", "status", "weapon", "melee", "target", "other"] as const;
export type CustomGroup = (typeof CUSTOM_GROUPS)[number];

/**
 * Display group of a custom stat by its id (the inspiration's `p.*` names, 00 §6.3). The schema carries no group, so
 * an id this table does not know shows under "other" and still renders.
 */
const GROUP_OF: Readonly<Record<string, CustomGroup>> = {
  base: "damage",
  base_per_status: "damage",
  flat_change_dmg: "damage",
  heatAdd: "damage",
  heatInherit: "damage",
  heatInheritFaction: "damage",
  crit_chance: "crit",
  crit_chance_weakp: "crit",
  crit_mult: "crit",
  crit_mult_add: "crit",
  crit_mult_mult: "crit",
  flat_crit_chance: "crit",
  mult_crit_chance: "crit",
  absolute_status_chance: "status",
  status_chance: "status",
  status_chance_mult: "status",
  status_damage: "status",
  magazineSize: "weapon",
  multishot: "weapon",
  reloadTime: "weapon",
  speed: "weapon",
  initialCombo: "melee",
  abilityCombo: "melee",
  dmgVulnerability: "target",
  vuln_status_damage: "target",
  headshot_mult: "target",
  mult_for_head: "target",
};

export function customGroup(id: string): CustomGroup {
  return GROUP_OF[id] ?? "other";
}

/** The document path a toggle alias writes (T-11 → `toggles.ability_combo`). */
const TOGGLE_FIELD: Readonly<Record<string, string>> = { "T-11": "toggles.ability_combo" };

/** Number of custom stats set in the document (aliases included). */
export function useCustomCount(stats: readonly CustomStatSchema[]): number {
  return useAppStore((s) => {
    let n = Object.keys(s.doc.scenario.custom).length;
    for (const c of stats) {
      const f = c.toggle ? TOGGLE_FIELD[c.toggle] : undefined;
      if (f && getPath(s.doc, f) != null) n += 1;
    }
    return n;
  });
}

function StatField({ stat }: { stat: CustomStatSchema }) {
  const dt = useDynamicT();
  const field = stat.toggle ? TOGGLE_FIELD[stat.toggle] : undefined;
  const value = useAppStore((s) => (field ? getPath(s.doc, field) : s.doc.scenario.custom[stat.id]));
  const setCustom = useAppStore((s) => s.setCustom);
  const setToggle = useAppStore((s) => s.setToggle);
  const label = dt(stat.label, undefined, stat.id);
  const n = typeof value === "number" ? value : Number.NaN;
  const write = (x: number) => {
    if (field) setToggle(field, Number.isNaN(x) ? null : x);
    else setCustom(stat.id, Number.isNaN(x) ? null : x);
  };
  const common = { label, value: n, minValue: stat.min, maxValue: stat.max, onChange: write };
  return (
    <div data-custom={stat.id}>
      {stat.unit === "percent" ? <PercentField {...common} /> : <NumberField {...common} />}
    </div>
  );
}

export function CustomStatsDialog({
  stats,
  isOpen,
  onOpenChange,
}: {
  stats: readonly CustomStatSchema[];
  isOpen: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const t = useT();
  const edit = (...a: Parameters<StoreState["edit"]>) => useAppStore.getState().edit(...a);
  const groups = CUSTOM_GROUPS.map((g) => [g, stats.filter((s) => customGroup(s.id) === g)] as const).filter(([, l]) => l.length > 0);
  const resetAll = () =>
    edit("resetCustom", (d) => {
      d.scenario.custom = {};
      for (const s of stats) {
        if (s.toggle === "T-11") d.scenario.toggles.ability_combo = null;
      }
    });
  return (
    <Dialog title={t("target.custom.title")} isOpen={isOpen} onOpenChange={onOpenChange} size="lg">
      <div className="flex flex-col gap-4" data-testid="custom-stats">
        <p className="m-0 text-sm text-fg-2">{t("target.custom.intro")}</p>
        {groups.map(([g, list]) => (
          <section key={g}>
            <h3 className="mt-0 mb-2 text-xs font-semibold tracking-wide text-fg-3 uppercase">{t(`target.custom.group.${g}`)}</h3>
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
              {list.map((s) => (
                <StatField key={s.id} stat={s} />
              ))}
            </div>
          </section>
        ))}
        <div className="flex justify-end gap-2">
          <Button variant="danger" onPress={resetAll}>
            {t("target.custom.reset")}
          </Button>
          <Button variant="primary" onPress={() => onOpenChange(false)}>
            {t("common.close")}
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
