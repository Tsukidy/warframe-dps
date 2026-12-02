// PAR-16 (frontend.md §6 row 16; 04 §8, 09 §12): the riven builder: per-class trait list, card units, at most four
// traits, live card preview, the legal value range from the report, fire rate ×2 on bows, saved in the code.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, modGrid, newDocument, openBuild } from "./_loadout";

test("PAR-16 riven builder", async ({ page }) => {
  await openBuild(page, newDocument(K.braton, K.lancer));
  await modGrid(page).getByRole("row").first().click({ position: { x: 20, y: 20 } });
  await page.getByRole("button", { name: "Add a riven" }).click();
  const editor = page.getByTestId("riven-editor");
  await expect(editor).toContainText("Riven class: Rifle");

  await editor.getByRole("button", { name: "Add a stat" }).click();
  await editor.getByRole("button", { name: /Choose a stat/ }).click();
  await page.getByRole("option", { name: "Critical damage" }).click();
  await editor.getByRole("textbox", { name: "Value on the card" }).fill("120");
  await editor.getByRole("textbox", { name: "Value on the card" }).press("Tab");
  await editor.getByRole("button", { name: "Add a stat" }).click();
  await editor.getByRole("button", { name: /Choose a stat/ }).click();
  // Traits already used are not offered again.
  await expect(page.getByRole("option", { name: "Critical damage" })).toHaveCount(0);
  await page.getByRole("option", { name: "Zoom" }).click();
  await editor.getByRole("textbox", { name: "Value on the card" }).nth(1).fill("-30");
  await editor.getByRole("textbox", { name: "Value on the card" }).nth(1).press("Tab");
  const card = page.getByTestId("riven-card");
  await expect(card).toContainText("+120%");
  await expect(card).toContainText("-30%");
  await expect(card).toContainText("negative");
  // One positive and one negative is no riven layout (09 E-9.54: 2 or 3 positives, at most 1 negative).
  await expect(editor.getByRole("alert")).toContainText("1 positive and 1 negative");
  await expect(editor.getByRole("button", { name: "Save riven" })).toBeDisabled();
  await editor.getByRole("button", { name: "Add a stat" }).click();
  await editor.getByRole("button", { name: /Choose a stat/ }).last().click();
  await page.getByRole("option", { name: "Multishot" }).click();
  await editor.getByRole("textbox", { name: "Value on the card" }).nth(2).fill("90");
  await editor.getByRole("textbox", { name: "Value on the card" }).nth(2).press("Tab");
  await expect(editor.getByRole("alert")).toHaveCount(0);
  await expectAxeClean(page, "riven editor");
  await editor.getByRole("button", { name: "Save riven" }).click();
  await expectUrlDoc(page, (d) => {
    const r = d.build.slots.find((s) => s.slot === "gen0");
    return r !== undefined && "riven" in r.content && r.content.riven.class === "rifle" && r.content.riven.traits.length === 3;
  });

  // The legal ranges of the report (synthetic in the mock) appear in card units.
  await modGrid(page).getByRole("row", { name: /Riven/ }).getByText("Riven").click();
  await page.getByRole("button", { name: "Edit the riven" }).click();
  await expect(page.getByTestId("riven-range").first()).toContainText(/Legal range: \+\d/);
  await page.keyboard.press("Escape");

  // Bows: the editor notes that fire rate counts double.
  await openBuild(page, newDocument(K.paris, K.lancer));
  await modGrid(page).getByRole("row").first().click({ position: { x: 20, y: 20 } });
  await page.getByRole("button", { name: "Add a riven" }).click();
  await expect(page.getByTestId("riven-editor")).toContainText("Fire rate counts double on bows.");
});
