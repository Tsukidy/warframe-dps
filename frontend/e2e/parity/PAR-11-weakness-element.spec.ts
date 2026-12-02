// PAR-11 (frontend.md §6 row 11; 01 §4.10.4 Table 4.10-A): a `target_weakness` mod (Sentient Incision) shows the
// element it resolves to for the current enemy: Corrosive for Grineer, Magnetic for Corpus. The element comes from
// the catalogue's faction weakness (CONTRACTS.md T30-R2; without it the tile says that none is known).
import { test, expect, expectAxeClean } from "../fixtures";
import { K, newDocument, openBuild } from "./_loadout";

test("PAR-11 weakness element follows the enemy", async ({ page }) => {
  const doc = newDocument(K.nikana, K.lancer);
  doc.build.slots = [{ slot: "gen0", content: { item: { item: 3344 } } }];
  await openBuild(page, doc);
  const tile = page.getByTestId("mod-grid").getByRole("row", { name: /Sentient Incision/ });
  await expect(tile.getByTestId("weakness-element")).toHaveText("Corrosive (weakness of Grineer)");
  await expectAxeClean(page, "weakness grineer");

  const corpus = newDocument(K.nikana, K.crewman);
  corpus.build.slots = doc.build.slots;
  await openBuild(page, corpus);
  await expect(
    page.getByTestId("mod-grid").getByRole("row", { name: /Sentient Incision/ }).getByTestId("weakness-element"),
  ).toHaveText("Magnetic (weakness of Corpus)");
});
