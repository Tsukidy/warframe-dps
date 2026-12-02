// MSW additions of T30 (CONTRACTS.md T12 "Mocks": feature tasks add handlers in `src/mocks/extra/<task>.ts`, which
// take precedence). They give the loadout feature the detail fields the base digest leaves out, taken from the mini
// fixture records (data/fixtures/mini: `weapons/secondary.json` Furis `incarnon.tiers`, `stances.json` +
// `combo_tables.json` table 0 for Blind Justice, `modular.json` grips/loaders/links, `weapons/primary.json` Kuva Karak
// `progenitor`, `weapons/melee.json` melee classes, `items/weapon_mod.json` Sentient Incision `target_weakness`,
// `rules/factions.toml` weakness column = 01 Table 4.10-A), and slot-aware candidates. Legality, capacity and riven
// ranges here are synthetic placeholders (like the base calc numbers), never server or engine results.
import { http, HttpResponse, type RequestHandler } from "msw";
import type {
  CalcReport,
  CalcRequest,
  Candidate,
  CandidatesRequest,
  ComboView,
  ItemDetail,
  MeleeView,
  Message,
  RivenTraitRange,
  WeaponDetail,
  WeaponSlot,
} from "../../api/generated";
import { calcReport, catalog, digest, encodeMock, itemDetail, weaponDetail } from "../fixtures";
import { rivenRole } from "../../features/loadout/model";

const A = "/api";

const BLIND_JUSTICE = 3370;
const COMBOS: ComboView[] = (
  ["neutral", "forward", "block", "forward_block", "slide", "aerial", "wall", "finisher", "slam", "heavy"] as const
).map((k) => ({ key: k, kind: k, name: k.replace("_", " "), source: "stance" }));

const MELEE: Record<number, MeleeView> = {
  1400: { class: "nikana", plans: ["auto", "light_loop", "slide_loop", "heavy_loop", "build_spend", "slam_loop"], heavy: 3, ability_combo: false },
  1401: { class: "tonfa", plans: ["auto", "light_loop", "heavy_loop", "build_spend"], heavy: 4, ability_combo: false },
  1402: { class: "machete", plans: ["auto", "light_loop", "heavy_loop", "build_spend"], heavy: 3, ability_combo: false },
  1403: { class: "glaive", plans: ["auto", "glaive_cycle", "cycle_loop"], ability_combo: false },
  1601: { class: "dagger", plans: ["auto", "light_loop", "heavy_loop"], heavy: 1, ability_combo: false },
};

/** 01 Table 4.10-A (weakness by damage faction), as `rules/factions.toml` carries it. */
const WEAKNESS: Record<string, string> = {
  grineer: "COR",
  kuva_grineer: "COR",
  corpus: "MAG",
  corpus_amalgam: "MAG",
  infested: "HEA",
  infested_deimos: "GAS",
  orokin: "VIR",
  sentient: "RAD",
  murmur: "RAD",
  zariman: "COR",
  scaldra: "COR",
  techrot: "MAG",
  narmer: "TOX",
  anarchs: "ELE",
};

/** The base detail plus the fixture's variant, Incarnon, stance and melee data. */
export function weaponDetailT30(key: number): WeaponDetail | undefined {
  const d = weaponDetail(key);
  if (!d) return undefined;
  const out: WeaponDetail = { ...d };
  if (key === 1300) {
    out.incarnon = {
      tiers: [
        { tier: 2, perks: perks([3500, 3503]) },
        { tier: 3, perks: perks([3504, 3501, 3505]) },
        { tier: 4, perks: perks([3506, 3502, 3507]) },
      ],
    };
  }
  if (key === 1205) out.progenitor = { elements: ["IMP", "HEA", "COL", "ELE", "TOX", "MAG", "RAD"], min: 0.25, max: 0.6, default: 0.6 };
  if (key === 1600) {
    out.modular = {
      kind: "kitgun",
      grips: [part(6100, "Ramble", { fire_rate: 2.5 }), part(6101, "Haymaker", { fire_rate: 1.17 })],
      loaders: [part(6200, "Bashrack", { crit_chance: 0.07 })],
    };
  }
  if (key === 1601) out.modular = { kind: "zaw", grips: [part(6400, "Peye", { speed: 1 })], links: [part(6500, "Jai", { speed: 0.083 })] };
  const melee = MELEE[key];
  if (melee) out.melee = melee;
  if (key === 1400) out.stances = [{ key: BLIND_JUSTICE, name: name(BLIND_JUSTICE), combos: COMBOS }];
  return out;

  function perks(keys: number[]) {
    return keys.map((k, index) => ({ index, key: k, name: name(k), effects_text: [] }));
  }
  function part(k: number, n: string, display: Record<string, number>) {
    return { key: k, name: n, image: false, display };
  }
}

function name(key: number): string {
  return digest.items.find((i) => i.key === key)?.name ?? String(key);
}

/** The weapon slot an item's fixture path suggests (mock only: the real route reads the PE compatibility). */
function itemFits(uniqueName: string, itemName: string, slot: WeaponSlot): boolean {
  const u = uniqueName;
  const byName = /^(Primary|Secondary|Melee) /.exec(itemName)?.[1];
  const target: WeaponSlot = byName
    ? ({ Primary: "primary", Secondary: "secondary", Melee: "melee" } as const)[byName as "Primary" | "Secondary" | "Melee"]
    : /\/Archwing\//.test(u)
      ? "arch_gun"
      : /\/Melee|Melee|Sacrific|Gladiator|Nira/.test(u)
        ? "melee"
        : /\/Pistol|Pistol|Secondary/.test(u)
          ? "secondary"
          : "primary";
  return target === slot;
}

const blocked = (key: number, msg: Message): Candidate => ({ key, legal: false, reason: msg });

/** Slot-aware candidates over the fixture catalogue (server-api.md §5.7 shape; legality simplified). */
export function candidatesT30(req: CandidatesRequest): Candidate[] {
  const w = digest.weapons.find((x) => x.key === req.input.build.weapon);
  const slot = req.slot;
  const q = req.query?.toLowerCase();
  const used = new Map<number, string>();
  for (const s of req.input.build.slots) {
    if (s.slot === slot) continue;
    const k = "item" in s.content ? s.content.item.item : "shard" in s.content ? s.content.shard.item : -1;
    used.set(k, s.slot);
  }
  const kind = slot.startsWith("gen") || slot === "exilus"
    ? "weapon_mod"
    : slot === "stance"
      ? "stance"
      : slot.startsWith("arcane")
        ? "weapon_arcane"
        : slot.startsWith("fgen") || slot === "fexilus"
          ? "frame_mod"
          : slot.startsWith("aura")
            ? "aura"
            : slot.startsWith("farcane")
              ? "frame_arcane"
              : slot.startsWith("shard")
                ? "shard"
                : slot === "subsumed"
                  ? "buff"
                  : "none";
  const list = digest.items.filter(
    (i) =>
      i.kind === kind &&
      (kind !== "buff" || i.subsumable === true || i.buff?.subsumable === true) &&
      (!q || i.name.toLowerCase().includes(q) || i.stats.some((s) => s.toLowerCase().includes(q))) &&
      (!req.stat || i.stats.includes(req.stat)),
  );
  const out = list.map((i): Candidate => {
    if ((slot === "exilus" || slot === "fexilus") && !i.exilus) return blocked(i.key, { key: "slot.kind", args: { slot, kind: i.kind } });
    if (w && (kind === "weapon_mod" || kind === "weapon_arcane") && !itemFits(i.unique_name, i.name, w.slot)) {
      return blocked(i.key, kind === "weapon_arcane" ? { key: "arcane.family", args: { item: i.key } } : { key: "compat.type", args: { item: i.key } });
    }
    if (kind === "stance" && w?.slot !== "melee") return blocked(i.key, { key: "compat.type", args: { item: i.key } });
    if (used.has(i.key)) return blocked(i.key, { key: kind === "weapon_arcane" || kind === "frame_arcane" ? "dup.arcane" : "dup.mod", args: { item: i.key } });
    return { key: i.key, legal: true };
  });
  return out.sort((a, b) => Number(b.legal) - Number(a.legal) || name(a.key).localeCompare(name(b.key)));
}

/** Synthetic capacity and riven ranges on top of the base placeholder report. */
export function withLoadoutReport(report: CalcReport, req: CalcRequest): CalcReport {
  const doc = req.input;
  const items = new Map(digest.items.map((i) => [i.key, i]));
  let used = 0;
  for (const s of doc.build.slots) {
    if (!/^(gen|exilus|stance)/.test(s.slot)) continue;
    if ("item" in s.content) {
      const it = items.get(s.content.item.item);
      if (it) used += it.drain + (it.drain < 0 ? -1 : 1) * (s.content.item.rank ?? it.max_rank);
    } else if ("riven" in s.content) used += s.content.riven.drain ?? 18;
  }
  const capacity = (doc.build.weapon_item?.catalyst ?? true ? 60 : 30);
  // The warframe (E-9.17 warframe form), only for a complete frame (E-9.18): frame mods add, the aura subtracts.
  let frameUsed = 0;
  for (const s of doc.build.slots) {
    if (!/^(fgen|fexilus|aura)/.test(s.slot) || !("item" in s.content)) continue;
    const it = items.get(s.content.item.item);
    if (it) frameUsed += it.drain + (it.drain < 0 ? -1 : 1) * (s.content.item.rank ?? it.max_rank);
  }
  const frameCapacity = doc.build.warframe?.reactor ?? true ? 60 : 30;
  const riven: RivenTraitRange[] = doc.build.slots.flatMap((s) =>
    "riven" in s.content
      ? s.content.riven.traits.map((t): RivenTraitRange => {
          const lo = Math.min(t.value * 0.9, t.value * 1.1);
          const hi = Math.max(t.value * 0.9, t.value * 1.1);
          return { slot: s.slot, trait_id: t.trait, role: rivenRole(t.trait, t.value) < 0 ? "negative" : "positive", range: { min: lo, max: hi } };
        })
      : [],
  );
  return {
    ...report,
    capacity: {
      used,
      capacity: doc.build.weapon_item?.capacity_override ?? capacity,
      forma: used <= capacity ? 0 : used <= capacity * 1.5 ? 2 : null,
      umbra_forma: used <= capacity * 1.5 ? 0 : null,
      mode: doc.scenario.toggles.capacity ?? "any_forma",
      ...(doc.build.warframe?.frame_complete
        ? { warframe: { used: frameUsed, capacity: frameCapacity, forma: frameUsed <= frameCapacity ? 0 : null, umbra_forma: frameUsed <= frameCapacity ? 0 : null } }
        : {}),
    },
    ...(riven.length > 0 ? { riven } : {}),
    violations:
      used > capacity * 1.5
        ? [...report.violations, { key: "cap.exceeded", severity: "illegal", slots: [], args: { used, capacity } }]
        : report.violations,
  };
}

export const handlers: RequestHandler[] = [
  http.get(`${A}/catalog`, () => {
    const c = catalog();
    return HttpResponse.json({
      ...c,
      // `damage_faction` (T30-R2): equal to the affiliation for every enemy of the mini fixture
      // (data/fixtures/mini/enemies/*.json `damage_faction` = `faction`).
      enemies: c.enemies.map((e) => ({ ...e, damage_faction: e.faction })),
      factions: c.factions.map((f) => (WEAKNESS[f.slug] ? { ...f, weakness: WEAKNESS[f.slug] } : f)),
    });
  }),
  http.get(`${A}/weapons/:key`, ({ params }) => {
    const d = weaponDetailT30(Number(params.key));
    return d ? HttpResponse.json(d) : undefined;
  }),
  http.get(`${A}/items/:key`, ({ params }) => {
    const key = Number(params.key);
    const d = itemDetail(key);
    if (!d) return undefined;
    const out: ItemDetail =
      key === 3344
        ? { ...d, effects: [{ id: "e0", target: { element: "target_weakness" }, value_max: 1.2, per: [], scope_text: [] }] }
        : d;
    return HttpResponse.json(out);
  }),
  http.post(`${A}/candidates`, async ({ request }) => HttpResponse.json(candidatesT30((await request.json()) as CandidatesRequest))),
  http.post(`${A}/calc`, async ({ request }) => {
    const req = (await request.json()) as CalcRequest;
    return HttpResponse.json(withLoadoutReport(calcReport(req, encodeMock(req.input)), req));
  }),
];
