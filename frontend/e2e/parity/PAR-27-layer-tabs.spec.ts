// PAR-27 (frontend.md §6 row 27): result panels per layer, present layers only, with explanations and a focus mode;
// a "Layered" tab for time to kill.
import type { Page } from "@playwright/test";
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, openBuild, results, W } from "./t31-helpers";

const layersOf = async (page: Page) =>
  results(page).getByRole("tablist", { name: "Damage layer" }).getByRole("tab").allInnerTexts();

test("PAR-27 layer tabs with explanations and focus mode", async ({ page }) => {
  await openBuild(page, doc(W.bratonPrime, E.heavyGunner));
  expect(await layersOf(page)).toEqual(["Armor", "Health", "Layered"]);
  await openBuild(page, doc(W.bratonPrime, E.eliteCrewman));
  expect(await layersOf(page)).toEqual(["Health", "Shield", "Layered"]);
  await openBuild(page, doc(W.bratonPrime, E.kuvaTrokarian));
  expect(await layersOf(page)).toEqual(["Armor", "Health", "Overguard", "Layered"]);

  const pane = results(page);
  const tabs = pane.getByRole("tablist", { name: "Damage layer" });
  await tabs.getByRole("tab", { name: "Overguard" }).click();
  await expect(pane.getByTestId("layer-help")).toHaveText("Damage against overguard.");
  await expect(pane.getByTestId("headline")).toContainText("Overguard");
  await tabs.getByRole("tab", { name: "Layered" }).click();
  await expect(pane.getByTestId("layer-help")).toHaveText("All layers in order, for time to kill.");
  await expect(pane.getByTestId("headline-ttk")).toContainText("sec");

  await pane.getByRole("button", { name: "Focus on attacks" }).click();
  await expect(pane.getByTestId("headline")).toHaveCount(0);
  await expect(pane.getByTestId("weapon-stats")).toHaveCount(0);
  await expect(pane.getByTestId("attack-cards")).toBeVisible();
  await expectAxeClean(page, "focus mode");
  await pane.getByRole("button", { name: "Show everything" }).click();
  await expect(pane.getByTestId("headline")).toBeVisible();
});
