// PAR-24 (frontend.md §6 row 24): the fight window (queue length) 1-60 s, up to 600 s in the advanced setting; saved
// in the build code.
import { test, expect, expectAxeClean } from "../fixtures";
import { E, W, doc, expectDoc, flip, openBuild, target } from "./t31-helpers";

test("PAR-24 queue length 1-60 s, advanced up to 600 s", async ({ page }) => {
  await openBuild(page, doc(W.bratonPrime, E.lancer));
  const sim = target(page).getByTestId("simulation-panel");
  const slider = sim.getByRole("slider", { name: "Fight window (s)" });
  await expect(slider).toHaveAttribute("max", "60");
  const field = sim.getByRole("textbox", { name: "Fight window" });
  await field.fill("45");
  await field.press("Enter");
  await expectDoc(page, (d) => d.scenario.eval.window_s === 45, "window 45 s");
  await slider.focus();
  await slider.press("ArrowRight");
  await expectDoc(page, (d) => d.scenario.eval.window_s === 46, "slider step");

  await field.fill("120");
  await field.press("Enter");
  await expect(field).toHaveValue("60");
  await flip(sim.getByRole("switch", { name: /Long windows/ }));
  await expect(slider).toHaveAttribute("max", "600");
  await field.fill("120");
  await field.press("Enter");
  await expectDoc(page, (d) => d.scenario.eval.window_s === 120, "window 120 s");
  await expectAxeClean(page, "queue length");
});
