// PAR-21 (frontend.md §6 row 21): the custom stat values dialog, generated from the schema, grouped, with "Reset all".
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, expectDoc, openBuild, target, W } from "./t31-helpers";

test("PAR-21 custom stats dialog", async ({ page }) => {
  await openBuild(page, doc(W.bratonPrime, E.lancer));
  await target(page).getByRole("button", { name: "Custom stats…" }).click();
  const dialog = page.getByRole("dialog", { name: "Custom stats" });
  await expect(dialog).toBeVisible();
  for (const g of ["Damage", "Critical hits", "Status", "Weapon", "Combo", "Target"]) {
    await expect(dialog.getByRole("heading", { name: g, exact: true })).toBeVisible();
  }
  await expect(dialog.locator("[data-custom]")).toHaveCount(27);
  const cc = dialog.getByRole("textbox", { name: "Critical chance", exact: true });
  await cc.fill("50");
  await cc.press("Tab");
  await expectDoc(page, (d) => d.scenario.custom.crit_chance === 50, "custom crit chance");
  await expectAxeClean(page, "custom stats dialog");
  await dialog.getByRole("button", { name: "Reset all" }).click();
  await expectDoc(page, (d) => Object.keys(d.scenario.custom).length === 0, "reset");
  await dialog.getByRole("button", { name: "Close", exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(target(page).getByRole("button", { name: "Custom stats…" })).toBeFocused();
});
