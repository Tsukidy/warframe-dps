// The results and target panes against the MSW mocks (src/mocks, with this feature's extra handlers): the first report
// renders the headline, one card per attack and group, the layer tabs and the enemy readout.
import { afterAll, beforeAll, beforeEach, describe, expect, it } from "vitest";
import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { mockServer } from "../../mocks/node";
import { renderWithProviders } from "../../test/render";
import { useAppStore } from "../../state/store";
import { newDocument } from "../../state/defaults";
import { ResultsPane } from "./ResultsPane";
import { TargetPane } from "../target/TargetPane";

beforeAll(() => mockServer.listen({ onUnhandledFrame: "error" }));
afterAll(() => mockServer.close());
beforeEach(() => {
  useAppStore.setState({ doc: newDocument(1214, 9002), ready: true, baseline: null });
  useAppStore.getState().setUi({ selectedAttack: 0, view: "armor", panels: {}, autoMc: true });
});

describe("results pane", () => {
  it("renders the headline and every attack and group of the armor view", async () => {
    renderWithProviders(<ResultsPane />);
    expect(await screen.findByTestId("headline-dps", {}, { timeout: 5000 })).toBeTruthy();
    const tabs = screen.getByRole("tablist", { name: "Damage layer" });
    expect(within(tabs).getAllByRole("tab").map((t) => t.textContent)).toEqual(["Armor", "Health", "Layered"]);
    const panel = screen.getByRole("tabpanel");
    expect(within(panel).getAllByTestId("attack-card")).toHaveLength(4);
    expect(within(panel).getByRole("article", { name: "Alt-Fire + Alt-Fire AoE" })).toBeTruthy();
    // Selecting a card moves the headline.
    await userEvent.click(within(panel).getByRole("button", { name: "Alt-Fire" }));
    expect(useAppStore.getState().ui.selectedAttack).toBe(1);
    expect(screen.getByTestId("headline").textContent).toContain("Alt-Fire");
  });

  it("shows the baseline bar with Δ once a baseline is pinned", async () => {
    renderWithProviders(<ResultsPane />);
    await screen.findByTestId("headline-dps", {}, { timeout: 5000 });
    useAppStore.getState().pinBaseline(null);
    expect(await screen.findByTestId("baseline-bar")).toBeTruthy();
    expect(screen.getByTestId("baseline-bar").textContent).toContain("no result");
  });
});

describe("target pane", () => {
  it("renders the enemy picker, the scaled enemy and the simulation settings", async () => {
    renderWithProviders(<TargetPane />);
    const box = await screen.findByRole("combobox", { name: "Enemy" }, { timeout: 5000 });
    expect((box as HTMLInputElement).value).toBe("Heavy Gunner");
    expect(await screen.findByTestId("enemy-readout", {}, { timeout: 5000 })).toBeTruthy();
    expect(screen.getByTestId("simulation-panel")).toBeTruthy();
    expect(screen.getByTestId("options-panel")).toBeTruthy();
  });
});
