// PAR-01 (frontend.md §6 row 1): weapon search with localized substring and fuzzy matching over names and classes,
// keyboard navigation (arrows, Enter, Escape), slot and class filter chips, images (glyph tiles without images).
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, newDocument, openBuild } from "./_loadout";

test.describe("PAR-01 weapon search", () => {
  test("finds weapons by substring, class and fuzzy query and picks one with the keyboard", async ({ page }) => {
    await openBuild(page, newDocument(K.braton, K.lancer));
    const box = page.getByRole("combobox", { name: "Weapon" });
    await expect(box).toHaveValue("Braton Prime");

    await box.fill("tor");
    const list = page.getByRole("listbox");
    await expect(list.getByRole("option", { name: /Torid/ })).toBeVisible();
    // Class names match too: "bow" lists both bows first.
    await box.fill("bow");
    await expect(list.getByRole("option").first()).toContainText(/Lenz|Paris/);
    await expect(list.getByRole("option").nth(1)).toContainText(/Lenz|Paris/);
    // A typo still finds the weapon (fuzzy).
    await box.fill("nikna prme");
    await expect(list.getByRole("option", { name: /Nikana Prime/ })).toBeVisible();
    // Glyph tiles stand in for images (images.fetch = false in tests).
    await expect(list.getByRole("option", { name: /Nikana Prime/ })).toContainText("NP");
    // (React Aria hides the page from assistive technology while the list is open; axe runs once it is closed.)

    await box.fill("telos");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await expect(box).toHaveValue("Telos Boltace");
    await expectUrlDoc(page, (d) => d.build.weapon === 1401);

    // Escape closes the list without changing the weapon.
    await box.fill("gorg");
    await expect(page.getByRole("listbox")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("listbox")).toBeHidden();
    await expect(box).toHaveValue("Telos Boltace");
    await expectUrlDoc(page, (d) => d.build.weapon === 1401);
    await expectAxeClean(page, "weapon search");
  });

  test("filters by slot and class chips", async ({ page }) => {
    await openBuild(page, newDocument(K.braton, K.lancer));
    const picker = page.getByTestId("weapon-picker");
    const box = page.getByRole("combobox", { name: "Weapon" });
    await picker.getByRole("radiogroup", { name: "Filter by slot" }).getByRole("radio", { name: "Melee" }).click();
    await box.click();
    const options = page.getByRole("listbox").getByRole("option");
    await expect(options.first()).toBeVisible();
    const names = await options.allInnerTexts();
    expect(names.join(" ")).toContain("Nikana Prime");
    expect(names.join(" ")).not.toContain("Braton");
    await page.keyboard.press("Escape");
    await picker.getByRole("radiogroup", { name: "Filter by slot" }).getByRole("radio", { name: "Primary" }).click();
    await picker.getByRole("radiogroup", { name: "Filter by class" }).getByRole("radio", { name: "Sniper" }).click();
    await box.click();
    await expect(page.getByRole("listbox").getByRole("option")).toHaveCount(1);
    await expect(page.getByRole("listbox").getByRole("option")).toContainText("Rubico");
    await page.keyboard.press("Escape");
    await expectAxeClean(page, "filters");
  });
});
