// Pure helpers of the results pane (frontend.md §4 <ResultsPane>): which views a report has, which attack and view
// the headline shows, probe paths for the Explain drawer (engine.md §11.2) and the baseline deltas.
import type {
  AttackDetail,
  AttackReport,
  CalcReport,
  GroupReport,
  Message,
  View,
  ViewEv,
  ViewMc,
  ViewReport,
} from "../../api/generated";
import { relativeDelta } from "../../state/baseline";

/** Layer views in tab order (spec 08 §8: armor, health, shield, overguard; layered for TTK). */
export const VIEW_ORDER: readonly View[] = ["armor", "health", "shield", "overguard", "layered"];

/** The views present in a report (union over attacks and groups), in tab order. */
export function presentViews(report: CalcReport | undefined): View[] {
  if (!report) return [];
  const have = new Set<View>();
  for (const a of report.attacks) for (const v of a.views) have.add(v.view);
  for (const g of report.groups) for (const v of g.views) have.add(v.view);
  return VIEW_ORDER.filter((v) => have.has(v));
}

/** The view to show: the wanted one when present, else the first present view. */
export function effectiveView(report: CalcReport | undefined, wanted: View): View | undefined {
  const views = presentViews(report);
  return views.includes(wanted) ? wanted : views[0];
}

/** The `ViewReport` of one attack or group for a view. */
export function viewOf(unit: AttackReport | GroupReport | undefined, view: View | undefined): ViewReport | undefined {
  if (!unit || !view) return undefined;
  return unit.views.find((v) => v.view === view);
}

/** The selected attack index clamped to the report. */
export function clampAttack(report: CalcReport | undefined, idx: number): number {
  const n = report?.attacks.length ?? 0;
  if (n === 0) return 0;
  return Math.min(Math.max(0, idx), n - 1);
}

/** The MC part of the same attack and view in the MC report (it may lag the EV report by one debounce). */
export function mcViewOf(
  mcReport: CalcReport | undefined,
  key: AttackReport["key"] | undefined,
  view: View | undefined,
): ViewMc | undefined {
  if (!mcReport || !key || !view) return undefined;
  const a = mcReport.attacks.find((x) => x.key.slug === key.slug && x.key.idx === key.idx);
  return viewOf(a, view)?.mc;
}

/** The MC part of a group (by index) for a view. */
export function mcGroupViewOf(mcReport: CalcReport | undefined, group: number, view: View | undefined): ViewMc | undefined {
  return viewOf(mcReport?.groups[group], view)?.mc;
}

/** Probe paths (engine.md §11.2) of the numbers that open the Explain drawer. */
export const probes = {
  view: (slug: string, view: View, name: keyof ViewEv | "ttk") => `attack[${slug}].view[${view}].${name}`,
  attack: (slug: string, name: string) => `attack[${slug}].${name}`,
  group: (n: number, name: string) => `group[${n}].${name}`,
  enemy: (name: string) => `enemy.${name}`,
};

/** Attack roles that make an attack an explicit heavy attack (frontend.md §6 row 4; 07 §2 attack roles). */
const HEAVY_ROLES = new Set(["heavy", "heavy_slam"]);

/** Whether the attack is an explicit heavy attack (its data says so; T-09 then has no effect on it). */
export function isExplicitHeavy(a: Pick<AttackDetail, "roles" | "is_heavy"> | undefined): boolean {
  if (!a) return false;
  return a.is_heavy === true || a.roles.some((r) => HEAVY_ROLES.has(r));
}

/** Roles shown as badges on attack cards (the rest are internal). */
export const BADGE_ROLES = [
  "heavy",
  "slam",
  "heavy_slam",
  "slide",
  "aerial",
  "charged",
  "uncharged",
  "alt",
  "incarnon_form",
  "radial",
  "child",
  "beam",
  "thrown",
  "explosion",
  "gauge_gated",
  "finisher",
] as const;

export type BadgeRole = (typeof BADGE_ROLES)[number];

export function badgeRoles(a: Pick<AttackDetail, "roles"> | undefined): BadgeRole[] {
  if (!a) return [];
  return BADGE_ROLES.filter((r) => (a.roles as readonly string[]).includes(r));
}

/** The weapon-detail attack of a report attack (by slug and index). */
export function detailOf(attacks: readonly AttackDetail[] | undefined, key: AttackReport["key"]): AttackDetail | undefined {
  return attacks?.find((a) => a.key.slug === key.slug && a.key.idx === key.idx) ?? attacks?.[key.idx];
}

/** A number of a report unit in the baseline report, matched by attack slug and view. */
export function baselineView(
  baseline: CalcReport | null | undefined,
  key: AttackReport["key"] | undefined,
  view: View | undefined,
): ViewEv | undefined {
  if (!baseline || !key || !view) return undefined;
  const a = baseline.attacks.find((x) => x.key.slug === key.slug) ?? baseline.attacks[key.idx];
  return viewOf(a, view)?.ev;
}

/** Δ of two optional numbers (null when either is missing or the base is 0). */
export function delta(current: number | null | undefined, base: number | null | undefined): number | null {
  return relativeDelta(current ?? null, base ?? null);
}

/** Groups worth a card: summed parent + child families and T-22 combined units (08 §9). */
export function groupLabel(report: CalcReport, g: GroupReport): string {
  return g.members.map((m) => report.attacks[m]?.name ?? String(m)).join(" + ");
}

/** Tier labels of the crit-tier distributions: 0 … 6 and "7+" (08 §8.4). */
export const CRIT_TIERS = [0, 1, 2, 3, 4, 5, 6, 7] as const;

/** The end times of `n` consecutive bins of `binS` seconds: `binS`, `2·binS`, … `n·binS`. */
export function binTimes(n: number, binS: number): number[] {
  return Array.from({ length: n }, (_, i) => (i + 1) * binS);
}

/** The EV-MC deviation warning key (engine.md §15: `ev.mc_deviation { attack, view, ev, ci, gap_classes }`). */
export const DEVIATION_KEY = "ev.mc_deviation";

/**
 * The warnings of the WarningsList: the EV report's warnings plus the MC report's `ev.mc_deviation` warnings (only the
 * MC report can carry them, 08 §8.11), without duplicates.
 */
export function reportWarnings(report: CalcReport, mcReport: CalcReport | undefined): Message[] {
  const out = [...report.warnings];
  const seen = new Set(out.map((w) => JSON.stringify([w.key, w.args])));
  for (const w of mcReport?.warnings ?? []) {
    if (w.key !== DEVIATION_KEY) continue;
    const id = JSON.stringify([w.key, w.args]);
    if (seen.has(id)) continue;
    seen.add(id);
    out.push(w);
  }
  return out;
}

/**
 * The EV-MC deviation warning of a unit: `attack` names one of `names` (an attack's name or slug; a group's label
 * or index, matched as `group` too) and `view` is the view.
 */
export function deviationOf(warnings: readonly Message[], names: readonly (string | number)[], view: View): Message | undefined {
  const wanted = new Set(names.map(String));
  return warnings.find(
    (w) =>
      w.key === DEVIATION_KEY &&
      w.args.view === view &&
      ((w.args.attack !== undefined && wanted.has(String(w.args.attack))) || (w.args.group !== undefined && wanted.has(String(w.args.group)))),
  );
}

/** A breakdown source id split into its kind and argument (`dot.SLA` → `["dot", "SLA"]`; SourceDps ids, 08 §8.2). */
export function splitSource(id: string): [kind: string, arg: string | undefined] {
  const i = id.indexOf(".");
  return i < 0 ? [id, undefined] : [id.slice(0, i), id.slice(i + 1)];
}

/** A short readable name of an effect key (`<UniqueName>#<effect id>` → last path segment and effect id). */
export function shortEffectKey(key: string): string {
  const [path, eff] = key.split("#");
  const leaf = (path ?? key).split("/").filter(Boolean).pop() ?? key;
  return eff !== undefined ? `${leaf} #${eff}` : leaf;
}
