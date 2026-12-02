// PAR-23 (frontend.md §6 row 23): the conditions mode (all at maximum by default, none, simulated; T-02) and per-effect
// overrides of the report's conditional effects.
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, expectDoc, openBuild, PRESSURE_POINT, target, W } from "./t31-helpers";

test("PAR-23 trigger all conditions and per-effect overrides", async ({ page }) => {
  await openBuild(
    page,
    doc(W.bratonPrime, E.lancer, (d) => {
      d.build.slots = [{ slot: "gen0", content: { item: { item: PRESSURE_POINT } } }];
    }),
  );
  const ctl = target(page).getByTestId("conditions-control");
  await expect(ctl.getByRole("radio", { name: "All at maximum" })).toBeChecked();
  const row = ctl.locator("[data-effect]").first();
  await expect(row).toContainText("Pressure Point");
  await expect(row).toContainText("On");

  await ctl.getByRole("radio", { name: "None" }).click();
  await expectDoc(page, (d) => d.scenario.conditions.mode === "none", "mode none");
  await expect(row).toContainText("Off");

  await row.getByRole("button", { name: /Override for Pressure Point/ }).click();
  await page.getByRole("option", { name: "Uptime" }).click();
  await expect(row.getByRole("textbox", { name: "Uptime" })).toHaveValue("50.0%");
  await expectDoc(page, (d) => Object.values(d.scenario.conditions.overrides).some((o) => "uptime" in o), "uptime override");
  await expectAxeClean(page, "conditions");
  await ctl.getByRole("button", { name: /Clear 1 override/ }).click();
  await expectDoc(page, (d) => Object.keys(d.scenario.conditions.overrides).length === 0, "cleared");
});
