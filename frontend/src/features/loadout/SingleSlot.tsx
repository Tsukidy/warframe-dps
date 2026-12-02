// A slot outside the mod grid (stance, arcanes, aura, warframe arcanes, shards): a button with the tile that opens
// the picker (Enter or click), Delete/Backspace removes, plus the info button and a remove button.
import type { KeyboardEvent } from "react";
import { Button as AriaButton } from "react-aria-components";
import type { Polarity } from "../../api/generated";
import { useServerMessage, useT } from "../../i18n/I18nProvider";
import { IconButton, cx } from "../../design/primitives";
import { INTERACTIVE } from "../../design/primitives/cx";
import { useAppStore, type SlotId } from "../../state/store";
import { selectSlot } from "../../state/selectors";
import { ModTile } from "./ModTile";
import { ItemInfoButton } from "./ItemInfo";
import { useLoadoutActions } from "./LoadoutContext";
import { contentItemKey } from "./model";
import { slotItemName, slotName } from "./names";
import { useCatalogIndex, useReport } from "./useLoadout";

export function SingleSlot({ slot, polarity, className }: { slot: SlotId; polarity?: Polarity | null; className?: string }) {
  const t = useT();
  const index = useCatalogIndex();
  const entry = useAppStore(selectSlot(slot));
  const removeItem = useAppStore((s) => s.removeItem);
  const { openPicker } = useLoadoutActions();
  const report = useReport();
  const fmt = useServerMessage(index?.name);
  const v = report?.violations.find((x) => x.slots.includes(slot));
  const violation = v ? fmt({ key: v.key, args: v.args }) : undefined;
  const itemKey = entry ? contentItemKey(entry.content) : null;
  const name = entry ? slotItemName(entry.content, index, t) : t("loadout.tile.empty");
  const onKeyDown = (e: KeyboardEvent) => {
    if ((e.key === "Delete" || e.key === "Backspace") && entry) {
      e.preventDefault();
      removeItem(slot);
    }
  };
  return (
    <div
      data-slot={slot}
      className={cx(
        "flex min-w-0 items-stretch rounded-md border bg-surface-1",
        violation ? "border-danger" : entry ? "border-border-strong" : "border-dashed border-border",
        className,
      )}
    >
      <AriaButton
        onPress={() => openPicker(slot)}
        onKeyDown={onKeyDown}
        className={cx("flex min-w-0 flex-1 items-stretch rounded-md text-left data-[hovered]:bg-surface-2", INTERACTIVE)}
      >
        <span className="sr-only">{t("loadout.slot.prefix", { slot: slotName(slot, t) })}</span>
        <ModTile slot={slot} content={entry?.content} slotPolarity={polarity} violation={violation} />
      </AriaButton>
      {entry && (
        <span className="flex flex-col items-center gap-0.5 p-0.5">
          <IconButton icon="close" label={t("loadout.slot.remove", { name })} onPress={() => removeItem(slot)} className="size-6" />
          {itemKey !== null && <ItemInfoButton itemKey={itemKey} name={name} />}
        </span>
      )}
    </div>
  );
}
