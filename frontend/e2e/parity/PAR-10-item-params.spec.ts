// PAR-10 (frontend.md §6 row 10): item parameters such as Chromatic Blade's element through the generic
// ItemParamEditor (the item's ParamSpec), shown on the tile and in the picker, saved in the code.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, newDocument, openBuild, openFramePanel } from "./_loadout";

test("PAR-10 Chromatic Blade element choice", async ({ page }) => {
  const doc = newDocument(K.braton, K.lancer);
  doc.build.slots = [{ slot: "fgen0", content: { item: { item: 3360 } } }];
  await openBuild(page, doc);
  await openFramePanel(page);
  const grid = page.getByTestId("frame-mod-grid");
  const row = grid.getByRole("row", { name: /Chromatic Blade/ });
  await row.getByText("Chromatic Blade").click();
  const sheet = page.getByRole("dialog", { name: "Choose for Warframe mod slot 1" });
  const params = sheet.getByTestId("item-params");
  await params.getByRole("button", { name: /Element/ }).click();
  await page.getByRole("option", { name: "Cold" }).click();
  await expectUrlDoc(page, (d) => {
    const e = d.build.slots.find((s) => s.slot === "fgen0");
    return e !== undefined && "item" in e.content && e.content.item.params?.element === "COL";
  });
  await expectAxeClean(page, "parameter editor");
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
  await expect(grid.getByRole("row", { name: /Chromatic Blade/ })).toContainText("Cold");
  // Choosing the default value again removes the stored parameter (the server applies the default).
  await grid.getByRole("row", { name: /Chromatic Blade/ }).getByText("Chromatic Blade").click();
  await sheet.getByTestId("item-params").getByRole("button", { name: /Element/ }).click();
  await page.getByRole("option", { name: "Heat" }).click();
  await expectUrlDoc(page, (d) => {
    const e = d.build.slots.find((s) => s.slot === "fgen0");
    return e !== undefined && "item" in e.content && e.content.item.params === undefined;
  });
});
