// PAR-09 (frontend.md §6 row 9; T-24, 09 E-9.70): progenitor element (7 elements) and value 25-60 % (field and slider,
// clamped, default 60 %), saved in the code in tenths of a percent.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, newDocument, openBuild } from "./_loadout";

test("PAR-09 progenitor element and value", async ({ page }) => {
  await openBuild(page, newDocument(K.kuvaKarak, K.lancer));
  const box = page.getByTestId("progenitor");
  const field = box.getByRole("textbox", { name: "Progenitor bonus in percent" });
  await expect(field).toHaveValue("60");
  await expect(box.getByRole("slider")).toHaveAttribute("max", "60");
  await box.getByRole("button", { name: /Progenitor element/ }).click();
  await expect(page.getByRole("listbox").getByRole("option")).toHaveCount(7);
  await page.getByRole("option", { name: "Radiation" }).click();
  await field.fill("12");
  await field.press("Enter");
  await expect(field).toHaveValue("25");
  await expectUrlDoc(page, (d) => d.build.variant.progenitor?.element === "RAD" && d.build.variant.progenitor.v10 === 250);
  await box.getByRole("slider").focus();
  await page.keyboard.press("End");
  await expectUrlDoc(page, (d) => d.build.variant.progenitor?.v10 === 600);
  await expectAxeClean(page, "progenitor");
});
