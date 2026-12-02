// PAR-32 (frontend.md §6 row 32, §9): Share copies the bare code (the local port can change between runs) with a
// confirmation; the Import dialog takes it and restores the build, with its report first and Undo after.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, modGrid, newDocument, openBuild } from "./_loadout";

test("PAR-32 copy the code, import it elsewhere", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const doc = newDocument(K.braton, K.lancer);
  doc.build.slots = [{ slot: "gen0", content: { item: { item: 3301 } } }];
  await openBuild(page, doc);

  await page.getByRole("button", { name: "Share" }).click();
  const dialog = page.getByRole("dialog", { name: "Share this build" });
  const code = await dialog.getByTestId("share-code").inputValue();
  expect(code).toMatch(/^wfd1-/);
  await dialog.getByRole("button", { name: "Copy code" }).click();
  await expect(dialog.getByTestId("share-status")).toHaveText("Code copied to the clipboard.");
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(code);
  await expectAxeClean(page, "share dialog");
  await page.keyboard.press("Escape");

  // Another build, then import the copied code.
  await openBuild(page, newDocument(K.nikana, K.lancer));
  await page.getByRole("button", { name: "Import" }).click();
  const imp = page.getByRole("dialog", { name: "Import a build" });
  await imp.getByRole("textbox", { name: "Build code or link" }).fill(code);
  await imp.getByRole("button", { name: "Read" }).click();
  await expect(imp.getByTestId("import-report")).toContainText("warframe-dps build code");
  await expectAxeClean(page, "import report");
  await imp.getByRole("button", { name: "Apply build" }).click();
  await expect(imp.getByRole("status")).toHaveText("The build was imported.");
  await imp.getByRole("button", { name: "Close" }).last().click();
  await expect(modGrid(page).getByRole("row", { name: /Serration/ })).toBeVisible();
  await expectUrlDoc(page, (d) => d.build.weapon === K.braton);

  // Undo after an import brings the previous build back.
  await page.getByRole("button", { name: "Undo (Ctrl+Z)" }).click();
  await expectUrlDoc(page, (d) => d.build.weapon === K.nikana);
});
