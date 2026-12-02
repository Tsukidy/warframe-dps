// Shared data hooks of the loadout feature: catalogue indexes (by key, by set), the current weapon's summary and
// detail, the last EV report, and name resolution for server messages (frontend.md §5, §8).
import { useMemo } from "react";
import type {
  Catalog,
  DamageType,
  EnemySummary,
  FactionSummary,
  FrameSummary,
  ItemSummary,
  SetSummary,
  WeaponSummary,
} from "../../api/generated";
import { useCatalog, useWeaponDetail } from "../../api/queries";
import { useAppStore } from "../../state/store";
import type { NameResolver } from "../../i18n/I18nProvider";
import { useCalcSession } from "../shell/useCalcSession";

/**
 * A faction as the catalogue may carry it. `weakness` (01 Table 4.10-A, `rules/factions.toml`) is not part of the
 * frozen `FactionSummary` yet (CONTRACTS.md, T30 request T30-R2); the tile shows it when the server sends it.
 */
export type FactionWithWeakness = FactionSummary & { weakness?: DamageType };

/**
 * An enemy as the catalogue may carry it. Table 4.10-A is keyed on `05`'s `damage_faction` (`FactionDamageOverride`,
 * else the affiliation; 01 §4.10.4), which the frozen `EnemySummary` lacks (CONTRACTS.md T30-R2): without it the tile
 * falls back to the affiliation `faction` and says that the element is approximate.
 */
export type EnemyWithDamageFaction = EnemySummary & { damage_faction?: string };

export interface CatalogIndex {
  catalog: Catalog;
  weapons: Map<number, WeaponSummary>;
  items: Map<number, ItemSummary>;
  frames: Map<number, FrameSummary>;
  sets: Map<number, SetSummary>;
  factions: Map<string, FactionWithWeakness>;
  enemies: Map<number, EnemyWithDamageFaction>;
  /** Name of any key (weapon, item, frame, enemy). */
  name: NameResolver;
}

export function indexCatalog(catalog: Catalog): CatalogIndex {
  const weapons = new Map(catalog.weapons.map((w) => [w.key, w]));
  const items = new Map(catalog.items.map((i) => [i.key, i]));
  const frames = new Map(catalog.frames.map((f) => [f.key, f]));
  const sets = new Map(catalog.sets.map((s) => [s.id, s]));
  const factions = new Map(catalog.factions.map((f) => [f.slug, f as FactionWithWeakness]));
  const enemies = new Map(catalog.enemies.map((e) => [e.key, e as EnemyWithDamageFaction]));
  const names = new Map<number, string>();
  for (const list of [catalog.weapons, catalog.items, catalog.enemies, catalog.frames]) {
    for (const x of list) names.set(x.key, x.name);
  }
  return { catalog, weapons, items, frames, sets, factions, enemies, name: (k) => names.get(k) };
}

/** The catalogue with its indexes (undefined until loaded). */
export function useCatalogIndex(): CatalogIndex | undefined {
  const { data } = useCatalog();
  return useMemo(() => (data ? indexCatalog(data) : undefined), [data]);
}

/** The current weapon: its key, catalogue summary and detail (`GET /api/weapons/{key}`). */
export function useCurrentWeapon() {
  const key = useAppStore((s) => s.doc.build.weapon);
  const index = useCatalogIndex();
  const detail = useWeaponDetail(key || undefined);
  return { key, summary: index?.weapons.get(key), detail: detail.data, index };
}

/** The current EV report (shared with the results feature through the same query keys). */
export function useReport() {
  return useCalcSession().report;
}
