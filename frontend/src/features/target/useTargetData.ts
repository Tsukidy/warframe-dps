// Data the target pane's panels share: the schema, the catalogue entry and detail of the weapon, the enemy detail,
// and the visibility context of schema-driven controls (server-api.md §5.6 `visible_if`).
import { useMemo } from "react";
import { useCatalog, useEnemyDetail, useSchema, useWeaponDetail } from "../../api/queries";
import { useAppStore } from "../../state/store";
import type { VisibilityContext } from "../../schema/visibility";

/** `ui.panels` id of the "show advanced options" switch. */
export const ADVANCED_PANEL = "target.advanced";

export function useTargetData() {
  const weaponKey = useAppStore((s) => s.doc.build.weapon);
  const enemyKey = useAppStore((s) => s.doc.scenario.enemy.enemy);
  const advanced = useAppStore((s) => s.ui.panels[ADVANCED_PANEL] === true);
  const schema = useSchema().data;
  const catalog = useCatalog().data;
  const weapon = useWeaponDetail(weaponKey).data;
  const enemy = useEnemyDetail(enemyKey).data;
  const summary = useMemo(() => catalog?.weapons.find((w) => w.key === weaponKey), [catalog, weaponKey]);
  const context = useMemo<VisibilityContext>(
    () => ({
      weaponSlot: weapon?.slot ?? summary?.slot,
      attackRoles: weapon ? [...new Set(weapon.attacks.flatMap((a) => a.roles as string[]))] : undefined,
      traits: summary?.traits,
      advanced,
    }),
    [weapon, summary, advanced],
  );
  return { schema, catalog, weapon, enemy, summary, context, advanced };
}
