// PAR-25 (frontend.md §6 row 25, §5 "Seed"): with eval.seed = "auto" every MC request draws a new seed, so every
// change re-rolls; "re-roll" forces one; the headline is the deterministic EV and does not change; the code keeps
// "auto"; a fixed seed is stored in the code and not repeated in the request.
import type { Request } from "@playwright/test";
import type { CalcRequest } from "../../src/api/generated";
import { test, expect, expectAxeClean } from "../fixtures";
import { doc, E, expectDoc, openBuild, target, W } from "./t31-helpers";

test("PAR-25 random queue re-rolled on every change", async ({ page }) => {
  const seeds: (number | undefined)[] = [];
  page.on("request", (r: Request) => {
    if (r.url().endsWith("/api/calc") && r.method() === "POST") {
      const body = r.postDataJSON() as CalcRequest;
      if (body.want.mc) seeds.push(body.want.mc.seed);
    }
  });
  await openBuild(page, doc(W.bratonPrime, E.lancer));
  await expect.poll(() => seeds.length).toBeGreaterThan(0);
  const headline = page.getByTestId("headline-dps");
  const ev = await headline.innerText();

  const n0 = seeds.length;
  await target(page).getByRole("button", { name: "Re-roll" }).click();
  await expect.poll(() => seeds.length).toBeGreaterThan(n0);
  await expect(headline).toHaveText(ev);
  const n1 = seeds.length;
  const level = target(page).getByRole("textbox", { name: "Level" });
  await level.fill("30");
  await level.press("Enter");
  await expect.poll(() => seeds.length).toBeGreaterThan(n1);
  const drawn = seeds.filter((s): s is number => typeof s === "number");
  expect(new Set(drawn).size).toBe(drawn.length);
  await expectDoc(page, (d) => d.scenario.eval.seed === "auto", "code keeps auto");
  await expect(target(page).getByTestId("mc-seed")).toContainText(String(drawn[drawn.length - 1]));

  // A fixed seed: stored in the code, not sent in want.mc.
  await target(page).getByRole("radio", { name: "Fixed" }).click();
  await expectDoc(page, (d) => typeof d.scenario.eval.seed === "number", "fixed seed in the code");
  const n2 = seeds.length;
  await level.fill("31");
  await level.press("Enter");
  await expect.poll(() => seeds.length).toBeGreaterThan(n2);
  expect(seeds[seeds.length - 1]).toBeUndefined();
  await expect(target(page).getByRole("button", { name: "Re-roll" })).toBeDisabled();
  await expectAxeClean(page, "re-roll");
});
