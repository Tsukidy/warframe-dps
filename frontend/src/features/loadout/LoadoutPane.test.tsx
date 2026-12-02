// Loadout components against the MSW mocks of the mini fixture (frontend.md §4; testing.md §8): weapon search and the
// legality-aware switch with its undoable toast, the mod grid's keyboard actions and menu, the picker (blocked items
// with reasons, set badges, rank), variant controls, stance and combo, Incarnon perks, arcanes, the riven editor and
// the warframe panel.
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it } from "vitest";
import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { http, HttpResponse } from "msw";
import { mockServer } from "../../mocks/node";
import { renderWithProviders } from "../../test/render";
import { useAppStore } from "../../state/store";
import { newDocument } from "../../state/defaults";
import { usePrefsStore } from "../../state/prefs";
import type { CalcInput, WeaponDetail } from "../../api/generated";
import { weaponDetailT30 } from "../../mocks/extra/T30";
import { LoadoutPane } from "./LoadoutPane";
import { searchWeapons } from "./WeaponPicker";
import { ArcaneSlots } from "./ArcaneSlots";
import { rowsToTraits, traitChoices } from "./RivenEditor";
import { legalKeep } from "./weaponSwitch";
import { catalog } from "../../mocks/fixtures";
import { renderWithProviders as render } from "../../test/render";

// MSW 3 names the strict option `onUnhandledFrame` (as src/mocks/handlers.test.ts uses it).
beforeAll(() => mockServer.listen({ onUnhandledFrame: "error" }));
afterAll(() => mockServer.close());
afterEach(() => mockServer.resetHandlers());

function start(doc: CalcInput) {
  useAppStore.getState().replaceDoc(doc, { record: false });
  useAppStore.getState().setUi({ autoMc: false });
}

const BRATON = 1204;
const NIKANA = 1400;
const LANCER = 9001;

beforeEach(() => {
  usePrefsStore.getState().setPrefs({ collapsed: {} });
});

describe("weapon search", () => {
  const rows = catalog().weapons.map((w) => ({ w, slot: w.slot, cls: w.class }));

  it("matches substrings of names and classes, then fuzzy", () => {
    expect(searchWeapons(rows, "brat").map((w) => w.name)).toEqual(["Braton Prime"]);
    // Substring matches (class "Bow") come first, fuzzy ones after.
    expect(searchWeapons(rows, "bow").map((w) => w.name).slice(0, 2).sort()).toEqual(["Lenz", "Paris"]);
    expect(searchWeapons(rows, "bratn").map((w) => w.name)).toContain("Braton Prime");
  });

  it("picks a weapon with the keyboard and keeps the mods that stay legal", async () => {
    const doc = newDocument(BRATON, LANCER);
    doc.build.slots = [
      { slot: "gen0", content: { item: { item: 3301 } } }, // Serration (rifle)
      { slot: "gen1", content: { item: { item: 3330 } } }, // Pressure Point (melee)
    ];
    start(doc);
    renderWithProviders(<LoadoutPane />);
    const input = await screen.findByRole("combobox", { name: "Weapon" });
    await waitFor(() => expect((input as HTMLInputElement).value).toBe("Braton Prime"));
    await userEvent.clear(input);
    await userEvent.type(input, "nikana");
    const option = await screen.findByRole("option", { name: /Nikana Prime/ });
    expect(option).toBeTruthy();
    await userEvent.keyboard("{ArrowDown}{Enter}");
    await waitFor(() => expect(useAppStore.getState().doc.build.weapon).toBe(NIKANA));
    // Serration does not fit a melee weapon: dropped; Pressure Point stays.
    expect(useAppStore.getState().doc.build.slots.map((s) => s.slot)).toEqual(["gen1"]);
    const toast = await screen.findByTestId("loadout-toast");
    expect(toast.textContent).toContain("1 item does not fit Nikana Prime");
    expect(toast.textContent).toContain("Serration");
    await userEvent.click(within(toast).getByRole("button", { name: "Undo" }));
    expect(useAppStore.getState().doc.build.weapon).toBe(BRATON);
    expect(useAppStore.getState().doc.build.slots).toHaveLength(2);
  });

  it("asks the candidates route per occupied weapon slot and keeps warframe slots", async () => {
    const doc = newDocument(NIKANA, LANCER);
    doc.build.slots = [
      { slot: "gen0", content: { item: { item: 3330 } } },
      { slot: "fgen0", content: { item: { item: 3325 } } },
      { slot: "gen2", content: { riven: { class: "melee", traits: [] } } },
    ];
    const keep = await legalKeep(doc, catalog().weapons.find((w) => w.key === BRATON) as never);
    expect(doc.build.slots.map((e) => keep(e))).toEqual([false, true, false]);
  });
});

describe("mod grid", () => {
  it("moves mods with Ctrl+Arrow, removes with Delete, and lists the menu actions", async () => {
    const doc = newDocument(BRATON, LANCER);
    doc.build.slots = [{ slot: "gen0", content: { item: { item: 3301 } } }];
    start(doc);
    renderWithProviders(<LoadoutPane />);
    const grid = await screen.findByRole("grid", { name: "Mods of Braton Prime" });
    const row = await within(grid).findByRole("row", { name: /Serration/ });
    fireEvent.keyDown(row, { key: "ArrowRight", ctrlKey: true });
    expect(useAppStore.getState().doc.build.slots[0]?.slot).toBe("gen1");
    const moved = await within(grid).findByRole("row", { name: /Serration/ });
    fireEvent.keyDown(moved, { key: "ArrowDown", ctrlKey: true });
    expect(useAppStore.getState().doc.build.slots[0]?.slot).toBe("gen3");

    await userEvent.click(within(grid).getByRole("button", { name: "Actions for Serration" }));
    const menu = await screen.findByRole("menu");
    expect(within(menu).getByRole("menuitem", { name: "Remove" })).toBeTruthy();
    expect(within(menu).getByRole("menuitem", { name: /Move to/ })).toBeTruthy();
    expect(within(menu).getByRole("menuitem", { name: /Rank/ })).toBeTruthy();
    await userEvent.keyboard("{Escape}");

    const again = await within(grid).findByRole("row", { name: /Serration/ });
    fireEvent.keyDown(again, { key: "Delete" });
    expect(useAppStore.getState().doc.build.slots).toEqual([]);
  });

  it("opens the picker with blocked items and their reasons, then places and ranks an item", async () => {
    const doc = newDocument(BRATON, LANCER);
    doc.build.slots = [{ slot: "gen0", content: { item: { item: 3301 } } }];
    start(doc);
    renderWithProviders(<LoadoutPane />);
    const grid = await screen.findByRole("grid", { name: "Mods of Braton Prime" });
    const empty = (await within(grid).findAllByRole("row")).find((r) => r.textContent?.includes("Empty")) as HTMLElement;
    await userEvent.click(within(empty).getByText("Empty"));
    const sheet = await screen.findByRole("dialog", { name: "Choose for Mod slot 2" });
    const list = await within(sheet).findByRole("listbox", { name: "Items" });
    const serration = within(list).getByRole("option", { name: /Serration/ });
    expect(serration.getAttribute("aria-disabled")).toBe("true");
    expect(serration.textContent).toContain("Not allowed: Serration is equipped twice.");
    const melee = within(list).getByRole("option", { name: /Pressure Point/ });
    expect(melee.textContent).toContain("is for another weapon type");
    const vig = within(list).getByRole("option", { name: /Vigilante Armaments/ });
    expect(vig.textContent).toContain("Vigilante Set 0/6");
    await userEvent.click(within(list).getByRole("option", { name: /Point Strike/ }));
    await waitFor(() => expect(useAppStore.getState().doc.build.slots.map((s) => s.slot)).toEqual(["gen0", "gen1"]));

    // Rank through the picker of the filled slot.
    const filled = await within(grid).findByRole("row", { name: /Point Strike/ });
    await userEvent.click(within(filled).getByText("Point Strike"));
    const sheet2 = await screen.findByRole("dialog", { name: "Choose for Mod slot 2" });
    const rank = within(sheet2).getByRole("textbox", { name: "Rank" });
    await userEvent.clear(rank);
    await userEvent.type(rank, "3{Enter}");
    await waitFor(() => {
      const e = useAppStore.getState().doc.build.slots.find((s) => s.slot === "gen1");
      expect(e && "item" in e.content ? e.content.item.rank : undefined).toBe(3);
    });
  });
});

describe("variants, stance and Incarnon", () => {
  it("edits the progenitor element and clamps the value to 25-60 %", async () => {
    start(newDocument(1205, LANCER));
    renderWithProviders(<LoadoutPane />);
    const value = await screen.findByRole("textbox", { name: "Progenitor bonus in percent" });
    await userEvent.clear(value);
    await userEvent.type(value, "31.5{Enter}");
    await waitFor(() => expect(useAppStore.getState().doc.build.variant.progenitor).toEqual({ element: "IMP", v10: 315 }));
    await userEvent.clear(value);
    await userEvent.type(value, "70{Enter}");
    await waitFor(() => expect(useAppStore.getState().doc.build.variant.progenitor?.v10).toBe(600));
    await userEvent.click(screen.getByRole("button", { name: /Progenitor element/ }));
    await userEvent.click(await screen.findByRole("option", { name: "Radiation" }));
    expect(useAppStore.getState().doc.build.variant.progenitor).toEqual({ element: "RAD", v10: 600 });
  });

  it("chooses kitgun and zaw parts", async () => {
    start(newDocument(1600, LANCER));
    const { unmount } = renderWithProviders(<LoadoutPane />);
    await userEvent.click(await screen.findByRole("button", { name: /Grip/ }));
    await userEvent.click(await screen.findByRole("option", { name: "Haymaker" }));
    await waitFor(() => expect(useAppStore.getState().doc.build.variant.kitgun).toEqual({ grip: 6101, loader: 6200 }));
    unmount();
    start(newDocument(1601, LANCER));
    renderWithProviders(<LoadoutPane />);
    await userEvent.click(await screen.findByRole("button", { name: /Link/ }));
    await userEvent.click(await screen.findByRole("option", { name: "Jai" }));
    await waitFor(() => expect(useAppStore.getState().doc.build.variant.zaw).toEqual({ grip: 6400, link: 6500 }));
  });

  it("shows the stance's combos and the melee plan", async () => {
    const doc = newDocument(NIKANA, LANCER);
    doc.build.slots = [{ slot: "stance", content: { item: { item: 3370 } } }];
    start(doc);
    renderWithProviders(<LoadoutPane />);
    await userEvent.click(await screen.findByRole("button", { name: /Combo/ }));
    await userEvent.click(await screen.findByRole("option", { name: /Forward block \(stance\)/ }));
    expect(useAppStore.getState().doc.build.stance_combo).toBe("forward_block");
    await userEvent.click(screen.getByRole("button", { name: /Melee plan|Melee attack plan/ }));
    const plans = await screen.findByRole("listbox");
    await userEvent.click(within(plans).getByRole("option", { name: /Heavy/ }));
    expect(useAppStore.getState().doc.scenario.toggles.melee_plan).toEqual({ heavy_loop: { policy: "full_regen" } });
  });

  it("picks an Incarnon perk per evolution and switches the Genesis off", async () => {
    start(newDocument(1300, LANCER));
    renderWithProviders(<LoadoutPane />);
    await userEvent.click(await screen.findByRole("button", { name: /Evolution III/ }));
    await userEvent.click(await screen.findByRole("radio", { name: /Extended Volley/ }));
    expect(useAppStore.getState().doc.build.slots).toEqual([{ slot: "inc3", content: { perk: { index: 1 } } }]);
    await userEvent.click(screen.getByRole("switch", { name: "Incarnon Genesis installed" }));
    expect(useAppStore.getState().doc.build.weapon_item?.genesis_installed).toBe(false);
  });

  it("shows two arcane slots on an arch-gun layout", () => {
    const d = weaponDetailT30(BRATON) as WeaponDetail;
    render(<ArcaneSlots detail={{ ...d, slot_layout: { ...d.slot_layout, arcane_slots: 2 } }} />);
    expect(screen.getAllByRole("button", { name: /Arcane slot/ })).toHaveLength(2);
  });
});

describe("polarities and capacity", () => {
  it("shows the report's capacity and edits rank, Catalyst, polarities, capacity mode and Forma types", async () => {
    const doc = newDocument(BRATON, LANCER);
    doc.build.slots = [{ slot: "gen0", content: { item: { item: 3301 } } }]; // Serration: drain 4 + rank 10
    start(doc);
    usePrefsStore.getState().setPrefs({ collapsed: { "loadout.polarity": false } });
    renderWithProviders(<LoadoutPane />);
    const bar = await screen.findByTestId("capacity-bar");
    await waitFor(() => expect(bar.textContent).toContain("14 / 60"), { timeout: 3000 });
    expect(bar.textContent).toContain("No Forma needed");
    expect(screen.getByRole("meter", { name: "Capacity" }).getAttribute("aria-valuenow")).toBe("14");

    const editor = screen.getByTestId("polarity-editor");
    await userEvent.click(within(editor).getByRole("button", { name: /Mod slot 1/ }));
    await userEvent.click(await screen.findByRole("option", { name: "Naramon" }));
    expect(useAppStore.getState().doc.build.weapon_item?.polarities).toEqual({ gen0: "naramon" });
    await userEvent.click(within(editor).getByRole("button", { name: /Exilus slot/ }));
    await userEvent.click(await screen.findByRole("option", { name: "No polarity" }));
    expect(useAppStore.getState().doc.build.weapon_item?.polarities).toEqual({ gen0: "naramon", exilus: null });
    await userEvent.click(within(editor).getByRole("switch", { name: "Orokin Catalyst" }));
    expect(useAppStore.getState().doc.build.weapon_item?.catalyst).toBe(false);

    // The T-35 control is labelled by the toggle's own message ("Capacity"); its value shows "Any Forma".
    await userEvent.click(screen.getByRole("button", { name: /Any Forma/ }));
    await userEvent.click(await screen.findByRole("option", { name: "Forma budget" }));
    expect(useAppStore.getState().doc.scenario.toggles.capacity).toEqual({ budget: 1 });
    await userEvent.click(screen.getByRole("checkbox", { name: "Umbra Forma" }));
    expect(useAppStore.getState().doc.scenario.toggles.forma_types).toEqual(["forma", "omni", "stance", "aura"]);
    await userEvent.click(screen.getByRole("checkbox", { name: "Umbra Forma" }));
    expect(useAppStore.getState().doc.scenario.toggles.forma_types).toBeUndefined();
  });
});

describe("riven editor", () => {
  it("limits trait choices to the class, unused traits and three base elements", () => {
    const all = [
      { id: "heat", label: "", unit: "percent" as const, classes: ["rifle" as const], element: "HEA" as const },
      { id: "cold", label: "", unit: "percent" as const, classes: ["rifle" as const], element: "COL" as const },
      { id: "electricity", label: "", unit: "percent" as const, classes: ["rifle" as const], element: "ELE" as const },
      { id: "toxin", label: "", unit: "percent" as const, classes: ["rifle" as const], element: "TOX" as const },
      { id: "range", label: "", unit: "absolute" as const, classes: ["melee" as const] },
    ];
    const rows = [
      { trait: "heat", shown: 90 },
      { trait: "cold", shown: 90 },
      { trait: "electricity", shown: 90 },
      { trait: "", shown: Number.NaN },
    ];
    expect(traitChoices(all, "rifle", rows, 3).map((t) => t.id)).toEqual([]);
    expect(traitChoices(all, "rifle", rows, 0).map((t) => t.id)).toEqual(["heat", "toxin"]);
    const byId = new Map(all.map((t) => [t.id, t]));
    expect(rowsToTraits([{ trait: "heat", shown: 90 }, { trait: "", shown: 1 }], byId)).toEqual([{ trait: "heat", value: 0.9 }]);
  });

  it("builds a riven from card values and shows the legal ranges of the report", async () => {
    const doc = newDocument(BRATON, LANCER);
    start(doc);
    renderWithProviders(<LoadoutPane />);
    const grid = await screen.findByRole("grid", { name: "Mods of Braton Prime" });
    await userEvent.click(within((await within(grid).findAllByRole("row"))[0] as HTMLElement).getByText("Empty"));
    await userEvent.click(await screen.findByRole("button", { name: "Add a riven" }));
    const editor = await screen.findByTestId("riven-editor");
    expect(editor.textContent).toContain("Riven class: Rifle");
    await userEvent.click(within(editor).getByRole("button", { name: "Add a stat" }));
    await userEvent.click(within(editor).getByRole("button", { name: /Choose a stat/ }));
    await userEvent.click(await screen.findByRole("option", { name: /Critical damage/ }));
    const value = within(editor).getByRole("textbox", { name: "Value on the card" });
    await userEvent.type(value, "120{Tab}");
    expect(within(screen.getByTestId("riven-card")).getByText("+120%")).toBeTruthy();
    await userEvent.click(within(editor).getByRole("button", { name: "Save riven" }));
    const e = useAppStore.getState().doc.build.slots.find((s) => s.slot === "gen0");
    expect(e?.content).toEqual({ riven: { class: "rifle", traits: [{ trait: "critical_damage", value: 1.2 }] } });

    // Reopen: the report's legal range (synthetic in the mock) is shown in card units.
    const row = await within(grid).findByRole("row", { name: /Riven/ });
    await userEvent.click(within(row).getByText("Riven"));
    await userEvent.click(await screen.findByRole("button", { name: "Edit the riven" }));
    const range = await screen.findByTestId("riven-range");
    expect(range.textContent).toMatch(/Legal range: \+108% to \+132%/);
  });
});

describe("warframe panel", () => {
  it("remembers the collapsed state and shows two aura slots on Jade", async () => {
    const doc = newDocument(BRATON, LANCER);
    doc.build.warframe = { frame: 8001 };
    start(doc);
    renderWithProviders(<LoadoutPane />);
    const trigger = await screen.findByRole("button", { name: /Warframe/ });
    expect(trigger.getAttribute("aria-expanded")).toBe("false");
    await userEvent.click(trigger);
    expect(usePrefsStore.getState().prefs.collapsed["loadout.frame"]).toBe(false);
    const auras = await screen.findByRole("region", { name: "Aura" });
    expect(within(auras).getAllByRole("button", { name: /Aura slot/ })).toHaveLength(2);
    expect(within(screen.getByRole("region", { name: "Archon shards" })).getAllByRole("button", { name: /Archon shard/ })).toHaveLength(5);
    expect(screen.getByRole("grid", { name: "Warframe mods" })).toBeTruthy();
  });

  it("puts a shard with its Tauforged switch", async () => {
    start(newDocument(BRATON, LANCER));
    usePrefsStore.getState().setPrefs({ collapsed: { "loadout.frame": false } });
    renderWithProviders(<LoadoutPane />);
    await userEvent.click(await screen.findByRole("button", { name: /Archon shard 1/ }));
    const sheet = await screen.findByRole("dialog", { name: "Choose for Archon shard 1" });
    await userEvent.click(await within(sheet).findByRole("option", { name: /Toxin Status Damage/ }));
    await waitFor(() =>
      expect(useAppStore.getState().doc.build.slots).toEqual([{ slot: "shard0", content: { shard: { item: 3452, tauforged: false } } }]),
    );
    await userEvent.click(await screen.findByRole("button", { name: /Archon shard 1/ }));
    const sheet2 = await screen.findByRole("dialog", { name: "Choose for Archon shard 1" });
    await userEvent.click(within(sheet2).getByRole("switch", { name: "Tauforged" }));
    expect(useAppStore.getState().doc.build.slots[0]?.content).toEqual({ shard: { item: 3452, tauforged: true } });
  });

  it("shows violations of the report on the slot", async () => {
    mockServer.use(
      http.post("/api/calc", () =>
        HttpResponse.json({
          data_version: "x",
          code: "wfd1-mock-x",
          weapon: { attacks: [], extra: {} },
          enemy: { level: 1, pools: { OG: 0, SH: 0, HP: 0 }, armor0: 0, armor_eff: 0, dr: 0, innate_dr: { OG: 0, SH: 0, HP: 0 }, immune: [], faction_mods: {}, party: 1 },
          attacks: [],
          groups: [],
          conditions: [],
          touched_rows: [],
          violations: [{ key: "dup.mod", severity: "illegal", slots: ["gen0"], args: { item: 3301 } }],
          warnings: [],
          timing_us: 1,
        }),
      ),
    );
    const doc = newDocument(BRATON, LANCER);
    doc.build.slots = [{ slot: "gen0", content: { item: { item: 3301 } } }];
    start(doc);
    renderWithProviders(<LoadoutPane />);
    const grid = await screen.findByRole("grid", { name: "Mods of Braton Prime" });
    await waitFor(() => expect(within(grid).getByText("Serration is equipped twice.")).toBeTruthy(), { timeout: 3000 });
  });
});
