// Pure helpers of the loadout feature (frontend.md §4 LoadoutPane): slot ids and kinds (server-api.md §4, 09 §2),
// the riven class of a weapon (09 E-9.50), riven value units (04 §8.2), set piece counts (09 E-9.40) and capacity
// display. No mechanics are computed here: legality, capacity and riven ranges come from the server.
import type {
  CalcInput,
  DamageType,
  ItemKindName,
  ItemSummary,
  RivenClass,
  RivenUnit,
  SlotContent,
  SlotEntry,
  WeaponSummary,
} from "../../api/generated";
import type { SlotId } from "../../state/store";

export const GEN_SLOTS = ["gen0", "gen1", "gen2", "gen3", "gen4", "gen5", "gen6", "gen7"] as const satisfies readonly SlotId[];
/** The weapon's mod grid: 8 general slots and the exilus slot (09 §2.2), in grid order. */
export const GRID_SLOTS = [...GEN_SLOTS, "exilus"] as const satisfies readonly SlotId[];
export const ARCANE_SLOTS = ["arcane0", "arcane1"] as const satisfies readonly SlotId[];
export const INCARNON_SLOTS = ["inc2", "inc3", "inc4", "inc5"] as const satisfies readonly SlotId[];
export const FRAME_GEN_SLOTS = ["fgen0", "fgen1", "fgen2", "fgen3", "fgen4", "fgen5", "fgen6", "fgen7"] as const satisfies readonly SlotId[];
export const FRAME_GRID_SLOTS = [...FRAME_GEN_SLOTS, "fexilus"] as const satisfies readonly SlotId[];
export const AURA_SLOTS = ["aura0", "aura1"] as const satisfies readonly SlotId[];
export const FRAME_ARCANE_SLOTS = ["farcane0", "farcane1"] as const satisfies readonly SlotId[];
export const SHARD_SLOTS = ["shard0", "shard1", "shard2", "shard3", "shard4"] as const satisfies readonly SlotId[];

/** Columns of the mod grids (two columns of readable tiles in the 420 px pane, frontend.md §3, §10). */
export const GRID_COLUMNS = 2;

/** What a slot holds (09 §2.2 slot layout). */
export type SlotKind =
  | "mod"
  | "exilus"
  | "stance"
  | "arcane"
  | "perk"
  | "frame_mod"
  | "frame_exilus"
  | "aura"
  | "frame_arcane"
  | "shard"
  | "subsumed";

export function slotKind(slot: SlotId): SlotKind {
  if (slot === "exilus") return "exilus";
  if (slot === "stance") return "stance";
  if (slot === "fexilus") return "frame_exilus";
  if (slot === "subsumed") return "subsumed";
  if (slot.startsWith("gen")) return "mod";
  if (slot.startsWith("arcane")) return "arcane";
  if (slot.startsWith("inc")) return "perk";
  if (slot.startsWith("fgen")) return "frame_mod";
  if (slot.startsWith("aura")) return "aura";
  if (slot.startsWith("farcane")) return "frame_arcane";
  return "shard";
}

/** Item kinds a slot accepts (the candidates route decides legality; this only filters the catalogue). */
export const SLOT_ACCEPTS: Readonly<Record<SlotKind, readonly ItemKindName[]>> = {
  mod: ["weapon_mod"],
  exilus: ["weapon_mod"],
  stance: ["stance"],
  arcane: ["weapon_arcane"],
  perk: ["incarnon_perk"],
  frame_mod: ["frame_mod"],
  frame_exilus: ["frame_mod"],
  aura: ["aura"],
  frame_arcane: ["frame_arcane"],
  shard: ["shard"],
  subsumed: ["buff"],
};

/** Whether a slot belongs to the warframe (kept when the weapon changes). */
export function isFrameSlot(slot: SlotId): boolean {
  return /^(fgen|fexilus|aura|farcane|shard|subsumed)/.test(slot);
}

/** The 0-based number shown with a slot (`gen3` → 3), or null for single slots. */
export function slotNumber(slot: SlotId): number | null {
  const m = /(\d+)$/.exec(slot);
  return m ? Number(m[1]) : null;
}

/** The item key of a slot's content (null for rivens, perks and subsumed abilities). */
export function contentItemKey(c: SlotContent): number | null {
  if ("item" in c) return c.item.item;
  if ("shard" in c) return c.shard.item;
  return null;
}

/** The slot entry of a slot in a document. */
export function entryOf(doc: CalcInput, slot: SlotId): SlotEntry | undefined {
  return doc.build.slots.find((s) => s.slot === slot);
}

/**
 * Riven class of a weapon (09 E-9.50): none for exalted and arch-melee weapons; kitgun and zaw by their modular kind;
 * arch-guns; robotic (companion) weapons; then by slot (primary shotguns are Shotgun, other primaries Rifle).
 */
export function rivenClassOf(w: Pick<WeaponSummary, "slot" | "class" | "traits" | "modular">): RivenClass | null {
  if (w.traits.includes("exalted") || w.slot === "exalted" || w.slot === "arch_melee") return null;
  if (w.modular === "kitgun" || w.traits.includes("kitgun")) return "kitgun";
  if (w.modular === "zaw" || w.traits.includes("zaw")) return "zaw";
  if (w.slot === "arch_gun") return "archgun";
  if (w.slot === "companion" || w.class === "companion_weapon") return "companion";
  if (w.slot === "primary") return w.class === "shotgun" ? "shotgun" : "rifle";
  if (w.slot === "secondary") return "pistol";
  if (w.slot === "melee") return "melee";
  return null;
}

/**
 * Traits whose card shows `+x %` of a negative formula value (04 §8.2 table: Ammo Efficiency and Chance to Gain Combo
 * Count): the model value is `−x/100`.
 */
const NEGATED_PERCENT = new Set(["ammo_efficiency", "chance_to_gain_combo_count"]);

/**
 * The value the riven card shows → model units (04 §8.2 input conversion; TV-04-27): percent `x %` → x/100 (negated
 * for the two traits above), faction `×y` → y − 1, absolute (metres, seconds, counts) unchanged.
 */
export function rivenDisplayToModel(unit: RivenUnit, trait: string, shown: number): number {
  switch (unit) {
    case "percent":
      return (NEGATED_PERCENT.has(trait) ? -shown : shown) / 100;
    case "faction_multiplier":
      return shown - 1;
    case "absolute":
      return shown;
  }
}

/** The inverse of `rivenDisplayToModel` (what the card shows for a model value). */
export function rivenModelToDisplay(unit: RivenUnit, trait: string, v: number): number {
  switch (unit) {
    case "percent":
      return round(NEGATED_PERCENT.has(trait) ? -v * 100 : v * 100, 6);
    case "faction_multiplier":
      return round(v + 1, 6);
    case "absolute":
      return v;
  }
}

function round(x: number, digits: number): number {
  const f = 10 ** digits;
  return Math.round(x * f) / f + 0;
}

/** Base (single) elements: a riven offers at most three of them (frontend.md §6 row 16). */
export const BASE_ELEMENTS: readonly DamageType[] = ["HEA", "COL", "ELE", "TOX"];
export const MAX_RIVEN_BASE_ELEMENTS = 3;
/** A riven has at most 4 traits: 3 positive and 1 negative (09 E-9.54, `riven.layout`). */
export const MAX_RIVEN_TRAITS = 4;

/**
 * Traits whose coefficient b is negative (09 E-9.54: "b < 0 for Weapon Recoil, Ammo Efficiency and Chance to Gain
 * Combo Count"; `data/curated/rules/riven_traits.toml` coeff < 0 for exactly these three). `RivenTraitSchema` carries
 * no coefficient sign (CONTRACTS.md T30-R7), so the client keeps this list.
 */
export const NEGATIVE_COEFF_TRAITS: ReadonlySet<string> = new Set(["recoil", "ammo_efficiency", "chance_to_gain_combo_count"]);

/**
 * The role of a trait (09 E-9.54): sgn_i = sign(v_i / b_i) of the model value v; +1 = positive (bonus), −1 = negative
 * (curse), 0 = no role (v = 0). A beneficial Ammo Efficiency (`+33.1 %` → v = −0.331) or Recoil (`−90 %` → v = −0.9)
 * is positive.
 */
export function rivenRole(trait: string, value: number): -1 | 0 | 1 {
  if (value === 0 || Number.isNaN(value)) return 0;
  const s = value > 0 ? 1 : -1;
  return NEGATIVE_COEFF_TRAITS.has(trait) ? (-s as -1 | 1) : s;
}

/** Layout of a riven's traits (09 E-9.54): counts by role; legal iff n_pos ∈ {2, 3} and n_neg ∈ {0, 1}. */
export function rivenLayout(traits: readonly { trait: string; value: number }[]): { positive: number; negative: number; legal: boolean } {
  let positive = 0;
  let negative = 0;
  for (const t of traits) {
    const r = rivenRole(t.trait, t.value);
    if (r > 0) positive += 1;
    else if (r < 0) negative += 1;
  }
  return { positive, negative, legal: (positive === 2 || positive === 3) && negative <= 1 };
}

/** Number of equipped pieces per set id (09 E-9.40: one per equipped member). */
export function setCounts(doc: CalcInput, items: ReadonlyMap<number, ItemSummary>): Map<number, number> {
  const out = new Map<number, number>();
  for (const e of doc.build.slots) {
    const key = contentItemKey(e.content);
    const set = key !== null ? items.get(key)?.set : undefined;
    if (set !== undefined) out.set(set, (out.get(set) ?? 0) + 1);
  }
  for (const k of doc.build.companion_set_mods ?? []) {
    const set = items.get(k)?.set;
    if (set !== undefined) out.set(set, (out.get(set) ?? 0) + 1);
  }
  return out;
}

/** Drain shown on a tile at a rank (09 E-9.12: base drain + rank; aura and stance drains are negative bonuses). */
export function tileDrain(item: Pick<ItemSummary, "drain">, rank: number): number {
  return item.drain < 0 ? item.drain - rank : item.drain + rank;
}

/** The neighbour of a grid slot in a direction (Ctrl+Arrow moves a mod, frontend.md §11), or null at the edge. */
export function neighbourSlot(slots: readonly SlotId[], slot: SlotId, dir: "left" | "right" | "up" | "down", columns = GRID_COLUMNS): SlotId | null {
  const i = slots.indexOf(slot);
  if (i < 0) return null;
  const step = dir === "left" ? -1 : dir === "right" ? 1 : dir === "up" ? -columns : columns;
  if ((dir === "left" && i % columns === 0) || (dir === "right" && (i + 1) % columns === 0)) return null;
  const j = i + step;
  return j >= 0 && j < slots.length ? (slots[j] as SlotId) : null;
}
