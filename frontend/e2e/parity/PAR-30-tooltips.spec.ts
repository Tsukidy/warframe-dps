// PAR-30 (frontend.md §6 row 30): item information for mods, arcanes and shards (curation status, upstream text, set
// count, sources), opened by keyboard or pointer and closed with Escape. Attack damage types and layer explanations
// are the results pane's (T31, PAR-27/PAR-28).
import { test, expect, expectAxeClean } from "../fixtures";
import { K, modGrid, newDocument, openBuild, openFramePanel } from "./_loadout";

test("PAR-30 mod, arcane and shard information", async ({ page }) => {
  const doc = newDocument(K.braton, K.lancer);
  doc.build.slots = [
    { slot: "gen0", content: { item: { item: 3301 } } },
    { slot: "arcane0", content: { item: { item: 3400 } } },
    { slot: "shard0", content: { shard: { item: 3452, tauforged: false } } },
  ];
  await openBuild(page, doc);

  await modGrid(page).getByRole("button", { name: "About Serration" }).click();
  const info = page.getByTestId("item-info");
  await expect(info).toContainText("Serration");
  await expect(info).toContainText("Weapon mod");
  await expect(info).toContainText("Verified");
  await expect(info).toContainText("Sources:");
  await expectAxeClean(page, "mod info");
  await page.keyboard.press("Escape");
  await expect(info).toBeHidden();

  // Keyboard: focus the info button of the arcane and open it with Enter.
  await page.getByTestId("arcane-slots").getByRole("button", { name: "About Primary Deadhead" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("item-info")).toContainText("Weapon arcane");
  await page.keyboard.press("Escape");

  await openFramePanel(page);
  await page.getByTestId("shard-slots").getByRole("button", { name: /About \+30% Toxin Status Damage/ }).click();
  await expect(page.getByTestId("item-info")).toContainText("Archon shard");
  await page.keyboard.press("Escape");
});
