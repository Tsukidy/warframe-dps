// Pure helpers of the results feature: views and selection, probes (engine.md §11.2), heavy roles (row 4), baseline
// deltas, chart rows, MC strip positions, timeline items (reloads and Heat episodes, 08 §8.9), stat changes.
import { describe, expect, it } from "vitest";
import type { CalcReport, Timeline, ViewEv, ViewReport } from "../../api/generated";
import {
  badgeRoles,
  baselineView,
  binTimes,
  clampAttack,
  delta,
  deviationOf,
  effectiveView,
  isExplicitHeavy,
  presentViews,
  probes,
  reportWarnings,
  shortEffectKey,
  splitSource,
  viewOf,
} from "./select";
import { seriesRows, typeRows } from "./charts";
import { stripPos } from "./McRangeStrip";
import { inHeat, timelineItems, timelineRequest } from "./HitTimelineDialog";
import { timelineSeed } from "./ResultsPane";
import { change } from "./WeaponStatsPanel";

function ev(dps: number): ViewEv {
  return {
    dps_window: dps,
    per_type: {},
    per_source: [],
    stacks: [],
    distinct_mean: 0,
    crit_tiers: [1, 0, 0, 0, 0, 0, 0, 0],
    series: [dps, dps],
    pending_dot: 0,
    hit_fresh: 0,
    ammo_window: 0,
  };
}

const vr = (view: ViewReport["view"], dps: number): ViewReport => ({ view, ev: ev(dps) });

function report(): CalcReport {
  return {
    data_version: "t",
    code: "wfd1-x",
    weapon: { attacks: [], extra: {} },
    enemy: { level: 1, pools: { OG: 0, SH: 0, HP: 1 }, armor0: 0, armor_eff: 0, dr: 0, innate_dr: { OG: 0, SH: 0, HP: 0 }, immune: [], faction_mods: {}, party: 1 },
    attacks: [
      { key: { slug: "a", idx: 0 }, name: "A", views: [vr("health", 10), vr("layered", 9), vr("armor", 7)] },
      { key: { slug: "b", idx: 1 }, name: "B", views: [vr("health", 20)] },
    ],
    groups: [{ members: [0, 1], combined: false, views: [vr("shield", 5)] }],
    conditions: [],
    touched_rows: [],
    violations: [],
    warnings: [],
    timing_us: 0,
  };
}

describe("views and selection", () => {
  it("lists present views in tab order, groups included", () => {
    expect(presentViews(report())).toEqual(["armor", "health", "shield", "layered"]);
    expect(presentViews(undefined)).toEqual([]);
  });
  it("falls back to the first present view", () => {
    expect(effectiveView(report(), "overguard")).toBe("armor");
    expect(effectiveView(report(), "health")).toBe("health");
  });
  it("clamps the selected attack", () => {
    expect(clampAttack(report(), 5)).toBe(1);
    expect(clampAttack(report(), -1)).toBe(0);
    expect(clampAttack(undefined, 3)).toBe(0);
  });
  it("finds a view of an attack", () => {
    expect(viewOf(report().attacks[0], "armor")?.ev.dps_window).toBe(7);
    expect(viewOf(report().attacks[1], "armor")).toBeUndefined();
  });
});

describe("probes and roles", () => {
  it("builds engine.md §11.2 probe paths", () => {
    expect(probes.view("normal_attack", "armor", "dps_window")).toBe("attack[normal_attack].view[armor].dps_window");
    expect(probes.attack("normal_attack", "cc")).toBe("attack[normal_attack].cc");
    expect(probes.enemy("pool.HP")).toBe("enemy.pool.HP");
    expect(probes.group(1, "dps_window")).toBe("group[1].dps_window");
  });
  it("treats heavy and heavy-slam roles or is_heavy as explicit heavy attacks", () => {
    expect(isExplicitHeavy({ roles: ["heavy"] })).toBe(true);
    expect(isExplicitHeavy({ roles: ["heavy_slam"] })).toBe(true);
    expect(isExplicitHeavy({ roles: ["normal"], is_heavy: true })).toBe(true);
    expect(isExplicitHeavy({ roles: ["slam"] })).toBe(false);
    expect(isExplicitHeavy(undefined)).toBe(false);
  });
  it("shows the display roles only, in a fixed order", () => {
    expect(badgeRoles({ roles: ["child", "radial", "normal", "explosion"] })).toEqual(["radial", "child", "explosion"]);
  });
});

describe("baseline", () => {
  it("matches the baseline attack by slug and computes Δ", () => {
    const base = report();
    expect(baselineView(base, { slug: "b", idx: 7 }, "health")?.dps_window).toBe(20);
    expect(delta(30, 20)).toBeCloseTo(0.5);
    expect(delta(30, 0)).toBeNull();
    expect(delta(undefined, 20)).toBeNull();
  });
});

describe("charts and strip", () => {
  it("builds DPS-over-time rows with the MC band", () => {
    const rows = seriesRows(ev(10), { runs: 1, seed: 0, dps_window: {} as never, series: [{ mean: 9, p10: 8, p90: 11 }], uptime: [], crit_hist: [1, 0, 0, 0, 0, 0, 0, 0], breakdown: [], pending_dot: 0 }, 0.5);
    expect(rows).toEqual([
      { t: 0.5, ev: 10, mean: 9, band: [8, 11] },
      { t: 1, ev: 10, mean: undefined, band: undefined },
    ]);
  });
  it("keeps nonzero types in spec order", () => {
    expect(typeRows({ SLA: 3, IMP: 1, HEA: 0 }).map((r) => r.type)).toEqual(["IMP", "SLA"]);
  });
  it("positions values on the min-max strip", () => {
    expect(stripPos(5, 0, 10)).toBe(50);
    expect(stripPos(-1, 0, 10)).toBe(0);
    expect(stripPos(3, 3, 3)).toBe(50);
  });
  it("computes base → modded changes", () => {
    expect(change(10, 15)).toBeCloseTo(0.5);
    expect(change(10, 10)).toBeNull();
    expect(change(0, 1)).toBeNull();
    expect(change("Infinity", 1)).toBeNull();
  });
});

describe("timeline", () => {
  const tl: Timeline = {
    duration: 3,
    hits: [1, 2, 3].map((n) => ({ n, t: n - 1, damage: 1, crit_tier: 0, extra_hits: [], statuses_applied: [], tick_values: {}, stacks: {}, flags: [] })),
    reloads: [{ n: 1, start: 1, end: 1.5 }],
    heat_episodes: [{ ignition: 1.5, end: 2.5 }],
    truncated: false,
  };
  it("puts reload markers between hits, before a hit at the same instant", () => {
    expect(timelineItems(tl).map((i) => (i.kind === "hit" ? `h${i.hit.n}` : `r${i.reload.n}`))).toEqual(["h1", "r1", "h2", "h3"]);
  });
  it("marks hits inside Heat episodes", () => {
    expect(inHeat(tl.heat_episodes, 2)).toBe(true);
    expect(inHeat(tl.heat_episodes, 1)).toBe(false);
    expect(timelineItems(tl).filter((i) => i.kind === "hit" && i.heat)).toHaveLength(1);
  });
});

describe("timeline request (08 §8.9, API-1)", () => {
  it("sends the run index only when it is not 0, and the seed when known", () => {
    const input = {} as never;
    expect(timelineRequest(input, { slug: "a", idx: 0 }, "armor", 7, 0)).toEqual({ input, attack: { slug: "a", idx: 0 }, view: "armor", limit: 2000, seed: 7 });
    expect(timelineRequest(input, { group: 1 }, "layered", undefined, 3)).toEqual({ input, attack: { group: 1 }, view: "layered", limit: 2000, run: 3 });
  });
  it("replays the fixed seed, else the MC report's seed; none without an MC report", () => {
    const mc = report();
    mc.groups[0]!.views[0]!.mc = { runs: 10, seed: 42 } as never;
    expect(timelineSeed(5, mc)).toBe(5);
    expect(timelineSeed("auto", mc)).toBe(42);
    expect(timelineSeed("auto", undefined)).toBeUndefined();
  });
});

describe("warnings", () => {
  const dev = (attack: string | number, view: string) => ({ key: "ev.mc_deviation", args: { attack, view }, severity: "warning" as const });
  it("adds the MC report's EV-MC deviation warnings to the EV warnings, once", () => {
    const evr = report();
    evr.warnings = [{ key: "item.draft", args: { item: 1 } }, dev("A", "armor")];
    const mcr = report();
    mcr.warnings = [dev("A", "armor"), dev("B", "health"), { key: "item.draft", args: { item: 1 } }];
    expect(reportWarnings(evr, mcr).map((w) => `${w.key}:${String(w.args.attack ?? w.args.item)}`)).toEqual([
      "item.draft:1",
      "ev.mc_deviation:A",
      "ev.mc_deviation:B",
    ]);
    expect(reportWarnings(evr, undefined)).toHaveLength(2);
  });
  it("matches a deviation to an attack by name or slug and to a group by label or index", () => {
    const ws = [dev("A + B", "shield"), dev("a", "armor")];
    expect(deviationOf(ws, ["A", "a"], "armor")).toBe(ws[1]);
    expect(deviationOf(ws, ["A", "a"], "shield")).toBeUndefined();
    expect(deviationOf(ws, ["A + B", 0], "shield")).toBe(ws[0]);
    expect(deviationOf([{ key: "ev.mc_deviation", args: { group: 0, view: "shield" } }], ["A + B", 0], "shield")).toBeTruthy();
  });
});

describe("source ids and bins", () => {
  it("splits SourceDps ids (08 §8.2) and shortens effect keys", () => {
    expect(splitSource("dot.SLA")).toEqual(["dot", "SLA"]);
    expect(splitSource("heat")).toEqual(["heat", undefined]);
    expect(splitSource("xh./Lotus/Mods/X#co")).toEqual(["xh", "/Lotus/Mods/X#co"]);
    expect(shortEffectKey("/Lotus/Upgrades/Mods/Rifle/WeaponStatusChanceSPMod#co")).toBe("WeaponStatusChanceSPMod #co");
  });
  it("gives the end time of every bin", () => {
    expect(binTimes(3, 0.5)).toEqual([0.5, 1, 1.5]);
  });
});
