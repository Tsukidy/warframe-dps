// Weapon search (frontend.md §6 row 1, PAR-01): a React Aria ComboBox over the catalogue's weapons with substring and
// fuzzy matching (fuse.js) over localized names, slots and classes, keyboard navigation (arrows, Enter, Escape),
// slot and class filter chips, and item images (glyph tiles when there is none). Picking a weapon keeps the mods that
// stay legal and offers Undo for the rest (frontend.md §5).
import { useMemo, useRef, useState } from "react";
import Fuse from "fuse.js";
import {
  Button as AriaButton,
  ComboBox as AriaComboBox,
  Input,
  Label,
  ListBox,
  ListBoxItem,
  Popover,
  ToggleButton,
  ToggleButtonGroup,
  type Key,
} from "react-aria-components";
import { Icon } from "../../design/Icon";
import type { WeaponClass, WeaponSlot, WeaponSummary } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { ItemImage, cx, type ComboBoxItem } from "../../design/primitives";
import { INTERACTIVE } from "../../design/primitives/cx";
import { useAppStore } from "../../state/store";
import { useCatalogIndex, type CatalogIndex } from "./useLoadout";
import { legalKeep } from "./weaponSwitch";
import { isAbortError } from "../../api/client";
import { useToast } from "./Toast";
import { slotItemName } from "./names";

export const slotLabel = (s: WeaponSlot) => `loadout.weaponSlot.${s}` as MessageId;
export const classLabel = (c: WeaponClass) => `loadout.weaponClass.${c}` as MessageId;

const ALL = "all";

interface Row {
  w: WeaponSummary;
  slot: string;
  cls: string;
}

/** Matches by substring first (in name order), then fuzzy matches (by score). Exported for tests. */
export function searchWeapons(rows: readonly Row[], query: string): WeaponSummary[] {
  const q = query.trim().toLocaleLowerCase();
  if (q.length === 0) return rows.map((r) => r.w);
  const substring = rows.filter(
    (r) => r.w.name.toLocaleLowerCase().includes(q) || r.cls.toLocaleLowerCase().includes(q) || r.slot.toLocaleLowerCase().includes(q),
  );
  const seen = new Set(substring.map((r) => r.w.key));
  const fuse = new Fuse(rows, { keys: [{ name: "w.name", weight: 3 }, "cls", "slot"], threshold: 0.4, ignoreLocation: true });
  const fuzzy = fuse
    .search(q)
    .map((r) => r.item)
    .filter((r) => !seen.has(r.w.key));
  return [...substring, ...fuzzy].map((r) => r.w);
}

export function WeaponPicker() {
  const t = useT();
  const index = useCatalogIndex();
  const weapon = useAppStore((s) => s.doc.build.weapon);
  const [input, setInput] = useState<string | null>(null);
  const [slotFilter, setSlotFilter] = useState<string>(ALL);
  const [classFilter, setClassFilter] = useState<string>(ALL);
  const pick = usePickWeapon(index);

  const rows = useMemo<Row[]>(
    () =>
      [...(index?.catalog.weapons ?? [])]
        .sort((a, b) => a.name.localeCompare(b.name))
        .map((w) => ({ w, slot: t(slotLabel(w.slot)), cls: t(classLabel(w.class)) })),
    [index, t],
  );
  const slots = useMemo(() => [...new Set(rows.map((r) => r.w.slot))], [rows]);
  const classes = useMemo(
    () => [...new Set(rows.filter((r) => slotFilter === ALL || r.w.slot === slotFilter).map((r) => r.w.class))],
    [rows, slotFilter],
  );
  const filtered = useMemo(
    () => rows.filter((r) => (slotFilter === ALL || r.w.slot === slotFilter) && (classFilter === ALL || r.w.class === classFilter)),
    [rows, slotFilter, classFilter],
  );
  const current = index?.weapons.get(weapon);
  // Every weapon of the chip filters stays in the collection (React Aria resolves the selected item's text from it
  // when Escape reverts the input); the search only orders the list and filters it through `defaultFilter`.
  const matched = useMemo(() => (input === null ? null : searchWeapons(filtered, input)), [filtered, input]);
  const ordered = matched
    ? [...matched, ...filtered.map((r) => r.w).filter((w) => !matched.includes(w))]
    : filtered.map((r) => r.w);
  // The current weapon stays in the collection even when a chip filter excludes it (hidden and disabled then), so
  // Escape can restore its name.
  const outside = current !== undefined && !ordered.some((w) => w.key === current.key);
  if (current && outside) ordered.push(current);
  const items: ComboBoxItem[] = ordered.map((w) => ({
    id: w.key,
    textValue: w.name,
    content: (
      <span className="flex min-w-0 items-center gap-2">
        <ItemImage imageKey={w.key} name={w.name} hasImage={w.image} size={24} />
        <span className="min-w-0 flex-1 truncate">{w.name}</span>
        <span className="text-xs text-fg-3">{t(classLabel(w.class))}</span>
      </span>
    ),
  }));
  // The list shows the matches (or every weapon of the filters); `defaultFilter` gets the item's text.
  const shownNames = useMemo(() => new Set((matched ?? filtered.map((r) => r.w)).map((w) => w.name)), [matched, filtered]);

  return (
    <div className="flex flex-col gap-2" data-testid="weapon-picker">
      <div className="flex items-end gap-2">
        {current && <ItemImage imageKey={current.key} name={current.name} hasImage={current.image} size={40} />}
        <AriaComboBox
          items={items}
          selectedKey={weapon || null}
          inputValue={input ?? current?.name ?? ""}
          onInputChange={(v) => setInput(v === current?.name ? null : v)}
          onSelectionChange={(k: Key | null) => {
            setInput(null);
            if (k !== null && Number(k) !== weapon) void pick(Number(k));
          }}
          defaultFilter={(text) => shownNames.has(text)}
          menuTrigger="focus"
          className="flex min-w-0 flex-1 flex-col gap-1"
        >
          <Label className="text-xs text-fg-2">{t("loadout.weapon.label")}</Label>
          <div className="flex h-8 items-stretch overflow-hidden rounded-md border border-border bg-surface-1 focus-within:border-accent">
            <Input
              placeholder={t("loadout.weapon.placeholder")}
              className="w-full min-w-0 bg-transparent px-2 text-sm text-fg-1 outline-none placeholder:text-fg-3"
            />
            <AriaButton aria-label={t("loadout.weapon.showAll")} className={cx("px-2 text-fg-2", INTERACTIVE)}>
              <Icon name="chevron-down" size={14} />
            </AriaButton>
          </div>
          <Popover className="w-[var(--trigger-width)] overflow-auto rounded-md border border-border bg-surface-1 shadow-[var(--shadow-raised)]">
            <ListBox
              className="max-h-80 p-1 outline-none"
              renderEmptyState={() => <div className="p-2 text-sm text-fg-3">{t("loadout.weapon.empty")}</div>}
            >
              {(item: ComboBoxItem) => {
                const hidden = outside && item.id === current?.key;
                return (
                  <ListBoxItem
                    id={item.id}
                    textValue={item.textValue}
                    isDisabled={hidden}
                    className={cx(
                      "flex min-h-8 cursor-default items-center gap-2 rounded px-2 text-sm text-fg-1 outline-none data-[focused]:bg-surface-3 data-[selected]:font-semibold",
                      hidden && "hidden",
                    )}
                  >
                    {item.content}
                  </ListBoxItem>
                );
              }}
            </ListBox>
          </Popover>
        </AriaComboBox>
      </div>
      <FilterChips
        label={t("loadout.weapon.filterSlot")}
        value={slotFilter}
        options={[{ id: ALL, label: t("loadout.weapon.filterAll") }, ...slots.map((s) => ({ id: s, label: t(slotLabel(s)) }))]}
        onChange={(v) => {
          setSlotFilter(v);
          setClassFilter(ALL);
        }}
      />
      {classes.length > 1 && (
        <FilterChips
          label={t("loadout.weapon.filterClass")}
          value={classFilter}
          options={[{ id: ALL, label: t("loadout.weapon.filterAll") }, ...classes.map((c) => ({ id: c, label: t(classLabel(c)) }))]}
          onChange={setClassFilter}
        />
      )}
    </div>
  );
}

function FilterChips({ label, value, options, onChange }: { label: string; value: string; options: { id: string; label: string }[]; onChange: (v: string) => void }) {
  return (
    <ToggleButtonGroup
      aria-label={label}
      selectionMode="single"
      disallowEmptySelection
      selectedKeys={[value]}
      onSelectionChange={(keys: Set<Key>) => {
        const [k] = [...keys];
        if (k != null) onChange(String(k));
      }}
      className="flex flex-wrap gap-1"
    >
      {options.map((o) => (
        <ToggleButton
          key={o.id}
          id={o.id}
          className={cx(
            "inline-flex min-h-6 items-center rounded-full border border-border bg-surface-1 px-2 text-xs text-fg-2 data-[hovered]:text-fg-1 data-[selected]:border-accent data-[selected]:text-fg-1",
            INTERACTIVE,
          )}
        >
          {o.label}
        </ToggleButton>
      ))}
    </ToggleButtonGroup>
  );
}

/**
 * Switches to a weapon: asks the server which installed items stay legal, switches, and shows the undoable toast
 * listing what was dropped (frontend.md §5). Only the latest pick applies: a new pick aborts the previous one's
 * candidate requests, and an answer that arrives after a newer pick is ignored. An edit made while the server is
 * asked makes the legality stale, so it is asked again against the current document (at most `MAX_PICK_ROUNDS`).
 * The toast's Undo only reverts the switch while the switch is the last change (`revision` unchanged).
 */
export const MAX_PICK_ROUNDS = 3;

export function usePickWeapon(index: CatalogIndex | undefined) {
  const t = useT();
  const toast = useToast();
  const latest = useRef<{ seq: number; ctl: AbortController | null }>({ seq: 0, ctl: null });
  return async (key: number) => {
    const w = index?.weapons.get(key);
    if (!w) return;
    latest.current.ctl?.abort();
    const ctl = new AbortController();
    const seq = latest.current.seq + 1;
    latest.current = { seq, ctl };
    let keep: Awaited<ReturnType<typeof legalKeep>> | undefined;
    for (let round = 0; round < MAX_PICK_ROUNDS; round += 1) {
      const before = useAppStore.getState();
      try {
        keep = await legalKeep(before.doc, w, ctl.signal);
      } catch (e) {
        if (isAbortError(e)) return;
        throw e;
      }
      if (latest.current.seq !== seq) return;
      if (useAppStore.getState().revision === before.revision) break;
    }
    if (latest.current.seq !== seq || !keep) return;
    latest.current.ctl = null;
    const { dropped } = useAppStore.getState().setWeapon(key, keep);
    const revision = useAppStore.getState().revision;
    if (dropped.length > 0) {
      toast({
        text: t("loadout.weapon.dropped", { count: dropped.length, weapon: w.name }),
        details: dropped.map((e) => slotItemName(e.content, index, t)),
        undoRevision: revision,
        onUndo: () => {
          if (useAppStore.getState().revision === revision) useAppStore.getState().undo();
        },
      });
    }
  };
}
