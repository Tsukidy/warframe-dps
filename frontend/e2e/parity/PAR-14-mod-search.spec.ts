// PAR-14 (frontend.md §6 row 14): the mod picker backed by /api/candidates: search by name or stat, blocked items
// greyed with the server's reason (incompatibility, exclusivity), set badges with the equipped piece count, rank.
import { test, expect, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, modGrid, newDocument, openBuild } from "./_loadout";

test("PAR-14 mod search, blocked reasons, sets and rank", async ({ page }) => {
  const doc = newDocument(K.braton, K.lancer);
  doc.build.slots = [
    { slot: "gen0", content: { item: { item: 3301 } } }, // Serration
    { slot: "gen1", content: { item: { item: 3320 } } }, // Vigilante Armaments
  ];
  await openBuild(page, doc);
  await modGrid(page).getByRole("row").nth(2).click({ position: { x: 20, y: 20 } });
  const sheet = page.getByRole("dialog", { name: "Choose for Mod slot 3" });
  const list = sheet.getByRole("listbox", { name: "Items" });

  // Blocked: the same mod twice, and a melee mod on a rifle, each with the reason.
  const serration = list.getByRole("option", { name: /Serration/ });
  await expect(serration).toHaveAttribute("aria-disabled", "true");
  await expect(serration).toContainText("Not allowed: Serration is equipped twice.");
  await expect(list.getByRole("option", { name: /Pressure Point/ })).toContainText("is for another weapon type");
  // Set badge with the equipped count.
  await expect(list.getByRole("option", { name: /Vigilante Fervor/ })).toContainText("Vigilante Set 1/6");

  // Search by name, then by stat.
  await sheet.getByRole("searchbox", { name: "Search by name or stat" }).fill("split");
  await expect(list.getByRole("option")).toHaveCount(1);
  await expect(list.getByRole("option")).toContainText("Split Chamber");
  await sheet.getByRole("searchbox", { name: "Search by name or stat" }).fill("");
  await sheet.getByRole("button", { name: /Stat/ }).click();
  await page.getByRole("option", { name: /Cc rel|cc_rel|Critical chance/i }).first().click();
  await expect(list.getByRole("option", { name: /Point Strike/ })).toBeVisible();
  await expect(list.getByRole("option", { name: /Split Chamber/ })).toHaveCount(0);
  await expectAxeClean(page, "mod picker");

  await list.getByRole("option", { name: /Point Strike/ }).click();
  await expect(sheet).toBeHidden();
  // Rank through the picker of the filled slot.
  await modGrid(page).getByRole("row", { name: /Point Strike/ }).getByText("Point Strike").click();
  const rank = sheet.getByRole("textbox", { name: "Rank" });
  await rank.fill("2");
  await rank.press("Enter");
  await expectUrlDoc(page, (d) => d.build.slots.some((s) => s.slot === "gen2" && "item" in s.content && s.content.item.rank === 2));
});
