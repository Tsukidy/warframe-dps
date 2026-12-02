// The target feature: enemy search and defaults (row 17, 05 §4.1 / M-7), the options panel's toggle selection and
// schema-driven rendering (AD-17, row 20), melee plans (T-30), condition overrides (row 23), custom-stat groups and
// aliases (row 21, M-18), buff picks and casters (T-37), and i18n coverage of every label key the panels name.
import { beforeEach, describe, expect, it } from "vitest";
import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { BuffSchema, Catalog, ConditionView, CustomStatSchema, EnemyDetail, EnemyPanel, ToggleSchema } from "../../api/generated";
import { renderWithProviders } from "../../test/render";
import { useAppStore } from "../../state/store";
import { newDocument } from "../../state/defaults";
import { EN_MESSAGES } from "../../i18n/I18nProvider";
import { mockSchema } from "../../mocks/extra/T31";
import { enemyDefaults, groupEnemies } from "./EnemyPicker";
import { groupToggles, isOptionsToggle, OptionsPanel } from "./OptionsPanel";
import { makePlan, planId, planParams, zoomChoices, zoomDefaultLevel, zoomValue } from "./customControls";
import { ConditionsControl, makeOverride, orphanedOverrides, overrideKind, uptimeWithStacks } from "./ConditionsControl";
import { CUSTOM_GROUPS, customGroup, CustomStatsDialog } from "./CustomStatsDialog";
import { allyDuration, allyStrength, BuffsPanel, casterOf, casterValue, defaultParams, hasCasterChoice } from "./BuffsPanel";
import {
  clampSquad,
  EnemyInputs,
  EnemyReadout,
  hasGovernedDr,
  MoreEnemyOptions,
  partyMatters,
  partyMax,
  prosecutorList,
} from "./EnemyPanel";

const catalog = {
  factions: [
    { slug: "grineer", name: "Grineer" },
    { slug: "kuva_grineer", name: "Kuva Grineer" },
    { slug: "corpus", name: "Corpus" },
  ],
  enemies: [
    { key: 1, name: "Lancer", faction: "grineer", base_level: 1, layers: ["HP", "AR"] },
    { key: 2, name: "Heavy Gunner", faction: "grineer", base_level: 8, layers: ["HP", "AR"] },
    { key: 3, name: "Kuva Trokarian", faction: "kuva_grineer", base_level: 15, layers: ["OG", "HP", "AR"] },
    { key: 4, name: "Elite Crewman", faction: "corpus", base_level: 1, layers: ["SH", "HP"] },
  ],
} as unknown as Catalog;

beforeEach(() => {
  useAppStore.setState({ doc: newDocument(1402, 9001), ready: true });
});

describe("enemy search", () => {
  it("matches the faction name and groups by faction in catalogue order", () => {
    const g = groupEnemies(catalog, "grineer");
    expect(g.map((x) => x.name)).toEqual(["Grineer", "Kuva Grineer"]);
    expect(g[0]?.enemies.map((e) => e.name)).toEqual(["Heavy Gunner", "Lancer"]);
  });
  it("matches names, every word, ignoring case and accents", () => {
    expect(groupEnemies(catalog, "CRÉW").flatMap((x) => x.enemies.map((e) => e.key))).toEqual([4]);
    expect(groupEnemies(catalog, "kuva troka").flatMap((x) => x.enemies.map((e) => e.key))).toEqual([3]);
    expect(groupEnemies(catalog, "")).toHaveLength(3);
  });
  it("applies the enemy detail's defaults (05 §4.1), never more", () => {
    const d = { key: 3, base_level: 15, spawn_level: 40, defaults: { steel_path: true, eximus: false, mission: "archon_hunt" } } as unknown as EnemyDetail;
    expect(enemyDefaults(d)).toEqual({ enemy: 3, level: 40, steel_path: true, eximus: false, mission: "archon_hunt", eximus_kind: undefined });
    expect(enemyDefaults({ key: 1, base_level: 1 } as unknown as EnemyDetail)).toMatchObject({ level: 1, steel_path: false, mission: undefined });
  });
});

/** An enemy detail for the panel tests (only the fields the inputs read). */
function detail(extra: Partial<EnemyDetail> = {}): EnemyDetail {
  return {
    key: 9001,
    name: "Lancer",
    faction: "grineer",
    base_level: 1,
    eximus: { available: true, kinds: ["generic"] },
    parts: [],
    immune: [],
    caps: {},
    innate_dr: { OG: 0, SH: 0, HP: 0 },
    status_dr: 0,
    flags: [],
    party_scaled: false,
    faction_mods: {},
    ...extra,
  } as unknown as EnemyDetail;
}

const panelDto = (extra: Partial<EnemyPanel> = {}): EnemyPanel => ({
  level: 1,
  pools: { OG: 0, SH: 0, HP: 100 },
  armor0: 0,
  armor_eff: 0,
  dr: 0,
  innate_dr: { OG: 0, SH: 0, HP: 0 },
  immune: [],
  faction_mods: {},
  party: 1,
  ...extra,
});

describe("enemy options (T-23)", () => {
  it("bounds the party by the mission (05 E-5.4) and the squad auras by the party", () => {
    expect(partyMax(undefined)).toBe(4);
    expect(partyMax("icebind")).toBe(6);
    expect(partyMatters({ party_scaled: false }, undefined)).toBe(false);
    expect(partyMatters({ party_scaled: false }, "bolstered_belligerents")).toBe(false);
    for (const m of ["empowered", "archon_hunt", "icebind"] as const) expect(partyMatters({ party_scaled: false }, m)).toBe(true);
    expect(partyMatters({ party_scaled: true }, undefined)).toBe(true);
    const e = { ...newDocument(1, 9001).scenario.enemy, party: 6, squad_cp: { count: 5, coaction_drift: 5 } };
    clampSquad(e);
    expect(e.party).toBe(4);
    expect(e.squad_cp).toEqual({ count: 3, coaction_drift: 3 });
    const solo = { ...e, party: 1 };
    clampSquad(solo);
    expect(solo.squad_cp).toBeUndefined();
  });
  it("shows the party size under a party mission on any enemy, up to 6 in The Icebind, and clamps it on leaving", async () => {
    renderWithProviders(<EnemyInputs detail={detail()} />);
    expect(screen.queryByRole("textbox", { name: "Party size" })).toBeNull();
    useAppStore.getState().setEnemy({ mission: "icebind" });
    const party = await screen.findByRole("textbox", { name: "Party size" });
    await userEvent.type(party, "{Backspace}6");
    await userEvent.tab();
    expect(useAppStore.getState().doc.scenario.enemy.party).toBe(6);
    await userEvent.click(screen.getByRole("button", { name: /Mission modifier/ }));
    await userEvent.click(await screen.findByRole("option", { name: "Archon Hunt" }));
    expect(useAppStore.getState().doc.scenario.enemy).toMatchObject({ mission: "archon_hunt", party: 4 });
  });
  it("offers the context overguard only with overguard_context, and the shield options for shield-immune enemies", async () => {
    const { unmount } = renderWithProviders(<EnemyInputs detail={detail()} />);
    expect(screen.queryByTestId("context-overguard")).toBeNull();
    expect(screen.queryByTestId("shield-immune")).toBeNull();
    unmount();
    renderWithProviders(
      <EnemyInputs detail={detail({ overguard_context: "Dax Malleus encounter", flags: ["shield_weapon_immune", "shield_displayed_type"] })} />,
    );
    await userEvent.click(screen.getByRole("switch", { name: "Overguard of its special encounter" }));
    expect(useAppStore.getState().doc.scenario.enemy.context_overguard).toBe(true);
    const removed = screen.getByRole("switch", { name: "Shield removed by other means" });
    expect((removed as HTMLInputElement).checked).toBe(true);
    await userEvent.click(removed);
    expect(useAppStore.getState().doc.scenario.enemy.shield_removed_externally).toBe(false);
    await userEvent.click(removed);
    expect("shield_removed_externally" in useAppStore.getState().doc.scenario.enemy).toBe(false);
    expect(screen.getByRole("button", { name: /Shield's current damage type/ })).toBeTruthy();
  });
  it("writes Hydroid, squad auras, shield strips, the flat strip rate and the enemy auras", async () => {
    useAppStore.getState().setEnemy({ party: 3 });
    renderWithProviders(<MoreEnemyOptions detail={detail()} />);
    await userEvent.click(screen.getByRole("button", { name: "More enemy options" }));
    await userEvent.click(screen.getByRole("switch", { name: /Damaged by Hydroid/ }));
    const cp = screen.getByRole("group", { name: "Squadmates' Corrosive Projection" });
    const count = within(cp).getByRole("textbox", { name: "Auras" });
    await userEvent.type(count, "{Backspace}2");
    await userEvent.tab();
    await userEvent.click(screen.getByRole("button", { name: "Add a shield strip" }));
    await userEvent.click(screen.getByRole("switch", { name: "Inside a Guardian Eximus aura" }));
    const heat = screen.getByRole("textbox", { name: "Heat Prosecutors" });
    await userEvent.type(heat, "{Backspace}2");
    await userEvent.tab();
    const e = useAppStore.getState().doc.scenario.enemy;
    expect(e).toMatchObject({
      armor_hydroid: true,
      squad_cp: { count: 2, coaction_drift: 0 },
      shield_strips: [0.5],
      aura_guardian: true,
      aura_prosecutor: ["HEA", "HEA"],
    });
    expect(prosecutorList({ COL: 1, HEA: 1 })).toEqual(["HEA", "COL"]);
  });
  it("shows the T-28 switch for any governed DR, or while it is off, and marks ignored DR rows", async () => {
    expect(hasGovernedDr(detail(), panelDto())).toBe(false);
    expect(hasGovernedDr(detail({ status_dr: 0.5 }), panelDto())).toBe(true);
    expect(hasGovernedDr(detail(), panelDto({ innate_dr: { OG: 0, SH: 0, HP: 0.2 } }))).toBe(true);
    const { unmount } = renderWithProviders(<EnemyReadout detail={detail()} panel={panelDto()} />);
    expect(screen.queryByTestId("unique-dr")).toBeNull();
    unmount();
    renderWithProviders(<EnemyReadout detail={detail()} panel={panelDto({ innate_dr: { OG: 0, SH: 0, HP: 0.2 } })} />);
    await userEvent.click(screen.getByRole("switch", { name: "Apply unique damage reduction" }));
    expect(useAppStore.getState().doc.scenario.toggles.unique_dr).toBe(false);
    expect(screen.getByTestId("enemy-readout").textContent).toContain("ignored: unique damage reduction is off");
  });
  it("keeps the T-28 switch reachable after switching enemies while it is off", () => {
    useAppStore.getState().setToggle("toggles.unique_dr", false);
    renderWithProviders(<EnemyReadout detail={detail()} panel={panelDto()} />);
    expect(screen.getByRole("switch", { name: "Apply unique damage reduction" })).toBeTruthy();
  });
});

describe("zoom level (T-38, 04 D-406)", () => {
  it("treats null as the default: highest under all_max, none under none", () => {
    expect(zoomChoices([{ name: "Z1" }, { name: "Z2" }]).map((c) => c.index)).toEqual([null, 0, 1]);
    expect(zoomValue("default")).toBeNull();
    expect(zoomValue("1")).toBe(1);
    expect(zoomDefaultLevel("all_max", 2)).toBe(1);
    expect(zoomDefaultLevel("none", 2)).toBeNull();
    expect(zoomDefaultLevel("simulated", 2)).toBeUndefined();
    expect(zoomDefaultLevel("all_max", 0)).toBeNull();
  });
});

describe("options panel", () => {
  const all = mockSchema().toggles;
  it("leaves buffs, conditions, evaluation, enemy, build, optimizer and unique DR to their own components", () => {
    const shown = all.filter(isOptionsToggle).map((t) => t.id);
    for (const id of ["T-01", "T-02", "T-13", "T-19", "T-22", "T-23", "T-24", "T-26", "T-28", "T-29", "T-32", "T-35", "T-36", "T-37"]) {
      expect(shown, id).not.toContain(id);
    }
    for (const id of ["T-03", "T-04", "T-05", "T-06", "T-07", "T-08", "T-09", "T-12", "T-20", "T-21", "T-27", "T-30", "T-33", "T-34", "T-38"]) {
      expect(shown, id).toContain(id);
    }
  });
  it("applies visible_if and the advanced switch, target group first", () => {
    const ids = (ctx: Parameters<typeof groupToggles>[1]) => groupToggles(all, ctx).flatMap(([, l]) => l.map((t) => t.id));
    expect(ids({ weaponSlot: "primary" })).not.toContain("T-09");
    expect(ids({ weaponSlot: "melee" })).toContain("T-09");
    expect(ids({ weaponSlot: "melee" })).not.toContain("T-21");
    expect(ids({ weaponSlot: "melee", advanced: true })).toContain("T-21");
    expect(groupToggles(all, { weaponSlot: "melee" })[0]?.[0]).toBe("target");
  });
  it("renders a toggle the code has never seen and writes it (schema-driven)", async () => {
    const fresh: ToggleSchema = {
      id: "T-99",
      field: "toggles.brand_new",
      group: "weapon",
      label: "toggle.T-99.label",
      help: "toggle.T-99.help",
      control: { kind: "bool" },
      default: false,
      advanced: false,
    };
    renderWithProviders(<OptionsPanel toggles={[fresh]} plans={[]} context={{}} weapon={undefined} />);
    await userEvent.click(screen.getByRole("switch", { name: "toggle.T-99.label" }));
    expect((useAppStore.getState().doc.scenario.toggles as unknown as Record<string, unknown>).brand_new).toBe(true);
  });
  it("renders an optional select (T-34) as a switch plus its choice", async () => {
    const finisher = all.find((t) => t.id === "T-34") as ToggleSchema;
    renderWithProviders(<OptionsPanel toggles={[finisher]} plans={[]} context={{ weaponSlot: "melee" }} weapon={undefined} />);
    await userEvent.click(screen.getByRole("switch", { name: "Finisher" }));
    expect(useAppStore.getState().doc.scenario.toggles.finisher).toBe("stealth");
  });
});

describe("melee plans (T-30)", () => {
  it("reads and builds MeleePlanSel values", () => {
    expect(planId(undefined)).toBe("auto");
    expect(planId("light_loop")).toBe("light_loop");
    expect(planId({ heavy_loop: { policy: "full_regen" } })).toBe("heavy_loop");
    expect(planParams({ slam_loop: { t_slam: 2 } })).toEqual({ t_slam: 2 });
    expect(makePlan("light_loop", {})).toBe("light_loop");
    expect(makePlan("heavy_loop", { policy: "back_to_back", heavy_cancel: undefined })).toEqual({ heavy_loop: { policy: "back_to_back" } });
    expect(makePlan("build_spend", {})).toEqual({ build_spend: {} });
  });
});

describe("conditions (row 23)", () => {
  it("maps overrides to kinds and back", () => {
    expect(overrideKind(undefined)).toBe("default");
    expect(overrideKind({ force: true })).toBe("on");
    expect(overrideKind({ force: false })).toBe("off");
    expect(overrideKind({ stacks: 3 })).toBe("stacks");
    expect(overrideKind({ uptime: { u: 0.2 } })).toBe("uptime");
    expect(makeOverride("default", { force: true })).toBeNull();
    expect(makeOverride("stacks", { stacks: 4 })).toEqual({ stacks: 4 });
    expect(makeOverride("uptime", undefined)).toEqual({ uptime: { u: 0.5 } });
    expect(uptimeWithStacks(0.4, Number.NaN)).toEqual({ u: 0.4 });
    expect(uptimeWithStacks(0.4, 2.6)).toEqual({ u: 0.4, stacks: 3 });
  });
  it("lists overrides of effects the report no longer has, so they can be removed", async () => {
    expect(orphanedOverrides({ "/A#0": { force: true }, "/B#0": { stacks: 2 } }, [{ effect: "/A#0" } as ConditionView])).toEqual(["/B#0"]);
    useAppStore.getState().setOverride("/Gone#0", { force: false });
    renderWithProviders(<ConditionsControl schema={mockSchema().conditions} conditions={[]} />);
    expect(screen.getByTestId("orphaned-overrides").textContent).toContain("/Gone#0");
    await userEvent.click(screen.getByRole("button", { name: "Remove the override of /Gone#0" }));
    expect(useAppStore.getState().doc.scenario.conditions.overrides).toEqual({});
  });
  it("switches the mode and lists the report's effects", async () => {
    const c: ConditionView = { effect: "/Mod#0", item: 3330, class: ["b"], treatment: "on", value: 1 };
    renderWithProviders(<ConditionsControl schema={mockSchema().conditions} conditions={[c]} />);
    expect(screen.getByRole("radio", { name: "All at maximum" }).getAttribute("aria-checked")).toBe("true");
    await userEvent.click(screen.getByRole("radio", { name: "Simulated" }));
    expect(useAppStore.getState().doc.scenario.conditions.mode).toBe("simulated");
    expect(screen.getAllByText("/Mod#0").length).toBeGreaterThan(0);
    expect(screen.getByText("Triggered")).toBeTruthy();
  });
});

describe("custom stats (row 21)", () => {
  it("groups every stat, unknown ids under other", () => {
    for (const s of mockSchema().custom_stats) expect(CUSTOM_GROUPS).toContain(customGroup(s.id));
    expect(customGroup("crit_chance")).toBe("crit");
    expect(customGroup("brand_new")).toBe("other");
  });
  it("edits a value, writes a T-11 alias to its toggle (M-18), and resets all", async () => {
    const stats: CustomStatSchema[] = [
      { id: "crit_chance", key: 1, label: "custom.crit_chance", unit: "number", min: -100, max: 1000, inspiration_key: "crit_chance" },
      { id: "abilityCombo", key: 2, label: "custom.abilityCombo", unit: "number", min: 0, max: 12, inspiration_key: "abilityCombo", toggle: "T-11" },
    ];
    renderWithProviders(<CustomStatsDialog stats={stats} isOpen onOpenChange={() => undefined} />);
    const dialog = screen.getByRole("dialog");
    const cc = within(dialog).getByRole("textbox", { name: "Critical chance" });
    await userEvent.type(cc, "25");
    await userEvent.tab();
    expect(useAppStore.getState().doc.scenario.custom.crit_chance).toBe(25);
    const combo = within(dialog).getByRole("textbox", { name: "Ability combo" });
    await userEvent.type(combo, "4");
    await userEvent.tab();
    expect(useAppStore.getState().doc.scenario.toggles.ability_combo).toBe(4);
    expect(useAppStore.getState().doc.scenario.custom.abilityCombo).toBeUndefined();
    await userEvent.click(within(dialog).getByRole("button", { name: "Reset all" }));
    expect(useAppStore.getState().doc.scenario.custom).toEqual({});
    expect(useAppStore.getState().doc.scenario.toggles.ability_combo).toBeNull();
  });
});

describe("buffs", () => {
  const roar = { key: 3600, default_caster: "ally", params: [{ key: "value", kind: "percent", default: 0.3, label: "param.value" }] } as unknown as BuffSchema;
  it("switches a buff on with its parameter defaults", () => {
    expect(defaultParams(roar.params)).toEqual({ value: 0.3 });
    expect(defaultParams([])).toBeUndefined();
  });
  it("reads the caster with the schema default and an ally's Strength", () => {
    expect(casterOf(undefined, roar)).toBe("ally");
    expect(casterOf({ buff: 3600, caster: "self" }, roar)).toBe("self");
    expect(allyStrength({ ally: { strength: 2.5 } })).toBe(2.5);
    expect(allyStrength("self")).toBe(1);
    expect(allyDuration({ ally: { strength: 1, duration: 1.4 } })).toBe(1.4);
  });
  it("offers T-13 Roar's caster (T-37) although its values are final; T-14 … T-16 stay self-cast", () => {
    const b = (x: Partial<BuffSchema>) => ({ strength_scaled: false, duration_scaled: false, default_caster: "self", ...x }) as BuffSchema;
    expect(hasCasterChoice(b({ toggle: "T-13", default_caster: "ally" }))).toBe(true);
    for (const id of ["T-14", "T-15", "T-16"]) expect(hasCasterChoice(b({ toggle: id, strength_scaled: true }))).toBe(false);
    expect(hasCasterChoice(b({ strength_scaled: true }))).toBe(true);
    expect(hasCasterChoice(b({}))).toBe(false);
    const roarT13 = b({ toggle: "T-13", default_caster: "ally" });
    expect(casterValue(roarT13, "self", undefined)).toBe("self");
    expect(casterValue(roarT13, "ally", "self")).toBeUndefined();
    expect(casterValue(b({ duration_scaled: true }), "ally", undefined)).toEqual({ ally: { strength: 1, duration: 1 } });
  });
  it("switches T-13 Roar to self-cast and back to the ally default", async () => {
    const roarT13 = {
      key: 3600,
      id: "roar",
      name: "Roar",
      group: "ability",
      toggle: "T-13",
      strength_scaled: false,
      duration_scaled: false,
      default_caster: "ally",
      subsumable: true,
      params: [],
    } as unknown as BuffSchema;
    renderWithProviders(<BuffsPanel buffs={[roarT13]} />);
    await userEvent.click(screen.getByRole("switch", { name: "Roar" }));
    expect(screen.getByRole("radio", { name: "Ally" }).getAttribute("aria-checked") ?? "").not.toBe("false");
    expect(screen.queryByRole("textbox", { name: "Ally's Ability Strength" })).toBeNull();
    await userEvent.click(screen.getByRole("radio", { name: "Self" }));
    expect(useAppStore.getState().doc.scenario.buffs.find((x) => x.buff === 3600)?.caster).toBe("self");
    await userEvent.click(screen.getByRole("radio", { name: "Ally" }));
    expect(useAppStore.getState().doc.scenario.buffs.find((x) => x.buff === 3600)?.caster).toBeUndefined();
  });
});

describe("i18n coverage", () => {
  const messages = EN_MESSAGES as Record<string, string>;
  it("has a message for every toggle, option, custom-stat, view and condition-class key of the full schema", () => {
    const s = mockSchema();
    const keys = [
      ...s.toggles.flatMap((t) => [t.label, t.help, ...(t.control.options ?? []).map((o) => o.label)]),
      ...s.custom_stats.map((c) => c.label),
      ...s.views.flatMap((v) => [v.label, v.help]),
      ...s.conditions.classes.flatMap((c) => [c.label, c.help]),
    ];
    expect(keys.filter((k) => typeof messages[k] !== "string")).toEqual([]);
  });
});
