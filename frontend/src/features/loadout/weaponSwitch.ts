// Weapon switching (frontend.md §5 "Switching weapons"): installed mods that are still legal for the new weapon stay
// (the inspiration's behaviour, `I:feat` §2), the rest is dropped with an undoable toast; Incarnon perks and the
// arch-gun arcane are always cleared (the store's `setWeapon`). Legality is the server's: every occupied weapon slot
// is asked through `/api/candidates` against the document with the new weapon (server-api.md §5.7).
import { api } from "../../api/client";
import type { CalcInput, Candidate, SlotEntry } from "../../api/generated";
import type { SlotId } from "../../state/store";
import { contentItemKey, isFrameSlot, rivenClassOf } from "./model";
import type { WeaponSummary } from "../../api/generated";

/** The slots a switch always clears (store.ts `CLEARED_ON_SWITCH`). */
const CLEARED = new Set<SlotId>(["inc2", "inc3", "inc4", "inc5", "arcane1"]);

/**
 * Builds the `keep` predicate of `setWeapon`: warframe slots always stay; an item stays when the candidates route
 * lists it as legal for its slot on the new weapon; a riven stays when its class is the new weapon's riven class
 * (09 E-9.50, E-9.51). When the server cannot be asked, everything stays (the violations list then shows the rest).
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
    if (e instanceof DOMException && e.name === "AbortError") throw e;
    return () => true;
  }
  const rclass = rivenClassOf(weapon);
  return (e) => {
    if (isFrameSlot(e.slot)) return true;
    if ("riven" in e.content) return rclass !== null && e.content.riven.class === rclass;
    const key = contentItemKey(e.content);
    if (key === null) return true;
    return legalBySlot.get(e.slot)?.has(key) ?? true;
  };
}
