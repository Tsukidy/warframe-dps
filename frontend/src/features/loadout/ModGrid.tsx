// The mod grid (frontend.md §4 ModGrid, §6 rows 12 and 15, §11): a React Aria GridList in grid layout with drag and
// drop. Mouse, touch and keyboard drag (the drag handle: Enter or Space to lift, arrows, Enter to drop) swap two
// slots; dropping outside the grid removes the mod. Keyboard equivalents: Enter opens the picker (onAction),
// Delete/Backspace removes, Ctrl+Arrow moves the mod to the neighbouring slot, the menu offers Remove, Move to… and
// Rank. Each slot shows its polarity, its tile, and a rule violation from the last report.
import { useMemo, useRef, useState, type KeyboardEvent } from "react";
import {
  Button as AriaButton,
  DropIndicator,
  GridList,
  GridListItem,
  useDragAndDrop,
  type Key,
} from "react-aria-components";
import type { Polarity } from "../../api/generated";
import { useServerMessage, useT } from "../../i18n/I18nProvider";
import { Icon } from "../../design/Icon";
import { cx } from "../../design/primitives";
import { INTERACTIVE } from "../../design/primitives/cx";
import { useAppStore, type SlotId } from "../../state/store";
import { GRID_COLUMNS, contentItemKey, neighbourSlot, setCounts } from "./model";
import { ModTile } from "./ModTile";
import { SlotMenu } from "./SlotMenu";
import { ItemInfoButton } from "./ItemInfo";
import { useLoadoutActions } from "./LoadoutContext";
import { slotItemName, slotName } from "./names";
import { useCatalogIndex, useReport } from "./useLoadout";

export const SLOT_DRAG_TYPE = "application/x-wfd-slot";

export interface ModGridProps {
  /** Accessible name of the grid. */
  label: string;
  slots: readonly SlotId[];
  /** Polarity of a slot (innate or after Forma), undefined when unknown. */
  polarityOf?: (slot: SlotId) => Polarity | null | undefined;
  testId?: string;
}

const ARROWS: Record<string, "left" | "right" | "up" | "down"> = {
  ArrowLeft: "left",
  ArrowRight: "right",
  ArrowUp: "up",
  ArrowDown: "down",
};

export function ModGrid({ label, slots, polarityOf, testId }: ModGridProps) {
  const t = useT();
  const index = useCatalogIndex();
  const doc = useAppStore((s) => s.doc);
  const removeItem = useAppStore((s) => s.removeItem);
  const moveItem = useAppStore((s) => s.moveItem);
  const { openPicker } = useLoadoutActions();
  const report = useReport();
  const fmt = useServerMessage(index?.name);
  const gridRef = useRef<HTMLDivElement>(null);
  const [menuFor, setMenuFor] = useState<SlotId | null>(null);

  const entries = useMemo(() => new Map(doc.build.slots.map((e) => [e.slot, e])), [doc.build.slots]);
  const counts = useMemo(() => (index ? setCounts(doc, index.items) : new Map<number, number>()), [doc, index]);
  const violations = useMemo(() => {
    const m = new Map<SlotId, string>();
    for (const v of report?.violations ?? []) {
      for (const s of v.slots) if (!m.has(s)) m.set(s, fmt({ key: v.key, args: v.args }));
    }
    return m;
  }, [report, fmt]);

  const focusSlot = (slot: SlotId) =>
    requestAnimationFrame(() => gridRef.current?.querySelector<HTMLElement>(`[data-slot="${slot}"]`)?.focus());

  const { dragAndDropHooks } = useDragAndDrop({
    getItems: (keys) => [...keys].map((k) => ({ [SLOT_DRAG_TYPE]: String(k), "text/plain": String(k) })),
    acceptedDragTypes: [SLOT_DRAG_TYPE],
    getDropOperation: (target) => (target.type === "item" && target.dropPosition === "on" ? "move" : "cancel"),
    onItemDrop: (e) => {
      const first = e.items[0];
      if (!first || first.kind !== "text") return;
      void first.getText(SLOT_DRAG_TYPE).then((from) => moveItem(from as SlotId, e.target.key as SlotId));
    },
    onDragEnd: (e) => {
      // Dropped outside the grid (not cancelled inside it): remove the mod (frontend.md §6 row 15).
      if (e.dropOperation !== "cancel" || !gridRef.current) return;
      const r = gridRef.current.getBoundingClientRect();
      const outside = e.x < r.left || e.x > r.right || e.y < r.top || e.y > r.bottom;
      if (outside && !(e.x === 0 && e.y === 0)) for (const k of e.keys) removeItem(k as SlotId);
    },
    renderDropIndicator: (target) => <DropIndicator target={target} className="outline-2 outline-accent" />,
  });

  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const row = (e.target as HTMLElement).closest<HTMLElement>("[data-slot]");
    if (!row || row !== e.target) return;
    const slot = row.dataset.slot as SlotId;
    if ((e.key === "Delete" || e.key === "Backspace") && entries.has(slot)) {
      e.preventDefault();
      e.stopPropagation();
      removeItem(slot);
      return;
    }
    const dir = ARROWS[e.key];
    if (dir && (e.ctrlKey || e.metaKey) && entries.has(slot)) {
      e.preventDefault();
      e.stopPropagation();
      const to = neighbourSlot(slots, slot, dir, GRID_COLUMNS);
      if (to) {
        moveItem(slot, to);
        focusSlot(to);
      }
      return;
    }
    if ((e.key === "F10" && e.shiftKey) || e.key === "ContextMenu") {
      if (entries.has(slot)) {
        e.preventDefault();
        setMenuFor(slot);
      }
    }
  };

  return (
    <div ref={gridRef} onKeyDownCapture={onKeyDown} data-testid={testId}>
      <GridList
        aria-label={label}
        layout="grid"
        items={slots.map((s) => ({ id: s }))}
        dragAndDropHooks={dragAndDropHooks}
        onAction={(k: Key) => openPicker(k as SlotId)}
        className="grid grid-cols-2 gap-1.5 outline-none"
      >
        {(it) => {
          const slot = it.id;
          const entry = entries.get(slot);
          const itemKey = entry ? contentItemKey(entry.content) : null;
          const name = entry ? slotItemName(entry.content, index, t) : t("loadout.tile.empty");
          const violation = violations.get(slot);
          const summary = itemKey !== null ? index?.items.get(itemKey) : undefined;
          return (
            <GridListItem
              id={slot}
              data-slot={slot}
              textValue={t("loadout.slot.withItem", { slot: slotName(slot, t), name })}
              onContextMenu={(e) => {
                if (!entry) return;
                e.preventDefault();
                setMenuFor(slot);
              }}
              className={({ isFocusVisible, isDragging, isDropTarget }) =>
                cx(
                  "relative flex min-w-0 items-stretch rounded-md border bg-surface-1 outline-none",
                  violation ? "border-danger" : entry ? "border-border-strong" : "border-dashed border-border",
                  isFocusVisible && "outline-2 outline-offset-2 outline-accent",
                  isDragging && "opacity-50",
                  isDropTarget && "border-accent bg-surface-2",
                )
              }
            >
              <ModTile
                slot={slot}
                content={entry?.content}
                slotPolarity={polarityOf?.(slot)}
                setCounts={counts}
                violation={violation}
              />
              <span className="flex flex-col items-center justify-start gap-0.5 p-0.5">
                {(
                  <AriaButton
                    slot="drag"
                    isDisabled={!entry}
                    aria-label={t("loadout.grid.drag", { name })}
                    className={cx(
                      "inline-flex size-6 items-center justify-center rounded text-fg-3 data-[hovered]:bg-surface-3",
                      !entry && "invisible",
                      INTERACTIVE,
                    )}
                  >
                    <Icon name="menu" size={12} className="rotate-90" />
                  </AriaButton>
                )}
                {entry && (
                  <SlotMenu
                    slot={slot}
                    name={name}
                    moveTargets={slots}
                    maxRank={summary?.max_rank}
                    isOpen={menuFor === slot}
                    onOpenChange={(o) => setMenuFor(o ? slot : null)}
                  />
                )}
                {itemKey !== null && <ItemInfoButton itemKey={itemKey} name={name} setCount={summary?.set !== undefined ? counts.get(summary.set) : undefined} />}
              </span>
            </GridListItem>
          );
        }}
      </GridList>
    </div>
  );
}
