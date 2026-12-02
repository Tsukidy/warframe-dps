// Incarnon evolutions (frontend.md §4 IncarnonTrack + PerkPicker, §6 row 6, PAR-06; 09 §13, E-9.60): the Genesis
// switch (`weapon_item.genesis_installed`, default on; only for Genesis weapons, not native Incarnon ones) and one
// tile per evolution 2-5 that opens a popover with the evolution's perks. A perk is stored as `{ perk: { index } }` in slot `inc<tier>`.
import { Button as AriaButton, Dialog, DialogTrigger, Label, Popover, Radio, RadioGroup } from "react-aria-components";
import type { IncarnonTierView, WeaponDetail } from "../../api/generated";
import { useServerMessage, useT } from "../../i18n/I18nProvider";
import { Toggle, cx } from "../../design/primitives";
import { INTERACTIVE } from "../../design/primitives/cx";
import { useAppStore, type SlotId } from "../../state/store";
import { selectSlot } from "../../state/selectors";
import { useCatalogIndex } from "./useLoadout";

const ROMAN = ["", "I", "II", "III", "IV", "V"];
const NONE = "none";

export function PerkPicker({ tier }: { tier: IncarnonTierView }) {
  const t = useT();
  const index = useCatalogIndex();
  const fmt = useServerMessage(index?.name);
  const slot = `inc${tier.tier}` as SlotId;
  const entry = useAppStore(selectSlot(slot));
  const placeItem = useAppStore((s) => s.placeItem);
  const removeItem = useAppStore((s) => s.removeItem);
  const current = entry && "perk" in entry.content ? entry.content.perk.index : null;
  const perk = current !== null ? tier.perks.find((p) => p.index === current) : undefined;
  const label = t("loadout.incarnon.tier", { tier: ROMAN[tier.tier] ?? tier.tier });
  return (
    <DialogTrigger>
      <AriaButton
        className={cx(
          "flex min-h-14 min-w-0 flex-col items-start justify-center gap-0.5 rounded-md border px-2 py-1 text-left data-[hovered]:bg-surface-2",
          perk ? "border-border-strong bg-surface-1" : "border-dashed border-border bg-surface-1",
          INTERACTIVE,
        )}
      >
        <span className="text-[11px] font-semibold tracking-wide text-fg-2 uppercase">{label}</span>
        <span className={cx("max-w-full truncate text-xs", perk ? "font-semibold text-fg-1" : "text-fg-3")}>
          {perk?.name ?? t("loadout.incarnon.noPerk")}
        </span>
      </AriaButton>
      <Popover className="max-w-xs rounded-md border border-border bg-surface-1 p-3 shadow-[var(--shadow-raised)]">
        <Dialog aria-label={label} className="outline-none">
          {({ close }) => (
            <RadioGroup
              value={current === null ? NONE : String(current)}
              onChange={(v) => {
                if (v === NONE) removeItem(slot);
                else placeItem(slot, { perk: { index: Number(v) } });
                close();
              }}
              className="flex flex-col gap-1"
            >
              <Label className="text-xs font-semibold text-fg-2">{label}</Label>
              {[{ index: NONE, name: t("loadout.incarnon.noPerk"), text: [] as string[] }, ...tier.perks.map((p) => ({ index: String(p.index), name: p.name, text: p.effects_text.map(fmt) }))].map(
                (p) => (
                  <Radio
                    key={p.index}
                    value={p.index}
                    className={cx(
                      "flex cursor-default flex-col rounded-md border border-border px-2 py-1 text-sm text-fg-1 data-[selected]:border-accent data-[hovered]:bg-surface-2",
                      INTERACTIVE,
                    )}
                  >
                    <span className="font-medium">{p.name}</span>
                    {p.text.length > 0 && <span className="text-xs text-fg-2">{p.text.join(" ")}</span>}
                  </Radio>
                ),
              )}
            </RadioGroup>
          )}
        </Dialog>
      </Popover>
    </DialogTrigger>
  );
}

/**
 * Whether the weapon is a native Incarnon weapon (09 E-9.60: T(W) = 5 evolutions for native weapons, 4 for Genesis;
 * `IncarnonView.tiers` lists evolutions 2 … T(W)). Evolution I of a native weapon does not depend on
 * `genesis_installed`, so the Genesis switch is not offered for it.
 */
export function isNativeIncarnon(detail: WeaponDetail): boolean {
  return detail.incarnon?.tiers.some((x) => x.tier === 5) ?? false;
}

export function IncarnonTrack({ detail }: { detail: WeaponDetail }) {
  const t = useT();
  const genesis = useAppStore((s) => s.doc.build.weapon_item?.genesis_installed);
  const setWeaponItem = useAppStore((s) => s.setWeaponItem);
  if (!detail.incarnon) return null;
  const tiers = detail.incarnon.tiers.filter((x) => x.tier >= 2 && x.tier <= 5);
  return (
    <section aria-label={t("loadout.incarnon.section")} className="flex flex-col gap-2" data-testid="incarnon-track">
      {!isNativeIncarnon(detail) && (
        <Toggle
          label={t("loadout.incarnon.genesis")}
          isSelected={genesis ?? true}
          onChange={(on) => setWeaponItem({ genesis_installed: on ? undefined : false })}
        />
      )}
      <div className="grid grid-cols-2 gap-1.5 sm:grid-cols-4">
        {tiers.map((tier) => (
          <PerkPicker key={tier.tier} tier={tier} />
        ))}
      </div>
      <p className="m-0 text-xs text-fg-3">{t("loadout.incarnon.help")}</p>
    </section>
  );
}
