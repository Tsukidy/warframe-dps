// PAR-29 (frontend.md §6 row 29; 08 §8.9): the extended queue timeline: per-hit cards (virtualized, wheel and drag
// scroll) with crit factor, armor and armor DR, extra hits by kind, Debilitate's added procs, one-tick DoT values and
// the live stacks before the hit (game order); reload markers, Heat episodes, a table view and the run index (default
// 0). The fresh seed drawn when no simulation result exists (API-1) is tested in results/panes.test.tsx.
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
  expect(reqs[0]?.run).toBeUndefined();
  const first = dialog.getByTestId("hit-card").first();
  await expect(first).toContainText("#1");
  await expect(first).toContainText("First");
  await expect(first.getByTestId("hit-details")).toContainText("Crit factor");
  await expect(first.getByTestId("hit-details")).toContainText("Armor DR");
  // Hit 3 procs Slash (its one-tick value), hit 4 has extra hits, hit 6 has a Debilitate-added proc.
  await expect(dialog.getByTestId("hit-card").nth(2).getByTestId("tick-values")).toContainText("tick");
  await expect(dialog.getByTestId("hit-card").nth(3).getByTestId("extra-hits")).toContainText("Xata's Whisper");
  await expect(dialog.getByTestId("hit-card").nth(5).getByTestId("statuses-added")).toContainText("Added by Debilitate");
  await expect(dialog.getByTestId("hit-card").nth(5)).toContainText("Stacks before the hit (game order)");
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
  for (const c of ["Crit factor", "Armor", "Armor DR", "Extra hits", "Added by Debilitate", "One tick per proc", "Stacks before the hit (game order)"]) {
    await expect(table.getByRole("columnheader", { name: c, exact: true })).toBeAttached();
  }
  await expect(table.getByRole("row").nth(1)).toBeVisible();
  await expectAxeClean(page, "timeline table");

  // Another run of the same simulation (08 §8.9: run index chosen by the user).
  const run = dialog.getByRole("textbox", { name: "Simulation run" });
  await expect(run).toHaveValue("0");
  await run.fill("3");
  await run.press("Enter");
  await expect.poll(() => reqs.at(-1)?.run).toBe(3);
  expect(reqs.at(-1)?.seed).toBe(reqs[0]?.seed);
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
});
