// Weapon arcane slots (frontend.md §4 ArcaneSlots, §6 row 12): one, or two on arch-guns, from the weapon's slot
// layout (`WeaponDetail.slot_layout.arcane_slots`, 09 §2.2).
import type { WeaponDetail } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { ARCANE_SLOTS } from "./model";
import { SingleSlot } from "./SingleSlot";

export function ArcaneSlots({ detail }: { detail: WeaponDetail }) {
  const t = useT();
  const n = Math.min(detail.slot_layout.arcane_slots, ARCANE_SLOTS.length);
  if (n === 0) return null;
  return (
    <section aria-label={t("loadout.arcanes.section")} className="grid grid-cols-2 gap-1.5" data-testid="arcane-slots">
      {ARCANE_SLOTS.slice(0, n).map((s) => (
        <SingleSlot key={s} slot={s} />
      ))}
    </section>
  );
}
