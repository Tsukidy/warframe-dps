// Helpers of the target and results parity specs (T31: PAR-02, PAR-04, PAR-17 … PAR-29). Builds are opened through
// a mock share code in `?b=` (the MSW mocks decode `wfd1-mock-<base64url JSON>`, src/mocks/fixtures.ts), so a spec
// can start from any weapon, enemy and slot content before the loadout feature exists. The live-server target (T34,
// T38) needs real codes from `/api/build/encode` instead; `openBuild` is the one place to change.
import type { Locator, Page } from "@playwright/test";
import type { CalcInput } from "../../src/api/generated";
import { newDocument } from "../../src/state/defaults";
import { expect } from "../fixtures";

/** Fixture StableKeys (data/fixtures/mini). */
export const W = {
  bratonPrime: 1204,
  acceltra: 1207,
  rubico: 1210,
  stahlta: 1214,
  furis: 1300,
  machete: 1402,
  glory: 1500,
} as const;
export const E = {
  lancer: 9001,
  heavyGunner: 9002,
  kuvaTrokarian: 9003,
  eliteCrewman: 9005,
  hemocyte: 9006,
} as const;
/** Pressure Point (a weapon mod of the fixture). */
export const PRESSURE_POINT = 3330;

/** A new document (the UI's defaults) with optional edits. */
export function doc(weapon: number, enemy: number, edit?: (d: CalcInput) => void): CalcInput {
  const d = newDocument(weapon, enemy, 1000);
  edit?.(d);
  return d;
}

/** The mock share code of a document. */
export function mockCode(d: CalcInput): string {
  return `wfd1-mock-${Buffer.from(JSON.stringify(d), "utf8").toString("base64url")}`;
}

/** The document in a page URL's mock code (`?b=`), or undefined. */
export function docOfUrl(url: string): CalcInput | undefined {
  const b = new URL(url).searchParams.get("b");
  const m = b ? /^wfd1-mock-([A-Za-z0-9_-]+)$/.exec(b) : null;
  return m?.[1] ? (JSON.parse(Buffer.from(m[1], "base64url").toString("utf8")) as CalcInput) : undefined;
}

/** Opens the calculator on a document and waits for the first result. */
export async function openBuild(page: Page, d: CalcInput): Promise<void> {
  await page.goto(`/?b=${mockCode(d)}`);
  await expect(page.getByTestId("headline-dps")).toBeVisible();
}

/** Waits until the URL's document satisfies `pred` (the URL follows each report's code, debounced). */
export async function expectDoc(page: Page, pred: (d: CalcInput) => boolean, message?: string): Promise<CalcInput> {
  let last: CalcInput | undefined;
  await expect
    .poll(
      () => {
        last = docOfUrl(page.url());
        return last !== undefined && pred(last);
      },
      { message: message ?? "document in the URL", timeout: 10_000 },
    )
    .toBe(true);
  return last as CalcInput;
}

/** The target and results panes. */
export const target = (page: Page) => page.getByRole("region", { name: "Target" });
export const results = (page: Page) => page.getByRole("region", { name: "Results" });

/** Flips a React Aria switch by clicking its label (the input itself is visually hidden). */
export async function flip(sw: Locator): Promise<void> {
  await sw.locator("xpath=ancestor::label[1]").click();
}
