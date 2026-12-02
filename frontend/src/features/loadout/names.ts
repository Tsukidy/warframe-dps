// Display names of slot contents and data-driven ids (frontend.md §8: game names come from the catalogue; data ids
// such as riven traits or item parameters render through the dynamic lookup with a readable fallback).
import type { SlotContent } from "../../api/generated";
import type { MessageId } from "../../i18n/messages";
import type { MsgValues } from "../../i18n/I18nProvider";
import type { SlotId } from "../../state/store";
import type { CatalogIndex } from "./useLoadout";
import { slotKind, slotNumber } from "./model";

type T = (id: MessageId, values?: MsgValues) => string;

/** `critical_damage` → `Critical damage` (fallback for data ids without a message yet; CONTRACTS.md T30-R3). */
export function humanize(id: string): string {
  const s = id.replace(/[_.]+/g, " ").trim();
  return s.length > 0 ? (s[0] as string).toUpperCase() + s.slice(1) : id;
}

/** The name of what a slot holds (a riven, perk or subsumed ability gets a generic name). */
export function slotItemName(c: SlotContent, index: CatalogIndex | undefined, t: T): string {
  if ("item" in c) return index?.name(c.item.item) ?? String(c.item.item);
  if ("shard" in c) return index?.name(c.shard.item) ?? String(c.shard.item);
  if ("riven" in c) return t("loadout.riven.name");
  if ("perk" in c) return t("loadout.incarnon.perkN", { index: c.perk.index + 1 });
  return index?.name(c.subsumed.ability) ?? String(c.subsumed.ability);
}

/** The accessible name of a slot ("Mod slot 3", "Exilus slot", "Aura slot 2"). */
export function slotName(slot: SlotId, t: T): string {
  const n = slotNumber(slot);
  const kind = slotKind(slot);
  if (n === null) return t(`loadout.slot.${kind}` as MessageId);
  // Incarnon slots are named by their evolution tier (`inc2` = evolution II, 09 E-9.60); the others count from 1.
  return t(`loadout.slot.${kind}.n` as MessageId, { n: kind === "perk" ? n : n + 1 });
}
