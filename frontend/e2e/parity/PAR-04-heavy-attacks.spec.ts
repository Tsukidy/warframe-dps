// PAR-04 (frontend.md §6 row 4): heavy and slam attacks come from the data (attack roles) and are labelled; the heavy
// switch (T-09) on an explicit heavy attack says "always a heavy attack", with an explanation, and stays editable,
// because T-09's start multiplier sets the start combo of every heavy attack (07 E-7.31).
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

  // The explicit heavy attack: always heavy, explained; T-09 shows the document's value and still sets the start combo.
  await pane.getByRole("button", { name: "Heavy Attack", exact: true }).click();
  await expect(heavy.getByTestId("always-heavy")).toContainText("Always a heavy attack");
  await expect(heavy).toContainText("Heavy Attack is a heavy attack in the game data");
  const sw = heavy.getByRole("switch", { name: "Heavy attack" });
  await expect(sw).toBeEnabled();
  await expect(sw).toBeChecked();
  await flip(sw);
  await expectDoc(page, (d) => d.scenario.toggles.heavy === null, "T-09 off on the explicit heavy attack");
  await expect(sw).not.toBeChecked();
  await expectAxeClean(page, "heavy attacks");
});
