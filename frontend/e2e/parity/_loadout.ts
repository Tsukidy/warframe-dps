// Helpers of the loadout and share parity specs (T30; CONTRACTS.md T30): open a given document through the build-code
// route of whichever target runs (MSW or the server, so the specs stay target-neutral), and read the document back
// from the code in the URL.
import type { Page } from "@playwright/test";
import { expect } from "../fixtures";
import type { CalcInput, DecodeResponse } from "../../src/api/generated";
import { newDocument } from "../../src/state/defaults";

export { newDocument };

/** Weapons and enemies of the mini fixture (data/fixtures/mini). */
export const K = {
  braton: 1204,
  paris: 1206,
  kuvaKarak: 1205,
  furis: 1300,
  nikana: 1400,
  machete: 1402,
  catchmoon: 1600,
  balla: 1601,
  lancer: 9001,
  crewman: 9005,
} as const;

async function post<T>(page: Page, path: string, body: unknown): Promise<T> {
  const json: unknown = await page.evaluate(
    async ({ p, b }: { p: string; b: unknown }) => {
      const r = await fetch(p, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(b) });
      const parsed: unknown = await r.json();
      return parsed;
    },
    { p: path, b: body },
  );
  return json as T;
}

/** Opens the calculator on `doc` (encoded by the running target) and waits for the loadout. */
export async function openBuild(page: Page, doc: CalcInput): Promise<void> {
  await page.goto("/");
  await expect(page.getByTestId("loadout-pane")).toBeVisible();
  const { code } = await post<{ code: string }>(page, "/api/build/encode", doc);
  await page.goto(`/?b=${encodeURIComponent(code)}`);
  await expect(page.getByTestId("loadout-pane")).toBeVisible();
  await expect(page.getByTestId("mod-grid")).toBeVisible();
}

/** The document of the code currently in the URL (after the URL writer's debounce). */
export async function urlDoc(page: Page): Promise<CalcInput> {
  let code: string | null = null;
  await expect
    .poll(() => {
      code = new URL(page.url()).searchParams.get("b");
      return code;
    })
    .toMatch(/^wfd1-/);
  const res = await post<DecodeResponse>(page, "/api/build/decode", { text: code });
  return res.input;
}

/** Polls the URL's document until `check` holds. */
export async function expectUrlDoc(page: Page, check: (doc: CalcInput) => boolean | undefined): Promise<void> {
  await expect.poll(async () => check(await urlDoc(page)) === true, { timeout: 10_000 }).toBe(true);
}

/** The weapon's mod grid. */
export const modGrid = (page: Page) => page.getByTestId("mod-grid");

/** Opens the picker of a grid slot by its position and chooses an item by name. */
export async function placeInGrid(page: Page, index: number, name: string | RegExp): Promise<void> {
  await modGrid(page).getByRole("row").nth(index).click({ position: { x: 20, y: 20 } });
  const sheet = page.getByRole("dialog", { name: /Choose for/ });
  await sheet.getByRole("option", { name }).click();
  await expect(sheet).toBeHidden();
}

/** Opens the warframe panel. */
export async function openFramePanel(page: Page): Promise<void> {
  const trigger = page.getByRole("button", { name: /^Warframe/ });
  if ((await trigger.getAttribute("aria-expanded")) !== "true") await trigger.click();
  await expect(page.getByTestId("frame-body")).toBeVisible();
}
