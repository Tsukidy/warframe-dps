// PAR-22 (frontend.md §6 row 22): the combine-attacks dialog lists the weapon's combinable groups (T-22); the choice
// is saved in the code and the group card shows it.
import { test, expect, expectAxeClean } from "../fixtures";
import { E, W, doc, expectDoc, flip, openBuild, results, target } from "./t31-helpers";

test("PAR-22 combine attack effects", async ({ page }) => {
  await openBuild(page, doc(W.bratonPrime, E.lancer));
  await expect(target(page).getByRole("button", { name: "Combine attacks…" })).toBeDisabled();

  await openBuild(page, doc(W.acceltra, E.lancer));
  await target(page).getByRole("button", { name: "Combine attacks…" }).click();
  const dialog = page.getByRole("dialog", { name: "Combine attacks" });
  const group = dialog.getByRole("switch", { name: "Rocket Impact + Rocket Explosion" });
  await expect(group).toBeDisabled();
  await dialog.getByRole("radio", { name: "Choose" }).click();
  await expectDoc(page, (d) => Array.isArray(d.scenario.toggles.combine_groups), "custom combination");
  await flip(group);
  await expectDoc(page, (d) => JSON.stringify(d.scenario.toggles.combine_groups) === "[0]", "group 0 combined");
  await expectAxeClean(page, "combine dialog");
  await dialog.getByRole("button", { name: "Close", exact: true }).click();
  await expect(results(page).getByRole("article", { name: "Rocket Impact + Rocket Explosion" })).toContainText("Combined");
});
