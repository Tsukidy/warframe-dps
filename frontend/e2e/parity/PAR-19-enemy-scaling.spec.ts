// PAR-19 (frontend.md §6 row 19): the enemy panel shows the scaled enemy of the report (05 rules: health, shield,
// overguard, armor before and after strips, armor DR) and follows the level.
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, expectDoc, openBuild, target, W } from "./t31-helpers";

test("PAR-19 enemy scaling from the report", async ({ page }) => {
  await openBuild(page, doc(W.bratonPrime, E.kuvaTrokarian, (d) => (d.scenario.enemy.level = 15)));
  const readout = target(page).getByTestId("enemy-readout");
  await expect(readout).toContainText("Health");
  await expect(readout).toContainText("Overguard");
  await expect(readout).toContainText("Armor damage reduction");
  const health = readout.locator("dd").nth(1);
  const before = await health.innerText();

  const level = target(page).getByRole("textbox", { name: "Level" });
  await level.fill("150");
  await level.press("Enter");
  await expect(readout).toContainText("150");
  await expect.poll(() => health.innerText()).not.toBe(before);

  // An armor strip shows base → effective armor.
  const strip = target(page).getByRole("textbox", { name: "External armor strip" });
  await strip.fill("50");
  await strip.press("Enter");
  await expectDoc(page, (d) => Math.abs(d.scenario.toggles.armor_strip - 0.5) < 1e-9, "armor strip");
  const armorRow = readout.locator("div").filter({ has: page.locator("dt", { hasText: /^Armor$/ }) }).last();
  await expect
    .poll(async () => ((await armorRow.locator("dd").innerText()).match(/\d[\d,.]*/g) ?? []).length)
    .toBeGreaterThanOrEqual(2);
  await expectAxeClean(page, "enemy scaling");
});
