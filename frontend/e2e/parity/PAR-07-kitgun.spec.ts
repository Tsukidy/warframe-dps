// PAR-07 (frontend.md §6 row 7; T-25): kitgun grip and loader, saved in the code.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, newDocument, openBuild } from "./_loadout";

test("PAR-07 kitgun grip and loader", async ({ page }) => {
  await openBuild(page, newDocument(K.catchmoon, K.lancer));
  const parts = page.getByTestId("kitgun-parts");
  await parts.getByRole("button", { name: /Grip/ }).click();
  await page.getByRole("option", { name: "Haymaker" }).click();
  await expectUrlDoc(page, (d) => d.build.variant.kitgun?.grip === 6101 && d.build.variant.kitgun.loader === 6200);
  await parts.getByRole("button", { name: /Loader/ }).click();
  await page.getByRole("option", { name: "Bashrack" }).click();
  await expect(parts.getByRole("button", { name: /Grip/ })).toContainText("Haymaker");
  await expectAxeClean(page, "kitgun");
});
