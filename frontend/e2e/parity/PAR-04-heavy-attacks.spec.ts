// PAR-04 (frontend.md §6 row 4): heavy and slam attacks come from the data (attack roles) and are labelled; the heavy
// switch (T-09) shows "always heavy" and is disabled, with an explanation, on an explicit heavy attack.
import { test, expect, expectAxeClean } from "../fixtures";
import { E, W, doc, expectDoc, flip, openBuild, results, target } from "./t31-helpers";

test("PAR-04 heavy and slam attacks and the heavy auto-mode", async ({ page }) => {
  await openBuild(page, doc(W.machete, E.lancer));
  const pane = results(page);
  await expect(pane.getByRole("article", { name: "Heavy Attack", exact: true })).toContainText("Heavy");
  await expect(pane.getByRole("article", { name: "Slam Attack", exact: true })).toContainText("Slam");
  await expect(pane.getByRole("article", { name: "Heavy Slam Attack", exact: true })).toContainText("Heavy slam");

  const heavy = target(page).locator("[data-toggle=T-09]");
  // Normal attack selected: the switch works and writes T-09 with the server default start combo ({}).
  await expect(heavy.getByRole("switch", { name: "Heavy attack" })).toBeEnabled();
  await flip(heavy.getByRole("switch", { name: "Heavy attack" }));
  await expectDoc(page, (d) => d.scenario.toggles.heavy !== null, "T-09 on");

  // The explicit heavy attack: always heavy, disabled, explained.
  await pane.getByRole("button", { name: "Heavy Attack", exact: true }).click();
  const always = heavy.getByRole("switch", { name: "Heavy attack: always heavy" });
  await expect(always).toBeDisabled();
  await expect(always).toBeChecked();
  await expect(heavy).toContainText("Heavy Attack is a heavy attack in the game data");
  await expectAxeClean(page, "heavy attacks");
});
