// PAR-28 (frontend.md §6 row 28; 08 E-8.22): per attack, queue DPS, average per bullet (direct, status, total), median
// per bullet and TTK, on the cards and in the table (with the Timeline action); the layered view shows each card's
// time to kill instead (EV T_EV, MC kill probability and median; 08 E-8.20, E-8.21, groups E-8.23).
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, openBuild, results, W } from "./t31-helpers";

const COLUMNS = ["Queue DPS", "Avg per bullet, direct", "Avg per bullet, status", "Avg per bullet, total", "Median per bullet", "TTK"];

test("PAR-28 parity columns per attack", async ({ page }) => {
  await openBuild(page, doc(W.acceltra, E.heavyGunner));
  const pane = results(page);
  const card = pane.getByRole("article", { name: "Rocket Impact", exact: true });
  const parity = card.getByTestId("parity");
  await expect(parity).toBeVisible();
  for (const c of COLUMNS) await expect(parity.getByText(c, { exact: true })).toBeVisible();
  await expect(parity.locator('[data-parity="ttk"] dd')).toContainText("sec");

  await pane.getByRole("radio", { name: "Table" }).click();
  const table = pane.getByRole("grid", { name: /Attacks, Armor/ });
  for (const c of ["Attack", "Window DPS", "Burst DPS", "Sustained DPS", ...COLUMNS]) {
    await expect(table.getByRole("columnheader", { name: c, exact: true })).toBeVisible();
  }
  await expect(table.getByRole("row")).toHaveCount(1 + 3);
  await expectAxeClean(page, "parity table");

  await expect(table.getByRole("button", { name: "Timeline of Rocket Impact", exact: true })).toBeVisible();

  // The layered view: no per-bullet columns; every card, the group's included, shows its time to kill.
  await pane.getByRole("radio", { name: "Cards" }).click();
  await pane.getByRole("tab", { name: "Layered" }).click();
  const layered = pane.getByRole("tabpanel");
  await expect(layered.getByTestId("parity")).toHaveCount(0);
  const cards = layered.getByTestId("attack-card");
  const n = await cards.count();
  expect(n).toBeGreaterThan(1);
  await expect(layered.getByTestId("card-ttk")).toHaveCount(n);
  await expect(layered.locator('[data-kind="group"] [data-ttk="ev"] dd')).not.toHaveText("–");
  await expect(layered.locator('[data-kind="group"] [data-ttk="kill"] dd')).toContainText("%");
  await pane.getByRole("radio", { name: "Table" }).click();
  const ttkTable = pane.getByRole("grid", { name: /Attacks, Layered/ });
  for (const c of ["Time to kill", "Killed in runs", "Median time to kill"]) {
    await expect(ttkTable.getByRole("columnheader", { name: c, exact: true })).toBeVisible();
  }
  await expectAxeClean(page, "layered table");
});
