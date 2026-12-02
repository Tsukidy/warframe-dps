// PAR-28 (frontend.md §6 row 28; 08 E-8.22): per attack, queue DPS, average per bullet (direct, status, total), median
// per bullet and TTK, on the cards and in the table.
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

  // The layered view has no per-bullet columns.
  await pane.getByRole("radio", { name: "Cards" }).click();
  await pane.getByRole("tab", { name: "Layered" }).click();
  await expect(pane.getByRole("tabpanel")).toContainText("The layered view has no per-bullet columns");
});
