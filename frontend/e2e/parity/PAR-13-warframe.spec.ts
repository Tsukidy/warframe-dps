// PAR-13 (frontend.md §6 row 13; 09 §2, §9, §10): the warframe panel (collapsible, remembers its state) with the
// optional frame identity, 8 frame mod slots + exilus, aura (2 on Jade), 2 warframe arcanes, 5 archon shards with
// colour, bonus and Tauforged, and the Helminth ability.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, newDocument, openBuild, openFramePanel } from "./_loadout";

test("PAR-13 warframe mods, aura, arcanes, shards and Helminth", async ({ page }) => {
  await openBuild(page, newDocument(K.braton, K.lancer));
  await openFramePanel(page);
  const body = page.getByTestId("frame-body");
  await expect(page.getByTestId("frame-mod-grid").getByRole("row")).toHaveCount(9);
  await expect(page.getByTestId("aura-slots").getByRole("button", { name: /Aura slot/ })).toHaveCount(1);
  await expect(page.getByTestId("frame-arcanes").getByRole("button", { name: /Warframe arcane slot/ })).toHaveCount(2);
  await expect(page.getByTestId("shard-slots").getByRole("button", { name: /Archon shard/ })).toHaveCount(5);

  // Jade has two aura slots.
  const frame = body.getByRole("combobox", { name: "Warframe" });
  await frame.fill("Jade");
  await page.getByRole("option", { name: "Jade" }).click();
  await expect(page.getByTestId("aura-slots").getByRole("button", { name: /Aura slot/ })).toHaveCount(2);
  await expectUrlDoc(page, (d) => d.build.warframe?.frame === 8001);

  // A shard: colour filter, bonus, Tauforged.
  await page.getByTestId("shard-slots").getByRole("button", { name: /Archon shard 1/ }).click();
  const sheet = page.getByRole("dialog", { name: "Choose for Archon shard 1" });
  await sheet.getByRole("button", { name: /Colour/ }).click();
  await page.getByRole("option", { name: "Violet" }).click();
  await expect(sheet.getByRole("option")).toHaveCount(1);
  await sheet.getByRole("option", { name: /Primary Electricity/ }).click();
  await page.getByTestId("shard-slots").getByRole("button", { name: /Archon shard 1/ }).click();
  await sheet.getByText("Tauforged", { exact: true }).click();
  await page.keyboard.press("Escape");
  await expectUrlDoc(page, (d) =>
    d.build.slots.some((s) => s.slot === "shard0" && "shard" in s.content && s.content.shard.item === 3450 && s.content.shard.tauforged),
  );
  await expect(page.getByTestId("shard-slots")).toContainText("Tauforged");

  // Aura, warframe arcane and Helminth ability.
  await page.getByTestId("aura-slots").getByRole("button", { name: /Aura slot 1/ }).click();
  await page.getByRole("dialog").getByRole("option", { name: /Corrosive Projection/ }).click();
  await page.getByTestId("frame-arcanes").getByRole("button", { name: /Warframe arcane slot 1/ }).click();
  await page.getByRole("dialog").getByRole("option", { name: /Arcane Avenger/ }).click();
  await page.getByTestId("subsumed").getByRole("button", { name: /Helminth ability/ }).click();
  await page.getByRole("dialog").getByRole("option", { name: /^Roar/ }).click();
  await expectUrlDoc(page, (d) =>
    ["aura0", "farcane0", "subsumed"].every((slot) => d.build.slots.some((s) => s.slot === slot)),
  );
  await expectAxeClean(page, "warframe panel");

  // The panel remembers that it is open.
  await page.reload();
  await expect(page.getByTestId("frame-body")).toBeVisible();
});
