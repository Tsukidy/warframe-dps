// PAR-06 (frontend.md §6 row 6; 09 §13, E-9.60): the Incarnon Genesis switch and the evolution tiles II-V with their
// perk popovers; perks are saved in the code and cleared by a weapon switch (frontend.md §5).
import { test, expect, expectAxeClean } from "../fixtures";
import type { Page } from "@playwright/test";
import { K, expectUrlDoc, newDocument, openBuild } from "./_loadout";

async function pickPerk(page: Page, tier: "II" | "III" | "IV", perk: string) {
  await page.getByTestId("incarnon-track").getByRole("button", { name: new RegExp(`Evolution ${tier}\\b`) }).click();
  const dialog = page.getByRole("dialog", { name: `Evolution ${tier}` });
  await expect(dialog.getByRole("radio").first()).toBeVisible();
  await dialog.getByText(perk, { exact: true }).click();
  await expect(dialog).toBeHidden();
}

test.describe("PAR-06 Incarnon evolutions", () => {
  test("picks perks per evolution, switches the Genesis and clears perks on a weapon switch", async ({ page }) => {
    await openBuild(page, newDocument(K.furis, K.lancer));
    const track = page.getByTestId("incarnon-track");
    await expect(track.getByRole("switch", { name: "Incarnon Genesis installed" })).toBeChecked();
    await pickPerk(page, "II", "Stormburst");
    await pickPerk(page, "IV", "Elemental Balance");
    await expect(track.getByRole("button", { name: /Evolution II\b/ })).toContainText("Stormburst");
    await expectUrlDoc(page, (d) => {
      const s = d.build.slots;
      return (
        s.some((e) => e.slot === "inc2" && "perk" in e.content && e.content.perk.index === 1) &&
        s.some((e) => e.slot === "inc4" && "perk" in e.content && e.content.perk.index === 2)
      );
    });
    // (The switch input is visually hidden; its label takes the click, as for a pointer user.)
    await track.getByText("Incarnon Genesis installed", { exact: true }).click();
    await expect(track.getByRole("switch", { name: "Incarnon Genesis installed" })).not.toBeChecked();
    await expectUrlDoc(page, (d) => d.build.weapon_item?.genesis_installed === false);
    await expectAxeClean(page, "incarnon");

    // Choosing "No perk" empties the evolution.
    await pickPerk(page, "IV", "No perk");
    await expectUrlDoc(page, (d) => !d.build.slots.some((e) => e.slot === "inc4"));

    const box = page.getByRole("combobox", { name: "Weapon" });
    await box.fill("braton");
    await page.getByRole("option", { name: /Braton Prime/ }).click();
    await expect(page.getByTestId("incarnon-track")).toBeHidden();
    await expectUrlDoc(page, (d) => d.build.weapon === K.braton && !d.build.slots.some((e) => e.slot.startsWith("inc")));
  });
});
