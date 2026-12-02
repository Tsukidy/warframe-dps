// MSW handlers of the target and results features (T31; CONTRACTS.md T12 "Feature tasks add handlers in
// src/mocks/extra/<task>.ts"). They enrich the base mocks so the parity e2e specs (PAR-02, 04, 17-29) can exercise
// every panel before the live API exists (T34):
// - `/api/schema`: the 43 toggle descriptors of `data/curated/rules/toggles.toml` (snapshot `T31.toggles.json`,
//   regenerated with the command below) and the melee-plan parameters of `wfd-data` `catalog.rs`;
// - `/api/weapons/:key`: attack groups (a parent and its child attacks, 08 E-8.23) and zoom levels on sniper rifles;
// - `/api/enemies/:key`: the unique-DR note of the fixture's attenuation enemy (Hemocyte, `special_dr.toml`);
// - `/api/calc`: every present layer view plus "layered" with a TTK, groups, MC parity rows, conditions of the
//   installed items, draft-item warnings, touched register rows, a scaled enemy panel;
// - `/api/timeline` and `/api/explain`: a deterministic run and an explanation.
//
// Every number here is a synthetic placeholder (deterministic functions of the document), not an engine value; no
// test may treat it as one. Snapshot command (repository root):
//   python3 -c "import tomllib,json;d=tomllib.load(open('data/curated/rules/toggles.toml','rb'));json.dump([{**{k:t[k] for k in ('id','field','group','label','help','control')},'default':t.get('default'),'advanced':bool(t.get('advanced',False)),**({'visible_if':t['visible_if']} if 'visible_if' in t else {})} for t in d['toggle']],open('frontend/src/mocks/extra/T31.toggles.json','w'),indent=1)"
import { http, HttpResponse, type RequestHandler } from "msw";
import type {
  AttackGroupView,
  CalcReport,
  CalcRequest,
  ConditionView,
  EnemyLayer,
  ErrorResponse,
  ExplainRequest,
  Explanation,
  GroupReport,
  HeatEpisode,
  MeleePlanParam,
  MeleePlanSchema,
  Message,
  ReloadRecord,
  ScenarioSchema,
  StatusType,
  Timeline,
  TimelineHit,
  TimelineRequest,
  ToggleSchema,
  View,
  ViewMc,
  ViewReport,
  WeaponDetail,
} from "../../api/generated";
import { calcReport, digest, encodeMock, enemyDetail, schema } from "../fixtures";
import { weaponDetailT30, withLoadoutReport } from "./T30";
import togglesJson from "./T31.toggles.json";

const A = "/api";

/** The melee plans and their parameters as `wfd-data` `catalog.rs` builds `ScenarioSchema.melee_plans`. */
export const MOCK_MELEE_PLANS: MeleePlanSchema[] = (
  [
    ["auto", []],
    ["light_loop", []],
    ["slide_loop", []],
    [
      "heavy_loop",
      [
        { key: "policy", kind: "select", default: "full_regen", options: ["full_regen", "back_to_back"] },
        { key: "heavy_cancel", kind: "number", default: null },
      ],
    ],
    ["build_spend", [{ key: "k", kind: "number", default: null }]],
    ["tennokai", []],
    ["slam_loop", [{ key: "t_slam", kind: "number", default: 1 }]],
    ["heavy_slam_loop", [{ key: "t_slam", kind: "number", default: 1 }]],
    ["glaive_cycle", [{ key: "throw", kind: "select", default: "charged", options: ["charged", "quick"] }]],
    ["cycle_loop", []],
    ["data_attack_loop", [{ key: "t_cyc", kind: "number", default: null }]],
  ] satisfies [MeleePlanSchema["id"], MeleePlanParam[]][]
).map(([id, params]) => ({ id, label: `plan.${id}.label`, help: `plan.${id}.help`, params }));

export function mockSchema(): ScenarioSchema {
  return { ...schema(), toggles: togglesJson as unknown as ToggleSchema[], melee_plans: MOCK_MELEE_PLANS };
}

/** Groups of a weapon: each parent with its child attacks (08 E-8.23), summed and combinable. */
export function mockGroups(w: WeaponDetail): AttackGroupView[] {
  const out: AttackGroupView[] = [];
  w.attacks.forEach((a, i) => {
    const children = w.attacks.map((c, j) => (c.parent === i ? j : -1)).filter((j) => j >= 0);
    if (children.length > 0) out.push({ members: [i, ...children], combinable: true, summed: true });
    void a;
  });
  return out;
}

export function mockWeapon(key: number): WeaponDetail | undefined {
  const w = weaponDetailT30(key);
  if (!w) return undefined;
  return {
    ...w,
    groups: mockGroups(w),
    zoom: w.class === "sniper" ? [{ name: "Zoom 1", effects_text: [] }, { name: "Zoom 2", effects_text: [] }] : w.zoom,
  };
}

/** The fixture's attenuation enemy (`special_dr.toml` row with `mdps_frac`: Hemocyte). */
const ATTENUATION_ENEMIES = new Set([9006]);

const LAYER_VIEW: Record<EnemyLayer, View | null> = { HP: "health", AR: "armor", SH: "shield", OG: "overguard" };
const VIEW_FACTOR: Record<View, number> = { health: 1, armor: 0.7, shield: 0.9, overguard: 0.8, layered: 0.85 };

function hasHeat(weaponKey: number): boolean {
  const w = digest.weapons.find((x) => x.key === weaponKey);
  return (w?.attacks ?? []).some((a) => (a.base.HEA ?? 0) > 0);
}

/** A seeded pseudo-random factor in [0.9, 1.1] (a different MC run per seed). */
function jitter(seed: number, salt: number): number {
  const x = Math.sin(seed * 12.9898 + salt * 78.233) * 43758.5453;
  return 0.9 + 0.2 * (x - Math.floor(x));
}

function parityOf(dps: number, perShot: number, seed: number, armor: boolean, killed: boolean): NonNullable<ViewMc["parity"]> {
  const j = jitter(seed, 1);
  return {
    queue_dps: dps * j,
    queue_dps_min: dps * 0.85,
    queue_dps_max: dps * 1.15,
    avg_direct: perShot * 0.8,
    avg_status: perShot * 0.2,
    avg_total: perShot,
    median_total: perShot * 0.95,
    ttk: killed ? (armor ? 2.4 : 1.6) * j : null,
  };
}

export function mockCalc(req: CalcRequest): CalcReport {
  const code = encodeMock(req.input);
  const base = calcReport(req, code);
  const input = req.input;
  const enemy = digest.enemies.find((e) => e.key === input.scenario.enemy.enemy);
  const w = mockWeapon(input.build.weapon);
  const layers = enemy?.layers ?? ["HP"];
  const views: View[] = [...layers.map((l) => LAYER_VIEW[l]).filter((v): v is View => v !== null), "layered"];
  const seed = req.want.mc?.seed ?? (typeof input.scenario.eval.seed === "number" ? input.scenario.eval.seed : 0);
  const scale = enemy ? Math.max(1, input.scenario.enemy.level / Math.max(1, enemy.base_level)) : 1;
  const pools = {
    OG: (enemy?.base.overguard ?? 0) * scale,
    SH: (enemy?.base.shield ?? 0) * scale,
    HP: (enemy?.base.health ?? 0) * scale,
  };
  const total = pools.OG + pools.SH + pools.HP;
  const strip = input.scenario.toggles.armor_strip;
  const armor0 = (enemy?.base.armor ?? 0) * Math.sqrt(scale);
  const armorEff = armor0 * (1 - strip);

  const reshape = (src: ViewReport[]): ViewReport[] => {
    const tmpl = src.find((v) => v.view === "health") ?? src[0];
    if (!tmpl) return [];
    return views.map((view) => {
      const f = VIEW_FACTOR[view];
      const dps = (tmpl.ev.dps_window / VIEW_FACTOR.health) * f;
      const killed = dps > 0 && total / dps <= input.scenario.eval.ttk_horizon_s;
      const ev = {
        ...tmpl.ev,
        dps_window: dps,
        dps_burst: dps * 1.1,
        dps_sustained: dps * 0.9,
        series: tmpl.ev.series.map((x, i) => x * f * (i === 0 ? 1.1 : 1)),
        per_source: [
          { source: "direct", dps: dps * 0.8 },
          { source: "dot", dps: dps * 0.2 },
        ],
        stacks: [{ status: "SLA" as StatusType, mean: 2.5, p_any: 0.9, p_cap: 0 }],
        uptime: [{ status: "SLA" as StatusType, uptime: tmpl.ev.series.map((_, i) => Math.min(1, 0.3 + 0.1 * i)), mean_stacks: tmpl.ev.series.map((_, i) => Math.min(5, i)) }],
        ...(view === "layered"
          ? {
              ttk: killed
                ? { band: "killed" as const, seconds: total / dps, kappa: 1, shots_to_kill: Math.ceil(total / Math.max(1, tmpl.ev.per_shot ?? 1)), shield_regen_possible: pools.SH > 0 }
                : { band: "never" as const, seconds: null, shield_regen_possible: pools.SH > 0 },
            }
          : {}),
      };
      const mc: ViewMc | undefined = tmpl.mc
        ? {
            ...tmpl.mc,
            dps_window: { ...tmpl.mc.dps_window, mean: dps * jitter(seed, 2), median: dps * jitter(seed, 3), min: dps * 0.8, max: dps * 1.2, p5: dps * 0.88, p95: dps * 1.12, p25: dps * 0.95, p75: dps * 1.05, ci95: [dps * 0.99, dps * 1.01], sd: dps * 0.05 },
            series: tmpl.mc.series.map((b) => ({ mean: b.mean * f, p10: b.p10 * f, p90: b.p90 * f })),
            ...(view === "layered"
              ? { ttk: { kill_probability: killed ? 0.97 : 0.2, median: killed ? total / dps : null, p5: killed ? (total / dps) * 0.8 : null, p95: killed ? (total / dps) * 1.3 : null, shield_regen_possible: pools.SH > 0 } }
              : req.want.parity
                ? { parity: parityOf(dps, tmpl.ev.per_shot ?? 0, seed, view === "armor", killed) }
                : {}),
          }
        : undefined;
      return { view, ev, ...(mc ? { mc } : {}) };
    });
  };

  const attacks = base.attacks.map((a) => ({ ...a, views: reshape(a.views) }));
  const combine = input.scenario.toggles.combine_groups;
  const groups: GroupReport[] = (w ? mockGroups(w) : []).map((g, gi) => {
    const members = g.members.map((m) => attacks[m]).filter((x) => x !== undefined);
    const gviews: ViewReport[] = views.map((view) => {
      const parts = members.map((m) => m.views.find((v) => v.view === view)).filter((v) => v !== undefined);
      const first = parts[0];
      const sum = parts.reduce((s, v) => s + v.ev.dps_window, 0);
      const ev = { ...(first?.ev ?? attacks[0]!.views[0]!.ev), dps_window: sum, dps_burst: sum * 1.1, dps_sustained: sum * 0.9 };
      const mc = first?.mc ? { ...first.mc, ...(first.mc.parity ? { parity: { ...first.mc.parity, queue_dps: sum } } : {}) } : undefined;
      return { view, ev, ...(mc ? { mc } : {}) };
    });
    return { members: g.members, combined: combine === null ? false : combine.includes(gi), views: gviews };
  });

  const mode = input.scenario.conditions.mode;
  const treatment = mode === "all_max" ? "on" : mode === "none" ? "off" : "simulated";
  const conditions: ConditionView[] = input.build.slots.flatMap((s) => {
    if (!("item" in s.content)) return [];
    const item = digest.items.find((i) => i.key === (s.content as { item: { item: number } }).item.item);
    if (!item || item.kind !== "weapon_mod") return [];
    const effect = `${item.unique_name}#0`;
    const override = input.scenario.conditions.overrides[effect];
    return [{ effect, item: item.key, class: ["b"], treatment, value: mode === "none" ? 0 : 1, ...(override ? { override } : {}) }];
  });
  const warnings: Message[] = input.build.slots.flatMap((s) => {
    if (!("item" in s.content)) return [];
    const key = s.content.item.item;
    const item = digest.items.find((i) => i.key === key);
    return item && item.status === "draft" ? [{ key: "item.draft", args: { item: key }, severity: "warning" as const }] : [];
  });
  const touched = [
    ...(enemy && input.scenario.enemy.level > enemy.base_level ? ["D-045"] : []),
    ...(req.want.parity && layers.includes("AR") ? ["D-802"] : []),
  ];
  const special = ATTENUATION_ENEMIES.has(input.scenario.enemy.enemy) && input.scenario.toggles.unique_dr;
  const facMods = Object.fromEntries(Object.entries(enemy?.faction_mods ?? {}).filter(([, v]) => v !== 1));

  const wd = w;
  const modFactor = 1 + 0.25 * input.build.slots.length;
  return {
    ...base,
    attacks,
    groups,
    conditions,
    warnings,
    touched_rows: touched,
    weapon: {
      ...base.weapon,
      attacks: base.weapon.attacks.map((a, i) => {
        const da = wd?.attacks[i];
        // Synthetic: the per-type damage follows the number of filled slots (as the base mock's DPS), so the panel
        // changes with the build (PAR-05, CONTRACTS.md T30-R1).
        const perType = Object.fromEntries(
          Object.entries(da?.base ?? {})
            .filter(([, v]) => v > 0)
            .map(([k, v]) => [k, v * modFactor]),
        );
        return { ...a, modded: { ...a.modded, cc: a.base.cc * 1.5 }, per_type: perType, total: a.total * modFactor };
      }),
      ...(wd?.magazine ? { magazine: { base: wd.magazine.size, modded: wd.magazine.size } } : {}),
      ...(wd?.reload.time !== undefined ? { reload: { base: wd.reload.time, modded: wd.reload.time } } : {}),
    },
    enemy: {
      ...base.enemy,
      pools,
      armor0,
      armor_eff: armorEff,
      dr: armorEff / (armorEff + 300),
      faction_mods: facMods,
      ...(special ? { special_dr: { key: "enemy.special_dr.attenuation", args: {} } } : {}),
    },
  };
}

/** A deterministic run (API-1: a seed is required when `eval.seed` is "auto"). */
export function mockTimeline(req: TimelineRequest): Timeline | ErrorResponse {
  const ev = req.input.scenario.eval;
  if (ev.seed === "auto" && req.seed === undefined) {
    return { error: { key: "api.invalid", args: {} } };
  }
  const seed = (req.seed ?? (typeof ev.seed === "number" ? ev.seed : 0)) + 7919 * (req.run ?? 0);
  const w = mockWeapon(req.input.build.weapon);
  const melee = w?.slot === "melee";
  const enemy = digest.enemies.find((e) => e.key === req.input.scenario.enemy.enemy);
  const armor = (enemy?.base.armor ?? 0) * (1 - req.input.scenario.toggles.armor_strip);
  const attackIdx = "group" in req.attack ? (mockGroups(w as WeaponDetail)[req.attack.group]?.members[0] ?? 0) : req.attack.idx;
  const a = w?.attacks[attackIdx];
  const rate = a && typeof a.fire.rate === "number" && a.fire.rate > 0 ? a.fire.rate : 1;
  const mag = w?.magazine && !w.magazine.infinite ? w.magazine.size : Infinity;
  const reloadTime = w?.reload.time ?? 1;
  const hits: TimelineHit[] = [];
  const reloads: ReloadRecord[] = [];
  const limit = req.limit ?? 2000;
  let t = 0;
  let inMag = 0;
  let afterReload = false;
  while (t <= ev.window_s && hits.length < limit) {
    if (inMag >= mag) {
      reloads.push({ n: reloads.length + 1, start: t, end: t + reloadTime });
      t += reloadTime;
      inMag = 0;
      afterReload = true;
      continue;
    }
    const n = hits.length + 1;
    const j = jitter(seed, n);
    const tier = j > 1.05 ? 2 : j > 0.97 ? 1 : 0;
    const proc = n % 3 === 0;
    hits.push({
      n,
      t,
      damage: 100 * j * (1 + tier),
      crit_tier: tier,
      crit_mult: 1 + 1.5 * tier,
      ...(armor > 0 ? { armor_eff: armor, armor_reduction: armor / (armor + 300) } : {}),
      ...(melee ? { stance_mult: 1.5, heavy_combo_mult: 1 } : {}),
      extra_hits: n % 4 === 0 ? [{ kind: "xata", damage: 26 * j }, { kind: "/Lotus/Upgrades/Mods/Mock/Extra#0", damage: 5 }] : [],
      statuses_applied: proc ? ["SLA"] : [],
      ...(n % 6 === 0 ? { statuses_added: ["TOX"] } : {}),
      tick_values: proc ? { SLA: 35 * j } : {},
      // Before the hit (CD-04): the hit's own proc is not counted yet.
      stacks: { SLA: Math.min(10, Math.floor((n - 1) / 3)) },
      flags: [...(n === 1 ? (["first"] as const) : []), ...(afterReload ? (["after_reload"] as const) : [])],
    });
    afterReload = false;
    inMag += 1;
    t += 1 / rate;
  }
  const last = hits[hits.length - 1];
  if (last) last.flags = [...last.flags, "last"];
  const heat: HeatEpisode[] = hasHeat(req.input.build.weapon) && hits[0] ? [{ ignition: hits[0].t, end: Math.min(ev.window_s, hits[0].t + 6) }] : [];
  return { duration: ev.window_s, hits, reloads, heat_episodes: heat, truncated: hits.length >= limit };
}

/** An explanation of the view and enemy probes the results pane links to. */
export function mockExplain(req: ExplainRequest): Explanation | undefined {
  const report = mockCalc({ input: req.input, want: {} });
  const m = /^attack\[([^\]]+)\]\.view\[([a-z]+)\]\.(dps_window|dps_burst|dps_sustained|ttk)$/.exec(req.probe);
  let value: number | undefined;
  if (m) {
    const a = report.attacks.find((x) => x.key.slug === m[1]);
    const v = a?.views.find((x) => x.view === m[2])?.ev;
    const name = m[3] as "dps_window" | "dps_burst" | "dps_sustained" | "ttk";
    value = name === "ttk" ? (v?.ttk?.seconds ?? undefined) : v?.[name];
  } else if (req.probe === "enemy.armor_eff") value = report.enemy.armor_eff;
  else if (req.probe === "enemy.dr") value = report.enemy.dr;
  else if (/^enemy\.pool\.(HP|SH|OG)$/.test(req.probe)) value = report.enemy.pools[req.probe.slice(-2) as "HP" | "SH" | "OG"];
  if (value === undefined) return undefined;
  return {
    probe: req.probe,
    value,
    equation: "E-8.13",
    formula: { key: "explain.mock", args: {} },
    inputs: [{ probe: `${req.probe}.input`, label: { key: "explain.mock.input", args: {} }, value: value / 2 }],
    contributions: [],
    rows: [],
  };
}

export const handlers: RequestHandler[] = [
  http.get(`${A}/schema`, () => HttpResponse.json(mockSchema())),
  http.get(`${A}/weapons/:key`, ({ params }) => {
    const d = mockWeapon(Number(params.key));
    return d
      ? HttpResponse.json(d)
      : HttpResponse.json({ error: { key: "api.not_found", args: { what: "weapon", id: String(params.key) } } } satisfies ErrorResponse, { status: 404 });
  }),
  http.get(`${A}/enemies/:key`, ({ params }) => {
    const key = Number(params.key);
    const d = enemyDetail(key);
    if (!d) {
      return HttpResponse.json({ error: { key: "api.not_found", args: { what: "enemy", id: String(params.key) } } } satisfies ErrorResponse, { status: 404 });
    }
    return HttpResponse.json(
      ATTENUATION_ENEMIES.has(key) ? { ...d, special_dr: { kind: "attenuation", note: { key: "enemy.special_dr.attenuation", args: {} } } } : d,
    );
  }),
  http.post(`${A}/calc`, async ({ request }) => {
    const req = (await request.json()) as CalcRequest;
    return HttpResponse.json(withLoadoutReport(mockCalc(req), req));
  }),
  http.post(`${A}/timeline`, async ({ request }) => {
    const r = mockTimeline((await request.json()) as TimelineRequest);
    return "error" in r ? HttpResponse.json(r, { status: 422 }) : HttpResponse.json(r);
  }),
  http.post(`${A}/explain`, async ({ request }) => {
    const req = (await request.json()) as ExplainRequest;
    const x = mockExplain(req);
    return x
      ? HttpResponse.json(x)
      : HttpResponse.json({ error: { key: "engine.probe_unknown", args: { probe: req.probe } } } satisfies ErrorResponse, { status: 404 });
  }),
];
