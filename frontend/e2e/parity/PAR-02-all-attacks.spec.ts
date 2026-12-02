// PAR-02 (frontend.md §6 row 2): every attack of a weapon is simulated and listed separately, in every layer tab,
// plus the parent + child group card.
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, openBuild, results, W } from "./t31-helpers";

test("PAR-02 all attacks of a weapon are listed separately in every layer", async ({ page }) => {
  await openBuild(page, doc(W.stahlta, E.heavyGunner));
  const pane = results(page);
  const tabs = pane.getByRole("tablist", { name: "Damage layer" });
  for (const layer of ["Armor", "Health", "Layered"]) {
    await tabs.getByRole("tab", { name: layer }).click();
    const panel = pane.getByRole("tabpanel");
    const attacks = panel.locator('[data-testid=attack-card][data-kind=attack]');
    await expect(attacks).toHaveCount(3);
    for (const name of ["Auto", "Alt-Fire", "Alt-Fire AoE"]) {
      await expect(panel.getByRole("article", { name, exact: true })).toBeVisible();
    }
    // The charged alt-fire and its AoE child form a summed group (08 §9).
    await expect(panel.locator('[data-testid=attack-card][data-kind=group]')).toHaveCount(1);
    await expect(panel.getByRole("article", { name: "Alt-Fire + Alt-Fire AoE" })).toContainText("Parent + children");
  }
  // Selecting another attack moves the headline to it.
  await tabs.getByRole("tab", { name: "Armor" }).click();
  await pane.getByRole("tabpanel").getByRole("button", { name: "Alt-Fire AoE", exact: true }).click();
  await expect(pane.getByTestId("headline")).toContainText("Alt-Fire AoE");
  await expectAxeClean(page, "all attacks");
});
