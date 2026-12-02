// PAR-05 (frontend.md §6 row 5): the weapon info panel with live modded stats and per-type damage. The panel is
// `WeaponStatsPanel` in `features/results` (frontend.md §4), which T31 builds; this row's spec belongs to T30 by the
// ownership map (work-breakdown.md §8). It runs once the results pane renders the panel and is skipped, with this
// reason, before that (CONTRACTS.md T30-R1).
import { test, expect, expectAxeClean } from "../fixtures";
import { K, newDocument, openBuild, placeInGrid } from "./_loadout";

test.describe("PAR-05 weapon info panel", () => {
  test("shows base and modded stats that follow the build", async ({ page }) => {
    await openBuild(page, newDocument(K.braton, K.lancer));
    const panel = page.getByRole("region", { name: /weapon stats/i });
    const present = await panel
      .first()
      .waitFor({ timeout: 5_000 })
      .then(() => true)
      .catch(() => false);
    test.skip(!present, "WeaponStatsPanel (features/results, T31) is not in this build yet (CONTRACTS.md T30-R1)");
    const before = await panel.first().innerText();
    await placeInGrid(page, 0, /Serration/);
    await expect.poll(async () => panel.first().innerText()).not.toBe(before);
    await expectAxeClean(page, "weapon stats");
  });
});
