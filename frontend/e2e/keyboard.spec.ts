// Keyboard-only editing of the loadout (frontend.md §11; work-breakdown.md T30 acceptance): pick a weapon in the
// combobox, Tab into the mod grid, Enter opens the picker, search and choose with arrows and Enter, Escape closes,
// Ctrl+Arrow moves a mod, Delete removes it, Ctrl+Z undoes, Shift+F10 opens the tile menu; focus stays visible.
import type { Page } from "@playwright/test";
import { test, expect, expectAxeClean } from "./fixtures";
import { K, expectUrlDoc, modGrid, newDocument, openBuild } from "./parity/_loadout";

/** Presses Tab until the focused element matches, at most `max` times. */
async function tabTo(page: Page, matches: () => Promise<boolean>, max = 25): Promise<void> {
  for (let i = 0; i < max; i++) {
    if (await matches()) return;
    await page.keyboard.press("Tab");
  }
  throw new Error("focus never reached the target");
}

const focusedSlot = (page: Page) =>
  page.evaluate(() => (document.activeElement as HTMLElement | null)?.closest<HTMLElement>("[data-slot]")?.dataset.slot ?? null);

test("edits the loadout with the keyboard only", async ({ page }) => {
  await openBuild(page, newDocument(K.machete, K.lancer));
  const box = page.getByRole("combobox", { name: "Weapon" });
  await box.focus();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("braton");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(box).toHaveValue("Braton Prime");
  await expectUrlDoc(page, (d) => d.build.weapon === K.braton);

  // Tab into the grid: the first slot takes focus (roving tab index), visibly.
  await tabTo(page, async () => (await focusedSlot(page)) === "gen0");
  expect(await page.evaluate(() => document.activeElement?.hasAttribute("data-focus-visible"))).toBe(true);

  // Enter opens the picker with the search focused; arrows and Enter choose.
  await page.keyboard.press("Enter");
  const sheet = page.getByRole("dialog", { name: "Choose for Mod slot 1" });
  await expect(sheet.getByRole("searchbox")).toBeFocused();
  await page.keyboard.type("serr");
  await expect(sheet.getByRole("option")).toHaveCount(1);
  // ArrowDown moves from the search into the results; Enter chooses.
  await page.keyboard.press("ArrowDown");
  await expect(sheet.getByRole("option", { name: /Serration/ })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(sheet).toBeHidden();
  await expectUrlDoc(page, (d) => d.build.slots.some((s) => s.slot === "gen0"));
  await expectAxeClean(page, "after keyboard pick");

  // Escape closes the picker without a change.
  await modGrid(page).getByRole("row", { name: /Serration/ }).focus();
  await page.keyboard.press("Enter");
  await expect(sheet).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();

  // Ctrl+Arrow moves the mod and focus follows it.
  await modGrid(page).getByRole("row", { name: /Serration/ }).focus();
  await page.keyboard.press("Control+ArrowRight");
  await expectUrlDoc(page, (d) => d.build.slots.some((s) => s.slot === "gen1"));
  await expect.poll(() => focusedSlot(page)).toBe("gen1");
  await page.keyboard.press("Control+ArrowDown");
  await expectUrlDoc(page, (d) => d.build.slots.some((s) => s.slot === "gen3"));

  // Shift+F10 opens the tile menu; Escape closes it.
  await page.keyboard.press("Shift+F10");
  await expect(page.getByRole("menu")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toBeHidden();

  // Delete removes, Ctrl+Z restores.
  await modGrid(page).getByRole("row", { name: /Serration/ }).focus();
  await page.keyboard.press("Delete");
  await expectUrlDoc(page, (d) => d.build.slots.length === 0);
  await page.locator("body").focus();
  await page.keyboard.press("Control+z");
  await expectUrlDoc(page, (d) => d.build.slots.some((s) => s.slot === "gen3"));
  await expectAxeClean(page, "keyboard editing");
});

test("opens and edits a non-grid slot and the warframe panel with the keyboard", async ({ page }) => {
  await openBuild(page, newDocument(K.braton, K.lancer));
  const arcane = page.getByTestId("arcane-slots").getByRole("button", { name: /Arcane slot 1/ });
  await arcane.focus();
  await page.keyboard.press("Enter");
  const sheet = page.getByRole("dialog", { name: "Choose for Arcane slot 1" });
  await page.keyboard.type("dead");
  // Enter in the search takes the only legal result.
  await expect(sheet.getByRole("option", { name: /Primary Deadhead/ })).toBeVisible();
  await page.keyboard.press("Enter");
  await expect(sheet).toBeHidden();
  await expect(arcane).toContainText("Primary Deadhead");
  await arcane.focus();
  await page.keyboard.press("Delete");
  await expect(arcane).toContainText("Empty");

  const frame = page.getByRole("button", { name: /^Warframe/ });
  await frame.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("frame-body")).toBeVisible();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("frame-body")).toBeHidden();
});
