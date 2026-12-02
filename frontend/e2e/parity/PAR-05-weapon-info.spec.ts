// PAR-05 (frontend.md §6 row 5): the weapon info panel with live modded stats and per-type damage. The panel is
// `WeaponStatsPanel` in `features/results` (frontend.md §4), which T31 builds; this row's spec belongs to T30 by the
// ownership map (work-breakdown.md §8). The panel's accessible name, a region named "Weapon stats", is the interface
// this spec binds to (CONTRACTS.md T30-R1). The spec skips only while the results feature is not registered at all
// (the shell's results placeholder shows); once a results pane exists, a missing panel fails the spec.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, newDocument, openBuild, placeInGrid } from "./_loadout";

const RESULTS_PLACEHOLDER = "Damage results will appear here.";

test.describe("PAR-05 weapon info panel", () => {
  test("shows base and modded stats that follow the build", async ({ page }) => {
    await openBuild(page, newDocument(K.braton, K.lancer));
    const placeholder = await page.getByText(RESULTS_PLACEHOLDER, { exact: true }).isVisible();
    test.skip(placeholder, "the results feature (features/results, T31) is not registered in this build (CONTRACTS.md T30-R1)");
    const panel = page.getByRole("region", { name: /weapon stats/i }).first();
    await expect(panel).toBeVisible({ timeout: 10_000 });
    const before = await panel.innerText();
    await placeInGrid(page, 0, /Serration/);
    await expect.poll(async () => panel.innerText()).not.toBe(before);
    await expectAxeClean(page, "weapon stats");
  });
});
