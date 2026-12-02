// Accessibility of the calculator's dialogs and drawers (frontend.md §11; testing.md §8): axe with zero serious or
// critical violations. T38 owns this file and adds the other pages (work-breakdown.md §8; T31 created it for its
// acceptance, CONTRACTS.md T31). T31's block opens the target and results pages: the chart table views, the Explain
// drawer from both panes, the combine-attacks and custom-stats dialogs, the hit timeline, the further enemy options and
// the phone layout.
import { test, expect, expectAxeClean } from "./fixtures";
import { doc, E, openBuild, results, target, W } from "./parity/t31-helpers";

test.describe("target and results (T31)", () => {
  test("dialogs, drawer and table views are axe clean", async ({ page }) => {
    await openBuild(page, doc(W.acceltra, E.kuvaTrokarian));
    await expectAxeClean(page, "calculator with results");

    for (const name of ["Show as table"]) {
      const buttons = results(page).getByRole("button", { name });
      const n = await buttons.count();
      for (let i = 0; i < n; i++) await buttons.first().click();
    }
    await expect(results(page).getByRole("button", { name: "Show as chart" }).first()).toBeVisible();
    await expectAxeClean(page, "chart tables");

    await results(page).getByRole("button", { name: "Explain Window DPS", exact: true }).click();
    const drawer = page.getByRole("dialog", { name: /Explain: Window DPS/ });
    await expect(drawer.getByTestId("explain-body")).toBeVisible();
    await expectAxeClean(page, "explain drawer");
    await page.keyboard.press("Escape");
    await expect(drawer).toBeHidden();

    await target(page).getByRole("button", { name: "Combine attacks…" }).click();
    await expect(page.getByRole("dialog", { name: "Combine attacks" })).toBeVisible();
    await expectAxeClean(page, "combine dialog");
    await page.keyboard.press("Escape");

    await target(page).getByRole("button", { name: /^Custom stats/ }).click();
    const custom = page.getByRole("dialog", { name: "Custom stats" });
    await expect(custom).toBeVisible();
    await expectAxeClean(page, "custom-stats dialog");
    await page.keyboard.press("Escape");
    await expect(custom).toBeHidden();

    await results(page).getByRole("button", { name: /^Timeline of / }).first().click();
    const timeline = page.getByRole("dialog", { name: /Hit timeline/ });
    await expect(timeline.getByTestId("timeline")).toBeVisible();
    await expectAxeClean(page, "hit timeline");
    await page.keyboard.press("Escape");
    await expect(timeline).toBeHidden();

    await target(page).getByRole("button", { name: "More enemy options" }).click();
    await expect(target(page).getByTestId("enemy-more-options")).toBeVisible();
    await expectAxeClean(page, "more enemy options");

    await target(page).getByRole("button", { name: "Explain Armor", exact: true }).click();
    await expect(page.getByRole("dialog", { name: /Explain: Armor/ }).getByTestId("explain-body")).toBeVisible();
    await expectAxeClean(page, "explain from the target pane");
    await page.keyboard.press("Escape");
  });

  test("the target pane is usable at phone width", async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 740 });
    await openBuild(page, doc(W.bratonPrime, E.lancer));
    await page.getByRole("tablist", { name: "Panes" }).getByRole("tab", { name: "Target" }).click();
    await expect(page.getByTestId("simulation-panel")).toBeAttached();
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(overflow).toBeLessThanOrEqual(0);
    await expectAxeClean(page, "target pane, phone");
  });
});
