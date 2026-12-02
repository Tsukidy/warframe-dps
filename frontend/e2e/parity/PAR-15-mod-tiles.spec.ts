// PAR-15 (frontend.md §6 row 15, §11): mod tile interactions: swap by mouse drag, keyboard drag (handle: Enter to
// lift, arrows, Enter to drop), the context menu (Remove, Move to…, Rank), Delete removes, dragging outside removes.
import { test, expectAxeClean } from "../fixtures";
import { K, expectUrlDoc, modGrid, newDocument, openBuild } from "./_loadout";

const at = (slot: string, key: number) => (d: { build: { slots: { slot: string; content: object }[] } }) =>
  d.build.slots.some((s) => s.slot === slot && "item" in s.content && (s.content as { item: { item: number } }).item.item === key);

test.describe("PAR-15 mod tiles", () => {
  test("swaps by mouse drag and removes by dragging outside", async ({ page }) => {
    const doc = newDocument(K.braton, K.lancer);
    doc.build.slots = [
      { slot: "gen0", content: { item: { item: 3301 } } },
      { slot: "gen3", content: { item: { item: 3303 } } },
    ];
    await openBuild(page, doc);
    const grid = modGrid(page);
    await grid.getByRole("row", { name: /Serration/ }).dragTo(grid.getByRole("row", { name: /Point Strike/ }));
    await expectUrlDoc(page, (d) => at("gen3", 3301)(d) && at("gen0", 3303)(d));
    await grid.getByRole("row", { name: /Serration/ }).dragTo(page.getByRole("region", { name: "Results" }));
    await expectUrlDoc(page, (d) => !d.build.slots.some((s) => s.slot === "gen3"));
    await expectAxeClean(page, "after drag");
  });

  test("moves with the keyboard drag handle and with the menu, removes with Delete", async ({ page }) => {
    const doc = newDocument(K.braton, K.lancer);
    doc.build.slots = [
      { slot: "gen0", content: { item: { item: 3301 } } },
      { slot: "gen1", content: { item: { item: 3303 } } },
    ];
    await openBuild(page, doc);
    const grid = modGrid(page);

    // Keyboard drag and drop: focus the handle, Enter lifts, Tab/arrows to a target, Enter drops.
    await grid.getByRole("button", { name: "Drag Serration" }).focus();
    await page.keyboard.press("Enter");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await expectUrlDoc(page, (d) => !at("gen0", 3301)(d));

    // Menu: Move to… Mod slot 8.
    await grid.getByRole("button", { name: "Actions for Point Strike" }).click();
    await page.getByRole("menuitem", { name: "Move to…" }).click();
    await page.getByRole("menuitem", { name: "Mod slot 8" }).click();
    await expectUrlDoc(page, (d) => at("gen7", 3303)(d));
    // Menu: Rank.
    await grid.getByRole("button", { name: "Actions for Point Strike" }).click();
    await page.getByRole("menuitem", { name: "Rank" }).click();
    await page.getByRole("menuitem", { name: "Rank 1", exact: true }).click();
    await expectUrlDoc(page, (d) => d.build.slots.some((s) => s.slot === "gen7" && "item" in s.content && s.content.item.rank === 1));
    // Right-click opens the same menu; Remove.
    await grid.getByRole("row", { name: /Point Strike/ }).click({ button: "right" });
    await page.getByRole("menuitem", { name: "Remove" }).click();
    await expectUrlDoc(page, (d) => !d.build.slots.some((s) => s.slot === "gen7"));
    // Delete on a focused tile.
    await grid.getByRole("row", { name: /Serration/ }).focus();
    await page.keyboard.press("Delete");
    await expectUrlDoc(page, (d) => d.build.slots.length === 0);
    await expectAxeClean(page, "after keyboard edits");
  });
});
