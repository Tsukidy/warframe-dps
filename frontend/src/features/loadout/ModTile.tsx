// A filled slot (frontend.md §10 "Mod tiles"): rarity edge, polarity glyph, rank pips, drain, name, set badge with the
// equipped piece count, curation badge, the resolved weakness element of `target_weakness` mods for the current
// enemy (PAR-11), parameter values, and for rivens a compact card. Empty slots show what they accept.
import type { ItemSummary, Polarity, Rarity, SlotContent } from "../../api/generated";
import { useItemDetail } from "../../api/queries";
import { useIntl } from "react-intl";
import { useT, useDynamicT } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { Badge, StatusBadge, cx } from "../../design/primitives";
import { DamageGlyph } from "../../design/Icon";
import { DAMAGE_TYPES, type TypeId } from "../../design/damageTypes";
import { useAppStore, type SlotId } from "../../state/store";
import { PolarityGlyph } from "./PolarityGlyph";
import { useCatalogIndex, useReport, type CatalogIndex } from "./useLoadout";
import { humanize } from "./names";
import { slotKind, tileDrain } from "./model";

const RARITY_EDGE: Record<Rarity, string> = {
  common: "#a77b4f",
  uncommon: "#b8c0cc",
  rare: "#e2c25b",
  legendary: "#e6e6f0",
  riven: "#a77de3",
  peculiar: "#5cc8e0",
};

export const acceptsLabel = (slot: SlotId) => `loadout.accepts.${slotKind(slot)}` as MessageId;

/** Rank pips: filled up to the rank (max 10 pips drawn). */
export function RankPips({ rank, max }: { rank: number; max: number }) {
  const t = useT();
  if (max <= 0) return null;
  const n = Math.min(max, 10);
  const filled = Math.round((rank / max) * n);
  return (
    <span className="inline-flex items-center gap-px" role="img" aria-label={t("loadout.tile.rank", { rank, max })}>
      {Array.from({ length: n }, (_, i) => (
        <span key={i} className={cx("inline-block size-1.5 rounded-full", i < filled ? "bg-accent" : "bg-surface-3")} />
      ))}
    </span>
  );
}

export interface WeaknessResolution {
  /** Element on the layers other than Overguard (Table 4.10-A by damage faction); null = none listed. */
  element: TypeId | null;
  /** The faction the table was read with (display name). */
  faction: string | undefined;
  /** True when the catalogue gave no `damage_faction` and the affiliation was used (CONTRACTS.md T30-R2). */
  approximate: boolean;
  /** The target has an Overguard layer: Sentient Incision is Corrosive on it (01 Table 4.10-A, EC-01-39). */
  overguard: boolean;
}

/**
 * The element a `target_weakness` element entry (Sentient Incision) takes for the current enemy (01 §4.10.4, Table
 * 4.10-A): keyed on the enemy's `damage_faction` (not the affiliation), Corrosive on an Overguard layer. Overguard
 * presence is read from the report's enemy panel (`pools.OG > 0`, engine-resolved: Eximus and context Overguard
 * included).
 */
export function resolveWeakness(
  index: CatalogIndex | undefined,
  enemyKey: number,
  overguardPool: number | undefined,
): WeaknessResolution {
  const enemy = index?.enemies.get(enemyKey);
  const slug = enemy?.damage_faction ?? enemy?.faction;
  const faction = slug !== undefined ? index?.factions.get(slug) : undefined;
  const w = faction?.weakness;
  return {
    element: w && (DAMAGE_TYPES as readonly string[]).includes(w) ? w : null,
    faction: slug !== undefined ? (faction?.name ?? slug) : undefined,
    approximate: enemy !== undefined && enemy.damage_faction === undefined,
    overguard: (overguardPool ?? 0) > 0,
  };
}

function WeaknessLine({ index }: { index: CatalogIndex | undefined }) {
  const t = useT();
  const enemyKey = useAppStore((s) => s.doc.scenario.enemy.enemy);
  const report = useReport();
  const { element, faction, approximate, overguard } = resolveWeakness(index, enemyKey, report?.enemy.pools.OG);
  const args = { element: element ? t(`damage.${element}.label` as MessageId) : "", faction: faction ?? "" };
  return (
    <span className="inline-flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[11px] text-fg-2" data-testid="weakness-element">
      <span className="inline-flex items-center gap-1">
        {element ? <DamageGlyph type={element} size={12} decorative /> : null}
        {element
          ? t(approximate ? "loadout.tile.weaknessApprox" : "loadout.tile.weakness", args)
          : t("loadout.tile.weaknessNone", args)}
      </span>
      {overguard && (
        <span className="inline-flex items-center gap-1" data-testid="weakness-overguard">
          <DamageGlyph type="COR" size={12} decorative />
          {t("loadout.tile.weaknessOverguard", { element: t("damage.COR.label") })}
        </span>
      )}
    </span>
  );
}

function ParamLine({ params }: { params: Record<string, unknown> }) {
  const dt = useDynamicT();
  const t = useT();
  const intl = useIntl();
  const value = (k: string, v: unknown): string => {
    if (typeof v === "number") return intl.formatNumber(v, { maximumFractionDigits: 3 });
    if (typeof v === "boolean") return t(v ? "common.on" : "common.off");
    if (typeof v === "string") return dt(`param.${k}.opt.${v}`, undefined, humanize(v));
    return JSON.stringify(v);
  };
  const parts = Object.entries(params).map(([k, v]) =>
    typeof v === "string" && (DAMAGE_TYPES as readonly string[]).includes(v)
      ? t(`damage.${v}.label` as MessageId)
      : t("loadout.tile.param", { name: dt(`param.${k}`, undefined, humanize(k)), value: value(k, v) }),
  );
  return <span className="truncate text-[11px] text-fg-2">{intl.formatList(parts, { type: "unit", style: "short" })}</span>;
}

export interface ModTileProps {
  slot: SlotId;
  content: SlotContent | undefined;
  /** The slot's polarity (innate or after Forma); undefined when not known. */
  slotPolarity?: Polarity | null;
  /** Equipped pieces per set id. */
  setCounts?: ReadonlyMap<number, number>;
  /** A rule violation on this slot (09 §1.5; the grid highlights it). */
  violation?: string;
}

/** The body of a slot: the tile of its content or the empty state. */
export function ModTile({ slot, content, slotPolarity, setCounts, violation }: ModTileProps) {
  const t = useT();
  const index = useCatalogIndex();
  const key = content ? ("item" in content ? content.item.item : "shard" in content ? content.shard.item : null) : null;
  const item: ItemSummary | undefined = key !== null ? index?.items.get(key) : undefined;
  const detail = useItemDetail(item && slotKind(slot) !== "shard" ? item.key : undefined);
  const weakness = detail.data?.effects.some((e) => e.target.element === "target_weakness") ?? false;

  if (!content) {
    return (
      <div className="flex min-h-14 min-w-0 flex-1 flex-col justify-center gap-0.5 px-2 py-1">
        <span className="flex items-center gap-1 text-xs text-fg-3">
          {slotPolarity !== undefined && <PolarityGlyph polarity={slotPolarity} size={12} />}
          {t("loadout.tile.empty")}
        </span>
        <span className="truncate text-[11px] text-fg-3">{t(acceptsLabel(slot))}</span>
      </div>
    );
  }

  if ("riven" in content) {
    const r = content.riven;
    return (
      <div className="flex min-h-14 min-w-0 flex-1 flex-col gap-0.5 border-l-4 px-2 py-1" style={{ borderLeftColor: RARITY_EDGE.riven }}>
        <span className="flex items-center gap-1 text-xs font-semibold text-fg-1">
          {r.polarity !== undefined && <PolarityGlyph polarity={r.polarity} size={12} />}
          {t("loadout.riven.name")}
          {r.drain !== undefined && <span className="num ml-auto text-fg-2">{r.drain}</span>}
        </span>
        <span className="truncate text-[11px] text-fg-2">{t("loadout.riven.traitCount", { count: r.traits.length })}</span>
        {violation && <span className="truncate text-[11px] text-danger">{violation}</span>}
      </div>
    );
  }

  if ("perk" in content || "subsumed" in content) return null;

  const name = item?.name ?? String(key);
  const rank = "item" in content ? (content.item.rank ?? item?.max_rank ?? 0) : 0;
  const setId = item?.set;
  const set = setId !== undefined ? index?.sets.get(setId) : undefined;
  const params = "item" in content ? content.item.params : undefined;
  return (
    <div
      className="flex min-h-14 min-w-0 flex-1 flex-col gap-0.5 border-l-4 px-2 py-1"
      style={{ borderLeftColor: item ? RARITY_EDGE[item.rarity] : undefined }}
    >
      <span className="flex min-w-0 items-start gap-1">
        {item?.polarity && <PolarityGlyph polarity={item.polarity} size={12} />}
        <span className="line-clamp-2 min-w-0 flex-1 text-xs leading-tight font-semibold break-words text-fg-1">{name}</span>
        {item && item.drain !== 0 && (
          <span className="num text-xs text-fg-2" aria-label={t("loadout.tile.drain", { drain: tileDrain(item, rank) })}>
            {tileDrain(item, rank)}
          </span>
        )}
      </span>
      <span className="flex min-w-0 flex-wrap items-center gap-1">
        {item && <RankPips rank={rank} max={item.max_rank} />}
        {"shard" in content && content.shard.tauforged && <Badge>{t("loadout.shard.tauforged")}</Badge>}
        {set && setId !== undefined && (
          <Badge tone="stat">{t("loadout.tile.set", { set: set.name, count: setCounts?.get(setId) ?? 0, total: set.members.length })}</Badge>
        )}
        {item && item.status !== "verified" && <StatusBadge status={item.status} />}
      </span>
      {weakness && <WeaknessLine index={index} />}
      {params && Object.keys(params).length > 0 && <ParamLine params={params} />}
      {violation && <span className="truncate text-[11px] text-danger">{violation}</span>}
    </div>
  );
}
