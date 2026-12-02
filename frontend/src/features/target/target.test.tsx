// The target feature: enemy search and defaults (row 17, 05 §4.1 / M-7), the options panel's toggle selection and
// schema-driven rendering (AD-17, row 20), melee plans (T-30), condition overrides (row 23), custom-stat groups and
// aliases (row 21, M-18), buff picks and casters (T-37), and i18n coverage of every label key the panels name.
import { beforeEach, describe, expect, it } from "vitest";
import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { BuffSchema, Catalog, ConditionView, CustomStatSchema, EnemyDetail, ToggleSchema } from "../../api/generated";
import { renderWithProviders } from "../../test/render";
import { useAppStore } from "../../state/store";
import { newDocument } from "../../state/defaults";
import { EN_MESSAGES } from "../../i18n/I18nProvider";
import { mockSchema } from "../../mocks/extra/T31";
import { enemyDefaults, groupEnemies } from "./EnemyPicker";
import { groupToggles, isOptionsToggle, OptionsPanel } from "./OptionsPanel";
import { makePlan, planId, planParams } from "./customControls";
import { ConditionsControl, makeOverride, overrideKind } from "./ConditionsControl";
import { CUSTOM_GROUPS, customGroup, CustomStatsDialog } from "./CustomStatsDialog";
import { allyStrength, casterOf, defaultParams } from "./BuffsPanel";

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
