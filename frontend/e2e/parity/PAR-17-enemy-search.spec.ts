// PAR-17 (frontend.md §6 row 17): enemy search by name or faction, grouped by faction, keyboard navigation.
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, expectDoc, openBuild, target, W } from "./t31-helpers";

test("PAR-17 enemy search by name or faction", async ({ page }) => {
  await openBuild(page, doc(W.bratonPrime, E.lancer));
  const box = target(page).getByRole("combobox", { name: "Enemy" });
  await box.fill("grineer");
  const list = page.getByRole("listbox");
  // Faction match: Grineer and Kuva Grineer enemies, grouped under their faction.
  await expect(list.getByRole("option", { name: /Lancer/ })).toBeVisible();
  await expect(list.getByRole("option", { name: /^Heavy Gunner/ })).toBeVisible();
  await expect(list.getByRole("option", { name: /Kuva Trokarian/ })).toBeVisible();
  await expect(list.getByRole("option", { name: /Elite Crewman/ })).toHaveCount(0);
  await expect(list.getByRole("group", { name: "Grineer", exact: true })).toBeVisible();
  await expect(list.getByRole("group", { name: "Kuva Grineer" })).toBeVisible();

  // Name match, picked with the keyboard.
  await box.fill("crew");
  await expect(list.getByRole("option")).toHaveCount(1);
  await box.press("ArrowDown");
  await box.press("Enter");
  await expect(box).toHaveValue("Elite Crewman");
  await expectDoc(page, (d) => d.scenario.enemy.enemy === E.eliteCrewman, "enemy picked");

  // No match: the empty hint.
  await box.fill("zzz");
  await expect(page.getByRole("listbox")).toContainText("No enemy matches.");
  await box.press("Escape");
  await box.press("Tab");
  // Axe runs with the list closed: React Aria hides the rest of the page from assistive technology while a combobox
  // popover is open (ariaHideOutside), which axe reports as aria-hidden-focus.
  await expect(page.getByRole("listbox")).toHaveCount(0);
  await expectAxeClean(page, "enemy picker");
});
