// Pure loadout helpers: slot kinds (09 §2.2), riven class (09 E-9.50), riven units (04 §8.2, TV-04-27), set counts
// (09 E-9.40), grid neighbours (frontend.md §11 Ctrl+Arrow), the store's weapon switch with a keep predicate
// (frontend.md §5), riven roles and layout (09 E-9.54).
import { describe, expect, it } from "vitest";
import type { ItemSummary, SlotEntry, WeaponSummary } from "../../api/generated";
import { newDocument } from "../../state/defaults";
import { createAppStore } from "../../state/store";
import {
  GRID_SLOTS,
  contentItemKey,
  isFrameSlot,
  neighbourSlot,
  rivenClassOf,
  rivenDisplayToModel,
  rivenLayout,
  rivenModelToDisplay,
  rivenRole,
  setCounts,
  slotKind,
  tileDrain,
} from "./model";

const weapon = (p: Partial<WeaponSummary>): WeaponSummary => ({
  key: 1,
  name: "W",
  slot: "primary",
  class: "rifle",
  traits: [],
  image: false,
  incarnon: false,
  progenitor: false,
  mastery: 0,
  ...p,
});

describe("slots", () => {
  it("names the kind of every slot", () => {
    expect(slotKind("gen3")).toBe("mod");
    expect(slotKind("exilus")).toBe("exilus");
    expect(slotKind("stance")).toBe("stance");
    expect(slotKind("arcane1")).toBe("arcane");
    expect(slotKind("inc4")).toBe("perk");
    expect(slotKind("fgen0")).toBe("frame_mod");
    expect(slotKind("fexilus")).toBe("frame_exilus");
    expect(slotKind("aura1")).toBe("aura");
    expect(slotKind("farcane0")).toBe("frame_arcane");
    expect(slotKind("shard4")).toBe("shard");
    expect(slotKind("subsumed")).toBe("subsumed");
  });

  it("separates warframe slots from weapon slots", () => {
    expect(["fgen0", "fexilus", "aura0", "farcane1", "shard2", "subsumed"].every((s) => isFrameSlot(s as never))).toBe(true);
    expect(["gen0", "exilus", "stance", "arcane0", "inc2"].some((s) => isFrameSlot(s as never))).toBe(false);
  });

  it("reads the item key of a slot content", () => {
    expect(contentItemKey({ item: { item: 3301 } })).toBe(3301);
    expect(contentItemKey({ shard: { item: 3450, tauforged: true } })).toBe(3450);
    expect(contentItemKey({ riven: { class: "rifle", traits: [] } })).toBeNull();
    expect(contentItemKey({ perk: { index: 1 } })).toBeNull();
  });

  it("finds grid neighbours in two columns and stops at the edges", () => {
    expect(neighbourSlot(GRID_SLOTS, "gen0", "right")).toBe("gen1");
    expect(neighbourSlot(GRID_SLOTS, "gen1", "right")).toBeNull();
    expect(neighbourSlot(GRID_SLOTS, "gen0", "left")).toBeNull();
    expect(neighbourSlot(GRID_SLOTS, "gen0", "down")).toBe("gen2");
    expect(neighbourSlot(GRID_SLOTS, "gen6", "down")).toBe("exilus");
    expect(neighbourSlot(GRID_SLOTS, "gen7", "down")).toBeNull();
    expect(neighbourSlot(GRID_SLOTS, "gen2", "up")).toBe("gen0");
    expect(neighbourSlot(GRID_SLOTS, "gen3", "right", 4)).toBeNull();
    expect(neighbourSlot(GRID_SLOTS, "gen3", "down", 4)).toBe("gen7");
  });

  it("shows tile drains with the rank (aura and stance bonuses grow negative)", () => {
    expect(tileDrain({ drain: 4 }, 10)).toBe(14);
    expect(tileDrain({ drain: -2 }, 5)).toBe(-7);
  });
});

describe("riven class (09 E-9.50)", () => {
  it("follows the slot and class rules", () => {
    expect(rivenClassOf(weapon({}))).toBe("rifle");
    expect(rivenClassOf(weapon({ class: "bow" }))).toBe("rifle");
    expect(rivenClassOf(weapon({ class: "shotgun" }))).toBe("shotgun");
    expect(rivenClassOf(weapon({ slot: "secondary", class: "shotgun_sidearm" }))).toBe("pistol");
    expect(rivenClassOf(weapon({ slot: "melee", class: "melee" }))).toBe("melee");
    expect(rivenClassOf(weapon({ slot: "secondary", class: "pistol", traits: ["kitgun"], modular: "kitgun" }))).toBe("kitgun");
    expect(rivenClassOf(weapon({ slot: "melee", class: "melee", traits: ["zaw"], modular: "zaw" }))).toBe("zaw");
    expect(rivenClassOf(weapon({ slot: "arch_gun", class: "arch_gun" }))).toBe("archgun");
    expect(rivenClassOf(weapon({ slot: "companion", class: "companion_weapon" }))).toBe("companion");
  });

  it("gives exalted and arch-melee weapons none", () => {
    expect(rivenClassOf(weapon({ slot: "exalted", class: "exalted_ranged", traits: ["exalted"] }))).toBeNull();
    expect(rivenClassOf(weapon({ slot: "arch_melee", class: "arch_melee" }))).toBeNull();
  });
});

describe("riven units (04 §8.2, TV-04-27)", () => {
  it("converts the card values to model units", () => {
    expect(rivenDisplayToModel("faction_multiplier", "damage_to_grineer", 1.535)).toBeCloseTo(0.535, 12);
    expect(rivenDisplayToModel("faction_multiplier", "damage_to_corpus", 0.85)).toBeCloseTo(-0.15, 12);
    expect(rivenDisplayToModel("percent", "critical_chance", 150.3)).toBeCloseTo(1.503, 12);
    expect(rivenDisplayToModel("absolute", "punch_through", 2.7)).toBe(2.7);
    expect(rivenDisplayToModel("absolute", "initial_combo", 21)).toBe(21);
    expect(rivenDisplayToModel("percent", "ammo_efficiency", 33.1)).toBeCloseTo(-0.331, 12);
  });

  it("converts model values back to what the card shows", () => {
    expect(rivenModelToDisplay("faction_multiplier", "damage_to_grineer", 0.535)).toBe(1.535);
    expect(rivenModelToDisplay("percent", "critical_chance", 1.503)).toBe(150.3);
    expect(rivenModelToDisplay("percent", "ammo_efficiency", -0.331)).toBe(33.1);
    expect(rivenModelToDisplay("absolute", "range", 1.2)).toBe(1.2);
  });
});

describe("set counts (09 E-9.40)", () => {
  it("counts equipped members per set, declared companion pieces included", () => {
    const items = new Map<number, ItemSummary>(
      [
        [1, 0],
        [2, 0],
        [3, 1],
      ].map(([key, set]) => [
        key as number,
        { key: key as number, name: "", kind: "weapon_mod", drain: 0, max_rank: 5, rarity: "rare", set: set as number, image: false, status: "verified", stats: [] },
      ]),
    );
    const doc = newDocument(1204, 9001);
    doc.build.slots = [
      { slot: "gen0", content: { item: { item: 1 } } },
      { slot: "fgen0", content: { item: { item: 2 } } },
    ];
    doc.build.companion_set_mods = [3];
    const c = setCounts(doc, items);
    expect(c.get(0)).toBe(2);
    expect(c.get(1)).toBe(1);
  });
});

describe("weapon switch through the store (frontend.md §5)", () => {
  it("always drops Incarnon perks and the second arcane and drops what the keep predicate rejects", () => {
    const doc = newDocument(1, 9001);
    doc.build.slots = [
      { slot: "gen0", content: { item: { item: 1 } } },
      { slot: "gen1", content: { item: { item: 2 } } },
      { slot: "inc2", content: { perk: { index: 0 } } },
      { slot: "arcane1", content: { item: { item: 3 } } },
      { slot: "fgen0", content: { item: { item: 4 } } },
    ];
    const store = createAppStore({ doc });
    const { dropped } = store.getState().setWeapon(2, (e: SlotEntry) => contentItemKey(e.content) !== 2);
    expect(store.getState().doc.build.slots.map((e) => e.slot)).toEqual(["gen0", "fgen0"]);
    expect(dropped.map((e) => e.slot)).toEqual(["gen1", "inc2", "arcane1"]);
  });
});

describe("riven roles and layout (09 E-9.54)", () => {
  it("takes the role from sgn(v/b): b < 0 for Recoil, Ammo Efficiency and Chance to Gain Combo Count", () => {
    expect(rivenRole("critical_damage", 1.2)).toBe(1);
    expect(rivenRole("zoom", -0.3)).toBe(-1);
    // +33.1 % Ammo Efficiency is stored as −0.331 (TV-04-27) and is a bonus.
    expect(rivenRole("ammo_efficiency", rivenDisplayToModel("percent", "ammo_efficiency", 33.1))).toBe(1);
    // −90 % Weapon Recoil is a bonus; +90 % is the curse.
    expect(rivenRole("recoil", rivenDisplayToModel("percent", "recoil", -90))).toBe(1);
    expect(rivenRole("recoil", rivenDisplayToModel("percent", "recoil", 90))).toBe(-1);
    expect(rivenRole("damage", 0)).toBe(0);
  });

  it("accepts 2 or 3 positives with at most one negative and ignores zero-valued traits", () => {
    const tr = (trait: string, value: number) => ({ trait, value });
    // A legal 3+1: +Ammo Efficiency counts as a positive, +Recoil is the negative.
    expect(rivenLayout([tr("critical_damage", 1.2), tr("multishot", 0.9), tr("ammo_efficiency", -0.331), tr("recoil", 0.6)])).toEqual({
      positive: 3,
      negative: 1,
      legal: true,
    });
    expect(rivenLayout([tr("critical_damage", 1.2), tr("multishot", 0.9)]).legal).toBe(true);
    expect(rivenLayout([tr("critical_damage", 1.2), tr("zoom", -0.3)])).toEqual({ positive: 1, negative: 1, legal: false });
    expect(rivenLayout([tr("critical_damage", 1.2)]).legal).toBe(false);
    expect(rivenLayout([tr("zoom", -0.3)]).legal).toBe(false);
    expect(rivenLayout([tr("damage", 1), tr("multishot", 1), tr("zoom", -0.3), tr("recoil", 0.5)]).legal).toBe(false);
    expect(rivenLayout([tr("damage", 1), tr("multishot", 1), tr("zoom", 0)])).toEqual({ positive: 2, negative: 0, legal: true });
  });
});
