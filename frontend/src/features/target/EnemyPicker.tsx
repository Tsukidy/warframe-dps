// Enemy picker (frontend.md §4 <EnemyPicker>, parity row 17): a combobox grouped by faction that matches the
// enemy name or the faction name. Picking an enemy applies the defaults of its `EnemyDetail` (05 §4.1: spawn level,
// Steel Path, Eximus, mission); they are suggestions the user can change afterwards, never forced (M-7).
import { useMemo, useState } from "react";
import {
  Button as AriaButton,
  Collection,
  ComboBox,
  Header,
  Input,
  Label,
  ListBox,
  ListBoxItem,
  ListBoxSection,
  Popover,
  type Key,
} from "react-aria-components";
import { useQueryClient } from "@tanstack/react-query";
import type { Catalog, EnemyDetail, EnemySetup, EnemySummary } from "../../api/generated";
import { api } from "../../api/client";
import { queryKeys, useDataVersion } from "../../api/queries";
import { useT } from "../../i18n/I18nProvider";
import { clampSquad } from "./EnemyPanel";
import { Icon } from "../../design/Icon";
import { EmptyState } from "../../design/primitives";
import { cx, INTERACTIVE } from "../../design/primitives/cx";
import { useAppStore, type StoreState } from "../../state/store";
import { NO_KEY } from "../../state/defaults";

export interface FactionGroup {
  id: string;
  name: string;
  enemies: EnemySummary[];
}

/** Normalises text for matching (case and accents ignored). */
export function fold(s: string): string {
  return s
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase();
}

/**
 * Enemies grouped by faction (factions in catalogue order, enemies by name), keeping those whose name or faction
 * name contains every word of `query`.
 */
export function groupEnemies(catalog: Catalog, query: string): FactionGroup[] {
  const words = fold(query).split(/\s+/).filter((w) => w.length > 0);
  const factionName = new Map(catalog.factions.map((f) => [f.slug, f.name]));
  const order = new Map(catalog.factions.map((f, i) => [f.slug, i]));
  const groups = new Map<string, FactionGroup>();
  for (const e of catalog.enemies) {
    const fname = factionName.get(e.faction) ?? e.faction;
    const hay = `${fold(e.name)} ${fold(fname)} ${fold(e.faction)}`;
    if (!words.every((w) => hay.includes(w))) continue;
    let g = groups.get(e.faction);
    if (!g) {
      g = { id: e.faction, name: fname, enemies: [] };
      groups.set(e.faction, g);
    }
    g.enemies.push(e);
  }
  const out = [...groups.values()].sort((a, b) => (order.get(a.id) ?? 1e9) - (order.get(b.id) ?? 1e9) || a.name.localeCompare(b.name));
  for (const g of out) g.enemies.sort((a, b) => a.name.localeCompare(b.name));
  return out;
}

/** The enemy fields set when an enemy is picked (05 §4.1 defaults of `EnemyDetail`; M-7: suggestions only). */
export function enemyDefaults(d: EnemyDetail): Partial<EnemySetup> {
  return {
    enemy: d.key,
    level: d.spawn_level ?? d.base_level,
    steel_path: d.defaults?.steel_path ?? false,
    eximus: d.defaults?.eximus ?? false,
    mission: d.defaults?.mission ?? undefined,
    eximus_kind: undefined,
    // Options that belong to one enemy (05 §4.1 context overguard, E-5.26 shields) start at their defaults.
    context_overguard: undefined,
    shield_removed_externally: undefined,
    pt_shield_type: undefined,
  };
}

export function EnemyPicker({ catalog }: { catalog: Catalog }) {
  const t = useT();
  const enemyKey = useAppStore((s) => s.doc.scenario.enemy.enemy);
  const edit = (...a: Parameters<StoreState["edit"]>) => useAppStore.getState().edit(...a);
  const qc = useQueryClient();
  const dv = useDataVersion();
  const selected = catalog.enemies.find((e) => e.key === enemyKey);
  const [input, setInput] = useState<string | null>(null);
  const query = input ?? "";
  const groups = useMemo(() => groupEnemies(catalog, input === null ? "" : query), [catalog, input, query]);

  /** One undoable edit; `undefined` fields are removed (they take the server's defaults). */
  const applyEnemy = (patch: Partial<EnemySetup>) =>
    edit("setEnemy", (d) => {
      const e = d.scenario.enemy as unknown as Record<string, unknown>;
      for (const [k, v] of Object.entries(patch)) {
        if (v === undefined) delete e[k];
        else e[k] = v;
      }
      clampSquad(d.scenario.enemy);
    });

  const pick = async (key: number) => {
    setInput(null);
    try {
      const d = await qc.fetchQuery({
        queryKey: queryKeys.enemy(dv ?? "", key),
        queryFn: ({ signal }) => api.enemy(key, { signal }),
        staleTime: Infinity,
      });
      applyEnemy(enemyDefaults(d));
    } catch {
      applyEnemy({ enemy: key });
    }
  };

  return (
    <div className="flex flex-col gap-2">
      <ComboBox
        selectedKey={enemyKey === NO_KEY ? null : enemyKey}
        inputValue={input ?? selected?.name ?? ""}
        onInputChange={(v) => setInput(v === selected?.name ? null : v)}
        onSelectionChange={(k: Key | null) => {
          if (k != null) void pick(Number(k));
        }}
        allowsEmptyCollection
        items={groups}
        menuTrigger="focus"
        className="flex flex-col gap-1"
      >
        <Label className="text-xs text-fg-2">{t("target.enemy.picker")}</Label>
        <div className="flex h-8 items-stretch overflow-hidden rounded-md border border-border bg-surface-1 focus-within:border-accent">
          <Input placeholder={t("target.enemy.placeholder")} className="w-full min-w-0 bg-transparent px-2 text-sm text-fg-1 outline-none placeholder:text-fg-3" />
          <AriaButton className={cx("px-2 text-fg-2", INTERACTIVE)}>
            <Icon name="chevron-down" size={14} />
          </AriaButton>
        </div>
        <Popover className="w-[var(--trigger-width)] overflow-auto rounded-md border border-border bg-surface-1 shadow-[var(--shadow-raised)]">
          <ListBox
            className="max-h-80 p-1 outline-none"
            renderEmptyState={() => <div className="p-2 text-sm text-fg-3">{t("target.enemy.noMatch")}</div>}
          >
            {(g: FactionGroup) => (
              <ListBoxSection id={g.id} className="mb-1">
                <Header className="px-2 py-1 text-[11px] font-semibold tracking-wide text-fg-3 uppercase">{g.name}</Header>
                <Collection items={g.enemies}>
                  {(e: EnemySummary) => (
                    <ListBoxItem
                      id={e.key}
                      textValue={e.name}
                      className="flex min-h-8 cursor-default items-center justify-between gap-2 rounded px-2 text-sm text-fg-1 outline-none data-[focused]:bg-surface-3 data-[selected]:font-semibold"
                    >
                      <span>{e.name}</span>
                      <span className="text-xs text-fg-3">{e.layers.map((l) => t(`target.enemy.pool.${l}`)).join(" · ")}</span>
                    </ListBoxItem>
                  )}
                </Collection>
              </ListBoxSection>
            )}
          </ListBox>
        </Popover>
      </ComboBox>
      {enemyKey === NO_KEY && <EmptyState icon="target" title={t("target.enemy.empty")} />}
    </div>
  );
}
