// The context menu of a filled slot (frontend.md §6 row 15: Remove, Move to…, Rank): a menu button on the tile, also
// opened by right-click or Shift+F10 on the row. Every drag-and-drop action has this keyboard equivalent.
import { Button as AriaButton, Menu, MenuItem, MenuTrigger, Popover, SubmenuTrigger } from "react-aria-components";
import { useT } from "../../i18n/I18nProvider";
import { Icon } from "../../design/Icon";
import { cx } from "../../design/primitives";
import { INTERACTIVE } from "../../design/primitives/cx";
import { useAppStore, type SlotId } from "../../state/store";
import { slotName } from "./names";

const ITEM =
  "flex min-h-8 cursor-default items-center gap-2 rounded px-2 text-sm text-fg-1 outline-none data-[focused]:bg-surface-3 data-[disabled]:text-fg-3";
const POPOVER = "min-w-44 rounded-md border border-border bg-surface-1 p-1 shadow-[var(--shadow-raised)] outline-none";

export interface SlotMenuProps {
  slot: SlotId;
  /** The item's name (accessible name of the button). */
  name: string;
  /** Slots the content may move to (the same grid). */
  moveTargets: readonly SlotId[];
  /** Maximum rank of the item, when it has ranks. */
  maxRank?: number;
  isOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
}

export function SlotMenu({ slot, name, moveTargets, maxRank, isOpen, onOpenChange }: SlotMenuProps) {
  const t = useT();
  const removeItem = useAppStore((s) => s.removeItem);
  const moveItem = useAppStore((s) => s.moveItem);
  const setItemRank = useAppStore((s) => s.setItemRank);
  return (
    <MenuTrigger isOpen={isOpen} onOpenChange={onOpenChange}>
      <AriaButton
        aria-label={t("loadout.menu.label", { name })}
        className={cx("inline-flex size-6 items-center justify-center rounded text-fg-2 data-[hovered]:bg-surface-3", INTERACTIVE)}
      >
        <Icon name="menu" size={14} />
      </AriaButton>
      <Popover className={POPOVER}>
        <Menu className="outline-none" aria-label={t("loadout.menu.label", { name })}>
          <MenuItem id="remove" className={ITEM} onAction={() => removeItem(slot)}>
            {t("loadout.menu.remove")}
          </MenuItem>
          {moveTargets.length > 0 && (
            <SubmenuTrigger>
              <MenuItem id="move" className={ITEM}>
                {t("loadout.menu.moveTo")}
                <Icon name="chevron-right" size={12} className="ml-auto" />
              </MenuItem>
              <Popover className={POPOVER}>
                <Menu className="max-h-72 overflow-auto outline-none" aria-label={t("loadout.menu.moveTo")}>
                  {moveTargets
                    .filter((s) => s !== slot)
                    .map((s) => (
                      <MenuItem key={s} id={s} className={ITEM} onAction={() => moveItem(slot, s)}>
                        {slotName(s, t)}
                      </MenuItem>
                    ))}
                </Menu>
              </Popover>
            </SubmenuTrigger>
          )}
          {maxRank !== undefined && maxRank > 0 && (
            <SubmenuTrigger>
              <MenuItem id="rank" className={ITEM}>
                {t("loadout.menu.rank")}
                <Icon name="chevron-right" size={12} className="ml-auto" />
              </MenuItem>
              <Popover className={POPOVER}>
                <Menu className="max-h-72 overflow-auto outline-none" aria-label={t("loadout.menu.rank")}>
                  {Array.from({ length: maxRank + 1 }, (_, r) => maxRank - r).map((r) => (
                    <MenuItem
                      key={r}
                      id={`rank-${r}`}
                      className={ITEM}
                      onAction={() => setItemRank(slot, r === maxRank ? undefined : r)}
                    >
                      {t("loadout.menu.rankN", { rank: r })}
                    </MenuItem>
                  ))}
                </Menu>
              </Popover>
            </SubmenuTrigger>
          )}
        </Menu>
      </Popover>
    </MenuTrigger>
  );
}
