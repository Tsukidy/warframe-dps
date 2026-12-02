// PAR-18 (frontend.md §6 row 18): level, Steel Path, Eximus, party size (party-scaled enemies, and every enemy under
// the mission modifiers that read it, 05 E-5.4: 1..4, 1..6 in The Icebind), innate DR, immunities, the unique-DR badge
// with its T-28 switch (which stays reachable while off), and the further T-23 options.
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
  // The Lancer does not scale with the party ...
  await expect(pane.getByRole("textbox", { name: "Party size" })).toHaveCount(0);
  // ... but The Icebind's (3 + n_party) multiplier does, for up to six players (05 E-5.4).
  await pane.getByRole("button", { name: /Mission modifier/ }).click();
  await page.getByRole("option", { name: "The Icebind" }).click();
  const party = pane.getByRole("textbox", { name: "Party size" });
  await party.fill("6");
  await party.press("Enter");
  await expectDoc(page, (d) => d.scenario.enemy.mission === "icebind" && d.scenario.enemy.party === 6, "Icebind party of 6");
  // Archon Hunt squads are four players: leaving The Icebind clamps the party.
  await pane.getByRole("button", { name: /Mission modifier/ }).click();
  await page.getByRole("option", { name: "Archon Hunt" }).click();
  await expectDoc(page, (d) => d.scenario.enemy.mission === "archon_hunt" && d.scenario.enemy.party === 4, "party clamped to 4");
  await expect(party).toHaveValue("4");

  // More enemy options (T-23): squadmates' Corrosive Projection, Hydroid.
  await pane.getByRole("button", { name: "More enemy options" }).click();
  const cp = pane.getByRole("group", { name: "Squadmates' Corrosive Projection" });
  const auras = cp.getByRole("textbox", { name: "Auras" });
  await auras.fill("3");
  await auras.press("Enter");
  await flip(pane.getByRole("switch", { name: /Damaged by Hydroid/ }));
  await expectDoc(page, (d) => d.scenario.enemy.squad_cp?.count === 3 && d.scenario.enemy.armor_hydroid === true, "squad CP and Hydroid");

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

  // T-28 off stays visible on an enemy without unique DR, so it can be switched back on.
  await openBuild(page, doc(W.bratonPrime, E.lancer, (d) => void (d.scenario.toggles.unique_dr = false)));
  await flip(target(page).getByTestId("unique-dr").getByRole("switch", { name: "Apply unique damage reduction" }));
  await expectDoc(page, (d) => d.scenario.toggles.unique_dr, "T-28 back on");
});
