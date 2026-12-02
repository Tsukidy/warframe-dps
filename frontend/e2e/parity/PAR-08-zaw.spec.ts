// PAR-08 (frontend.md §6 row 8; T-25): zaw grip and link, saved in the code.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, newDocument, openBuild } from "./_loadout";

test("PAR-08 zaw grip and link", async ({ page }) => {
  await openBuild(page, newDocument(K.balla, K.lancer));
  const parts = page.getByTestId("zaw-parts");
  await parts.getByRole("button", { name: /Link/ }).click();
  await page.getByRole("option", { name: "Jai" }).click();
  await expectUrlDoc(page, (d) => d.build.variant.zaw?.grip === 6400 && d.build.variant.zaw.link === 6500);
  await expect(parts.getByRole("button", { name: /Grip/ })).toContainText("Peye");
  await expectAxeClean(page, "zaw");
});
