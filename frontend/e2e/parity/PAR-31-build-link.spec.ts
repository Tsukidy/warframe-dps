// PAR-31 (frontend.md §6 row 31, §5 "URL"): the build lives in `?b=wfd1-…`; every loadout input travels in the code
// (variant, stance combo, perks, polarities, riven, warframe) and a reload restores the same build.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, modGrid, newDocument, openBuild, placeInGrid, urlDoc } from "./_loadout";

test("PAR-31 the build code holds every loadout input and survives a reload", async ({ page }) => {
  const doc = newDocument(K.nikana, K.lancer);
  doc.build.slots = [
    { slot: "stance", content: { item: { item: 3370 } } },
    { slot: "gen1", content: { riven: { class: "melee", traits: [{ trait: "critical_damage", value: 1.1 }], rank: 6 } } },
    { slot: "fgen0", content: { item: { item: 3360, params: { element: "TOX" } } } },
    { slot: "shard2", content: { shard: { item: 3451, tauforged: true } } },
  ];
  doc.build.stance_combo = "forward";
  doc.build.weapon_item = { polarities: { gen0: "naramon", exilus: null }, rank: 25 };
  doc.build.warframe = { frame: 8003, frame_complete: true };
  doc.scenario.toggles.melee_plan = { build_spend: { k: 8 } };
  await openBuild(page, doc);
  await placeInGrid(page, 0, /Pressure Point/);
  await expectUrlDoc(page, (d) => d.build.slots.some((s) => s.slot === "gen0"));
  const before = await urlDoc(page);
  expect(before.build.stance_combo).toBe("forward");
  expect(before.build.weapon_item).toEqual(doc.build.weapon_item);
  expect(before.build.warframe).toEqual(doc.build.warframe);
  expect(before.scenario.toggles.melee_plan).toEqual({ build_spend: { k: 8 } });
  expect(before.build.slots).toEqual(expect.arrayContaining(doc.build.slots));

  await page.reload();
  await expect(modGrid(page).getByRole("row", { name: /Pressure Point/ })).toBeVisible();
  await expect(modGrid(page).getByRole("row", { name: /Riven/ })).toBeVisible();
  await expect(page.getByTestId("stance-section")).toContainText("Blind Justice");
  const after = await urlDoc(page);
  expect(after.build).toEqual(before.build);
  await expectAxeClean(page, "restored build");
});
