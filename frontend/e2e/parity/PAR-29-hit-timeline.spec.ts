// PAR-29 (frontend.md §6 row 29): the extended queue timeline: per-hit cards (virtualized, wheel and drag scroll),
// reload markers, live status stacks, Heat episodes, and a table view.
import type { TimelineRequest } from "../../src/api/generated";
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, openBuild, results, W } from "./t31-helpers";

test("PAR-29 hit timeline with reloads, stacks and Heat episodes", async ({ page }) => {
  const reqs: TimelineRequest[] = [];
  page.on("request", (r) => {
    if (r.url().endsWith("/api/timeline")) reqs.push(r.postDataJSON() as TimelineRequest);
  });
  await openBuild(page, doc(W.furis, E.lancer));
  await expect(page.getByTestId("mc-strip")).toContainText("runs");
  await results(page).getByRole("button", { name: "Timeline of Normal Attack" }).click();
  const dialog = page.getByRole("dialog", { name: /Hit timeline · Normal Attack/ });
  await expect(dialog.getByTestId("timeline")).toBeVisible();
  // eval.seed is "auto": the dialog replays the last MC run's seed (server-api.md §6.2, API-1).
  expect(typeof reqs[0]?.seed).toBe("number");
  await expect(dialog.getByTestId("hit-card").first()).toContainText("#1");
  await expect(dialog.getByTestId("hit-card").first()).toContainText("First");
  await expect(dialog.getByTestId("heat-episodes")).toBeVisible();
  await expect(dialog.locator("[data-heat]").first()).toBeVisible();

  // Wheel scroll moves the strip; the first reload marker comes into view after the magazine (35 rounds).
  const strip = dialog.getByTestId("timeline-strip");
  await strip.hover();
  await page.mouse.wheel(0, 2000);
  await expect.poll(() => strip.evaluate((el) => el.scrollLeft)).toBeGreaterThan(0);
  await strip.evaluate((el) => (el.scrollLeft = 35 * 156 - 200));
  await expect(dialog.getByTestId("reload-marker").first()).toBeVisible();
  await expect(dialog.getByTestId("reload-marker").first()).toContainText("Reload 1");
  await expect(dialog.getByTestId("hit-card").filter({ hasText: "After reload" }).first()).toBeVisible();
  await expectAxeClean(page, "timeline cards");

  await dialog.getByRole("radio", { name: "Table" }).click();
  const table = dialog.getByRole("grid", { name: "Hits" });
  await expect(table.getByRole("columnheader", { name: "Stacks" })).toBeVisible();
  await expect(table.getByRole("row").nth(1)).toBeVisible();
  await expectAxeClean(page, "timeline table");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
});
