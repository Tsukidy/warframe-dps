// Share and import (frontend.md §9; PAR-31, PAR-32) against the MSW mocks: the bare code is copied, a code is decoded
// and its report shown before applying, Undo restores the previous build, failures show the server's message.
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { http, HttpResponse } from "msw";
import { mockServer } from "../../mocks/node";
import { encodeMock } from "../../mocks/fixtures";
import { renderWithProviders } from "../../test/render";
import { useAppStore } from "../../state/store";
import { newDocument } from "../../state/defaults";
import type { DecodeResponse } from "../../api/generated";
import { ShareDialog } from "./ShareDialog";
import { ImportDialog } from "./ImportDialog";
import { reportGroups } from "./ImportReport";

// MSW 3 names the strict option `onUnhandledFrame` (as src/mocks/handlers.test.ts uses it).
beforeAll(() => mockServer.listen({ onUnhandledFrame: "error" }));
afterAll(() => mockServer.close());
afterEach(() => {
  mockServer.resetHandlers();
  vi.unstubAllGlobals();
  useAppStore.getState().setBootDecode(null);
});

const EMPTY = { unmapped: [], converted: [], defaults_applied: [], retired_items: [], warnings: [] };

describe("ShareDialog", () => {
  it("shows the bare code of the current build and copies it", async () => {
    const doc = newDocument(1204, 9001);
    useAppStore.getState().replaceDoc(doc, { record: false });
    useAppStore.getState().setUi({ autoMc: false });
    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
    renderWithProviders(<ShareDialog isOpen onOpenChange={() => undefined} />);
    const code = await screen.findByTestId("share-code");
    await waitFor(() => expect((code as HTMLInputElement).value).toBe(encodeMock(doc)));
    await userEvent.click(screen.getByRole("button", { name: "Copy code" }));
    expect(writeText).toHaveBeenCalledWith(encodeMock(doc));
    expect(screen.getByTestId("share-status").textContent).toBe("Code copied to the clipboard.");
    // The local URL is offered too, with the code in `b`.
    expect(screen.getByRole<HTMLInputElement>("textbox", { name: "Link on this computer" }).value).toContain(`b=${encodeMock(doc)}`);
  });

  it("explains a blocked clipboard", async () => {
    useAppStore.getState().replaceDoc(newDocument(1204, 9001), { record: false });
    Object.defineProperty(navigator, "clipboard", { value: { writeText: () => Promise.reject(new Error("denied")) }, configurable: true });
    renderWithProviders(<ShareDialog isOpen onOpenChange={() => undefined} />);
    await userEvent.click(await screen.findByRole("button", { name: "Copy code" }));
    expect(screen.getByTestId("share-status").textContent).toContain("Ctrl+C");
  });
});

describe("ImportDialog", () => {
  it("decodes a code, shows the report, applies it and undoes", async () => {
    const before = newDocument(1204, 9001);
    useAppStore.getState().replaceDoc(before, { record: false });
    const target = newDocument(1400, 9001);
    target.build.slots = [{ slot: "gen0", content: { item: { item: 3330 } } }];
    renderWithProviders(<ImportDialog isOpen onOpenChange={() => undefined} />);
    await userEvent.click(screen.getByRole("textbox", { name: "Build code or link" }));
    await userEvent.paste(encodeMock(target));
    await userEvent.click(screen.getByRole("button", { name: "Read" }));
    const report = await screen.findByTestId("import-report");
    expect(report.textContent).toContain("warframe-dps build code");
    expect(report.textContent).toContain("Everything was imported without changes.");
    await userEvent.click(screen.getByRole("button", { name: "Apply build" }));
    expect(useAppStore.getState().doc).toEqual(target);
    expect(screen.getByRole("status").textContent).toBe("The build was imported.");
    await userEvent.click(screen.getByRole("button", { name: "Undo" }));
    expect(useAppStore.getState().doc).toEqual(before);
  });

  it("lists what an inspiration link could not map", async () => {
    const res: DecodeResponse = {
      input: newDocument(1204, 9001),
      source: "inspiration_lz",
      report: {
        ...EMPTY,
        unmapped: [{ field: "m.3", value: "Foo" }],
        converted: [{ key: "import.converted", args: { field: "o.t", from: "100", to: "1" } }],
        defaults_applied: [{ key: "import.default_applied", args: { field: "o.v.stucks", value: "0" } }],
        retired_items: [3301],
      },
    };
    mockServer.use(http.post("/api/build/decode", () => HttpResponse.json(res)));
    renderWithProviders(<ImportDialog isOpen onOpenChange={() => undefined} />);
    await userEvent.type(screen.getByRole("textbox", { name: "Build code or link" }), "https://warframe-damage.com/?p=abc&n=1");
    await userEvent.click(screen.getByRole("button", { name: "Read" }));
    const report = await screen.findByTestId("import-report");
    expect(report.textContent).toContain("warframe-damage.com link");
    expect(within(report).getByRole("region", { name: "Not imported" }).textContent).toContain("Not imported: m.3 = Foo.");
    expect(within(report).getByRole("region", { name: "Converted" }).textContent).toContain("o.t converted from 100 to 1.");
    expect(within(report).getByRole("region", { name: "Defaults applied" }).textContent).toContain("o.v.stucks set to 0.");
    await waitFor(() =>
      expect(within(report).getByRole("region", { name: "Removed items" }).textContent).toContain("Item Serration no longer exists"),
    );
  });

  it("shows why a text does not decode", async () => {
    renderWithProviders(<ImportDialog isOpen onOpenChange={() => undefined} />);
    await userEvent.type(screen.getByRole("textbox", { name: "Build code or link" }), "nonsense");
    await userEvent.click(screen.getByRole("button", { name: "Read" }));
    expect((await screen.findByRole("alert")).textContent).toContain("This is not a build code or a supported link.");
  });

  it("shows and dismisses the report of the boot code", async () => {
    useAppStore.getState().setBootDecode({ code: "wfd1-x", report: { ...EMPTY, warnings: [{ key: "import.migrated", args: { from: 1, to: 2 } }] } });
    renderWithProviders(<ImportDialog isOpen onOpenChange={() => undefined} />);
    const region = screen.getByRole("region", { name: "Changes made while loading the opened link" });
    expect(region.textContent).toContain("Converted from code version 1 to 2.");
    await userEvent.click(within(region).getByRole("button", { name: "Dismiss" }));
    expect(useAppStore.getState().bootDecode).toBeNull();
  });

  it("groups report lines in a fixed order", () => {
    expect(reportGroups({ ...EMPTY, warnings: [{ key: "import.migrated", args: { from: 1, to: 2 } }], retired_items: [1] }).map((g) => g.id)).toEqual([
      "share.report.warnings",
      "share.report.retired",
    ]);
  });
});
