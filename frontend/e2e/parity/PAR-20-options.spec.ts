// PAR-20 (frontend.md §6 row 20 and its option table): every "additional option" of the inspiration is a control of
// the options or buffs panel, rendered from the schema; the hidden weak-point option (T-21) is under Advanced.
import { test, expect, expectAxeClean } from "../fixtures";
import { E, W, doc, expectDoc, flip, openBuild, target } from "./t31-helpers";

test("PAR-20 every additional option has a control", async ({ page }) => {
  await openBuild(page, doc(W.machete, E.lancer));
  const pane = target(page);
  const options = pane.getByTestId("options-panel");
  // T-06 Viral, T-20 Strength, T-03 hit location, T-07 armor strip, T-08 stealth, T-09 heavy, T-10 light combo,
  // T-12 sniper combo, T-04 CO multiplicative, T-27 distance, T-30 melee plan; T-11 needs an exalted weapon.
  for (const id of ["T-03", "T-04", "T-06", "T-07", "T-08", "T-09", "T-10", "T-12", "T-20", "T-27", "T-30", "T-34"]) {
    await expect(options.locator(`[data-toggle="${id}"]`), id).toHaveCount(1);
  }
  await expect(options.getByRole("textbox", { name: "Ability Strength" })).toHaveValue("100.0%");
  // Advanced: T-05 manual status count, T-21 hidden weak-point crit, T-33 Strength mode.
  await expect(options.locator('[data-toggle="T-21"]')).toHaveCount(0);
  await flip(options.getByRole("switch", { name: "Show advanced options" }));
  for (const id of ["T-05", "T-21", "T-33"]) await expect(options.locator(`[data-toggle="${id}"]`), id).toHaveCount(1);

  // Hit location and CO status count write the document.
  await options.getByRole("radio", { name: "Head" }).click();
  await expectDoc(page, (d) => d.scenario.toggles.hit_location === "head", "T-03");
  await options.locator('[data-toggle="T-05"]').getByRole("radio", { name: "Manual" }).click();
  await expectDoc(page, (d) => d.scenario.toggles.co_status_count.mode === "manual", "T-05");

  // Melee plan with its parameters (T-30).
  const plan = options.locator('[data-toggle="T-30"]');
  await plan.getByRole("button", { name: /Melee plan|Auto/ }).first().click();
  await page.getByRole("option", { name: /heavy/i }).first().click();
  await expectDoc(page, (d) => JSON.stringify(d.scenario.toggles.melee_plan ?? "").includes("heavy"), "T-30");

  // Buffs: Roar, Eclipse, Xata's Whisper, Toxic Lash, Nourish, flat crit chance, Phoenix Talons (T-13 … T-19).
  const buffs = pane.getByTestId("buffs-panel");
  for (const name of ["Roar", "Eclipse", "Xata's Whisper", "Toxic Lash", "Nourish", "Flat critical chance", "Phoenix Talons"]) {
    await expect(buffs.getByRole("switch", { name, exact: true })).toHaveCount(1);
  }
  await flip(buffs.getByRole("switch", { name: "Roar", exact: true }));
  const roar = buffs.locator("[data-buff='3600']");
  await expect(roar.getByRole("textbox", { name: "Value" })).toBeVisible();
  await expectDoc(page, (d) => d.scenario.buffs.some((b) => b.buff === 3600), "Roar on");
  // T-37: Roar's caster (default ally; final values, so no ally Strength) switches to self.
  await expect(roar.getByRole("radio", { name: "Ally" })).toBeChecked();
  await expect(roar.getByRole("textbox", { name: "Ally's Ability Strength" })).toHaveCount(0);
  await roar.getByRole("radio", { name: "Self" }).click();
  await expectDoc(page, (d) => d.scenario.buffs.some((b) => b.buff === 3600 && b.caster === "self"), "Roar self-cast");
  // Eclipse (T-14) is always self-cast: no caster choice.
  await flip(buffs.getByRole("switch", { name: "Eclipse", exact: true }));
  await expect(buffs.locator("[data-buff='3601']").getByRole("radio", { name: "Ally" })).toHaveCount(0);
  // A Strength-scaled buff shows its caster: self, or an ally with their Strength.
  await flip(buffs.getByRole("switch", { name: "Roar (ally cast, Strength-scaled)" }));
  const scaled = buffs.locator("[data-buff='3614']");
  await scaled.getByRole("radio", { name: "Ally" }).click();
  await expect(scaled.getByRole("textbox", { name: "Ally's Ability Strength" })).toBeVisible();
  await expectDoc(page, (d) => d.scenario.buffs.some((b) => b.buff === 3614 && typeof b.caster === "object"), "ally caster");
  await expectAxeClean(page, "options");

  // The ability combo (T-11) appears for exalted weapons.
  await openBuild(page, doc(W.glory, E.lancer));
  await expect(target(page).locator('[data-toggle="T-11"]')).toHaveCount(1);
});
