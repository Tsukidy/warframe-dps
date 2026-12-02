// PAR-18 (frontend.md §6 row 18): level, Steel Path, Eximus, party size (party-scaled enemies only), innate DR,
// immunities and the unique-DR badge with its T-28 switch.
import { test, expect, expectAxeClean } from "../fixtures";
import { E, W, doc, expectDoc, flip, openBuild, target } from "./t31-helpers";

test("PAR-18 enemy level, Steel Path, Eximus, party, immunity and unique DR", async ({ page }) => {
  await openBuild(page, doc(W.bratonPrime, E.lancer));
  const pane = target(page);
  const level = pane.getByRole("textbox", { name: "Level" });
  await level.fill("120");
  await level.press("Enter");
  await expectDoc(page, (d) => d.scenario.enemy.level === 120, "level");
  await flip(pane.getByRole("switch", { name: "Steel Path" }));
  await expectDoc(page, (d) => d.scenario.enemy.steel_path, "Steel Path");
  await flip(pane.getByRole("switch", { name: "Eximus" }));
  await expectDoc(page, (d) => d.scenario.enemy.eximus, "Eximus");
  // The Lancer does not scale with the party.
  await expect(pane.getByRole("textbox", { name: "Party size" })).toHaveCount(0);

  // Hemocyte: immune to every status, unique damage reduction with its switch (T-28).
  await openBuild(page, doc(W.bratonPrime, E.hemocyte));
  await expect(pane.getByText("Immune to")).toBeVisible();
  await expect(pane.getByTestId("enemy-readout")).toContainText("Slash");
  const unique = pane.getByTestId("unique-dr");
  await expect(unique).toContainText("Unique damage reduction");
  await expect(unique).toContainText("reduces burst damage");
  await flip(unique.getByRole("switch", { name: "Apply unique damage reduction" }));
  await expectDoc(page, (d) => d.scenario.toggles.unique_dr === false, "T-28 off");
  await expectAxeClean(page, "enemy inputs");
});
