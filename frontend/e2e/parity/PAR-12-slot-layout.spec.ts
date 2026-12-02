// PAR-12 (frontend.md §6 row 12; 09 §2.2): 8 mod slots + exilus + arcane from the weapon's slot layout; melee adds the
// stance. Two arcanes on arch-guns: the mini fixture has no arch-gun, so that case is a component test
// (src/features/loadout/LoadoutPane.test.tsx "shows two arcane slots on an arch-gun layout").
import { test, expect, expectAxeClean } from "../fixtures";
import { K, newDocument, openBuild } from "./_loadout";

test("PAR-12 slot layout per weapon", async ({ page }) => {
  await openBuild(page, newDocument(K.braton, K.lancer));
  const grid = page.getByTestId("mod-grid");
  await expect(grid.getByRole("row")).toHaveCount(9);
  await expect(grid.getByRole("row").filter({ hasText: "Accepts weapon mods" })).toHaveCount(8);
  await expect(grid.getByRole("row").filter({ hasText: "Accepts exilus mods" })).toHaveCount(1);
  await expect(page.getByTestId("arcane-slots").getByRole("button", { name: /Arcane slot/ })).toHaveCount(1);
  await expect(page.getByTestId("stance-section")).toHaveCount(0);
  await expectAxeClean(page, "rifle layout");

  await openBuild(page, newDocument(K.nikana, K.lancer));
  await expect(page.getByTestId("mod-grid").getByRole("row")).toHaveCount(9);
  await expect(page.getByTestId("stance-section").getByRole("button", { name: /Stance slot/ })).toBeVisible();
  await expect(page.getByTestId("arcane-slots").getByRole("button", { name: /Arcane slot/ })).toHaveCount(1);
});
