// PAR-03 (frontend.md §6 row 3; 07 §8.1, E-7.0b): melee stance slot and the stance combo selector; stanceless weapons
// show the default combo; the combo is saved in the share code (the inspiration does not).
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, newDocument, openBuild } from "./_loadout";

test.describe("PAR-03 stance and combo", () => {
  test("installs a stance, picks a combo and saves it in the code", async ({ page }) => {
    await openBuild(page, newDocument(K.nikana, K.lancer));
    const section = page.getByTestId("stance-section");
    await expect(section.getByTestId("combo-default")).toContainText("default combo");
    await section.getByRole("button", { name: /Stance slot/ }).click();
    const sheet = page.getByRole("dialog", { name: "Choose for Stance slot" });
    await sheet.getByRole("option", { name: /Blind Justice/ }).click();
    await expect(sheet).toBeHidden();
    await expect(section.getByRole("button", { name: /Stance slot/ })).toContainText("Blind Justice");

    await section.getByRole("button", { name: /Combo/ }).click();
    const options = page.getByRole("listbox").getByRole("option");
    await expect(options.first()).toContainText("(stance)");
    await page.getByRole("option", { name: /Forward block/ }).click();
    await expectUrlDoc(page, (d) => d.build.stance_combo === "forward_block" && d.build.slots.some((s) => s.slot === "stance"));

    // The melee plan (T-30) sits with the stance and keeps its parameters in the code too.
    await section.getByRole("button", { name: /plan/i }).click();
    await page.getByRole("option", { name: /Heavy/ }).first().click();
    await expectUrlDoc(page, (d) => JSON.stringify(d.scenario.toggles.melee_plan) === JSON.stringify({ heavy_loop: { policy: "full_regen" } }));
    await expectAxeClean(page, "stance and combo");
  });

  test("a weapon without a stance uses its default combo", async ({ page }) => {
    await openBuild(page, newDocument(K.machete, K.lancer));
    await expect(page.getByTestId("combo-default")).toBeVisible();
    await expect(page.getByTestId("stance-section").getByRole("button", { name: /Stance slot/ })).toContainText("Accepts a stance");
    await expectAxeClean(page, "stanceless");
  });
});
