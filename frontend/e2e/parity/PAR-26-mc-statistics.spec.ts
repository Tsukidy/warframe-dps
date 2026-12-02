// PAR-26 (frontend.md §6 row 26): many runs (default 1000) with mean, median, min, max and percentiles; the tooltip
// "Min / Median / Mean / Max".
import type { CalcRequest } from "../../src/api/generated";
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, openBuild, target, W } from "./t31-helpers";

test("PAR-26 average over many runs with min / median / max", async ({ page }) => {
  const runs: number[] = [];
  page.on("request", (r) => {
    if (r.url().endsWith("/api/calc") && r.method() === "POST") {
      const b = r.postDataJSON() as CalcRequest;
      if (b.want.mc?.runs !== undefined) runs.push(b.want.mc.runs);
    }
  });
  await openBuild(page, doc(W.bratonPrime, E.lancer));
  const strip = page.getByTestId("mc-strip");
  await expect(strip).toContainText("Median");
  await expect(strip).toContainText("p5–p95");
  await expect(strip).toContainText("95 % CI");
  await expect(strip).toContainText("Min");
  await expect(strip).toContainText("Max");
  await expect(strip).toContainText("1,000 runs");
  await strip.getByRole("button").focus();
  await expect(page.getByRole("tooltip")).toContainText("Min / Median / Mean / Max");
  await expectAxeClean(page, "mc statistics");

  const field = target(page).getByRole("textbox", { name: "Simulation runs" });
  await field.fill("500");
  await field.press("Enter");
  await expect.poll(() => runs[runs.length - 1]).toBe(500);
  await expect(strip).toContainText("500 runs");
});
