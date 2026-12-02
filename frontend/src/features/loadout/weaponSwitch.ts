// Weapon switching (frontend.md §5 "Switching weapons"): installed mods that are still legal for the new weapon stay
// (the inspiration's behaviour, `I:feat` §2), the rest is dropped with an undoable toast; Incarnon perks and the
// arch-gun arcane are always cleared (the store's `setWeapon`). Legality is the server's: every occupied weapon slot
// is asked through `/api/candidates` against the document with the new weapon (server-api.md §5.7).
import { api, isAbortError } from "../../api/client";
import type { CalcInput, Candidate, SlotEntry } from "../../api/generated";
import type { SlotId } from "../../state/store";
import { contentItemKey, isFrameSlot, rivenClassOf } from "./model";
import type { WeaponSummary } from "../../api/generated";

/**
 * The slots a switch always clears. The store's `CLEARED_ON_SWITCH` (store.ts, T12) is not exported; this copy builds
 * the document the candidates route is asked about, and the store clears these slots whatever `keep` answers.
 */
const CLEARED = new Set<SlotId>(["inc2", "inc3", "inc4", "inc5", "arcane1"]);

/**
 * Builds the `keep` predicate of `setWeapon`: warframe slots always stay; an item stays when the candidates route
 * lists it as legal for its slot on the new weapon; a riven stays when its class is the new weapon's riven class and
 * it is not bound to another family (09 E-9.50, E-9.51 `riv.family = riv_family(W)`). The catalogue has no weapon
 * family (CONTRACTS.md T30-R8), so a riven with a `family` is kept only when the weapon does not change; a riven
 * without one binds to the weapon it sits on and stays. When the server cannot be asked, everything stays (the
 * violations list then shows the rest).
 */
export async function legalKeep(
  doc: CalcInput,
  weapon: WeaponSummary,
  signal?: AbortSignal,
): Promise<(e: SlotEntry) => boolean> {
  const next: CalcInput = {
    ...doc,
    build: {
      ...doc.build,
      weapon: weapon.key,
      variant: {},
      slots: doc.build.slots.filter((e) => !CLEARED.has(e.slot)),
    },
  };
  delete next.build.weapon_item;
  const asked = next.build.slots.filter((e) => !isFrameSlot(e.slot) && contentItemKey(e.content) !== null);
  const legalBySlot = new Map<SlotId, Set<number>>();
  try {
    const answers = await Promise.all(
      asked.map((e) => api.candidates({ input: next, slot: e.slot }, { signal }).then((c: Candidate[]) => [e.slot, c] as const)),
    );
    for (const [slot, list] of answers) legalBySlot.set(slot, new Set(list.filter((c) => c.legal).map((c) => c.key)));
  } catch (e) {
    if (isAbortError(e)) throw e;
    return () => true;
  }
  const rclass = rivenClassOf(weapon);
  return (e) => {
    if (isFrameSlot(e.slot)) return true;
    if ("riven" in e.content) {
      const r = e.content.riven;
      if (rclass === null || r.class !== rclass) return false;
      return r.family === undefined || weapon.key === doc.build.weapon;
    }
    const key = contentItemKey(e.content);
    if (key === null) return true;
    return legalBySlot.get(e.slot)?.has(key) ?? true;
  };
}
