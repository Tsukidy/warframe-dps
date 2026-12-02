// PAR-11 (frontend.md §6 row 11; 01 §4.10.4 Table 4.10-A): a `target_weakness` mod (Sentient Incision) shows the
// element it resolves to for the current enemy: Corrosive for Grineer, Magnetic for Corpus, plus Corrosive on an
// Overguard layer. The table is keyed on the enemy's `damage_faction`, not its affiliation (01 §4.10.4); the element
// comes from the catalogue's faction weakness and enemy `damage_faction` (CONTRACTS.md T30-R2; without them the tile
// says that none is known, or that the element is by affiliation). The damage-faction-differs case is a unit test
// (`LoadoutPane.test.tsx`, "weakness element"): the mini fixture has no such enemy.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, newDocument, openBuild } from "./_loadout";

/** Kuva Trokarian in the mini fixture: an Overguard pool in the (synthetic) report's enemy panel. */
const KUVA_TROKARIAN = 9003;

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

  // Overguard: Sentient Incision is Corrosive on that layer whatever the faction (01 Table 4.10-A, EC-01-39).
  const og = newDocument(K.nikana, KUVA_TROKARIAN);
  og.build.slots = doc.build.slots;
  await openBuild(page, og);
  const ogLine = page.getByTestId("mod-grid").getByRole("row", { name: /Sentient Incision/ }).getByTestId("weakness-element");
  await expect(ogLine.getByTestId("weakness-overguard")).toHaveText("Corrosive on Overguard");
  await expectAxeClean(page, "weakness overguard");
});
