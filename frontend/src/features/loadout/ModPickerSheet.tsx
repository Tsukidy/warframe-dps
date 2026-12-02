// The item picker of a slot (frontend.md §4 ModPickerSheet, §6 row 14, PAR-14), backed by `/api/candidates`: search
// by name or stat, legal items first and blocked ones greyed with the server's reason, set badges with the equipped
// piece count, and for a filled slot its rank, parameters and removal. Shards filter by colour; general weapon slots
// offer a riven.
import { useMemo, useRef, useState } from "react";
import { Input, Label, ListBox, ListBoxItem, SearchField, type Key } from "react-aria-components";
import type { Candidate, ItemSummary, SlotContent, ShardColor } from "../../api/generated";
import { useCandidates, useItemDetail } from "../../api/queries";
import { useServerMessage, useT, useDynamicT } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { Badge, Button, EmptyState, ItemImage, NumberField, Sheet, Skeleton, StatusBadge, Toggle } from "../../design/primitives";
import { useAppStore, type SlotId } from "../../state/store";
import { SLOT_ACCEPTS, setCounts, slotKind } from "./model";
import { PolarityGlyph } from "./PolarityGlyph";
import { ItemParamEditor, SelectField } from "./ItemParamEditor";
import { humanize, slotItemName, slotName } from "./names";
import { useCatalogIndex, useCurrentWeapon } from "./useLoadout";
import { useLoadoutActions } from "./LoadoutContext";
import { rivenClassOf } from "./model";

const ANY = "";
const SHARD_COLORS: readonly ShardColor[] = ["crimson", "azure", "amber", "violet", "emerald", "topaz"];

export const shardColorLabel = (c: ShardColor) => `loadout.shard.color.${c}` as MessageId;

/** The content a picked item puts into a slot. */
export function contentFor(slot: SlotId, key: number): SlotContent {
  const kind = slotKind(slot);
  if (kind === "shard") return { shard: { item: key, tauforged: false } };
  if (kind === "subsumed") return { subsumed: { ability: key } };
  return { item: { item: key } };
}

export interface ModPickerSheetProps {
  slot: SlotId | null;
  onClose: () => void;
}

export function ModPickerSheet({ slot, onClose }: ModPickerSheetProps) {
  const t = useT();
  return (
    <Sheet
      isOpen={slot !== null}
      onOpenChange={(o) => !o && onClose()}
      title={slot ? t("loadout.picker.title", { slot: slotName(slot, t) }) : ""}
    >
      {slot && <PickerBody slot={slot} onClose={onClose} />}
    </Sheet>
  );
}

function PickerBody({ slot, onClose }: { slot: SlotId; onClose: () => void }) {
  const t = useT();
  const dt = useDynamicT();
  const index = useCatalogIndex();
  const doc = useAppStore((s) => s.doc);
  const placeItem = useAppStore((s) => s.placeItem);
  const { openRiven } = useLoadoutActions();
  const weapon = useCurrentWeapon();
  const fmt = useServerMessage(index?.name);
  const [query, setQuery] = useState("");
  const listRef = useRef<HTMLDivElement>(null);
  const [stat, setStat] = useState(ANY);
  const [color, setColor] = useState<string>(ANY);
  const kind = slotKind(slot);
  const accepts = SLOT_ACCEPTS[kind];
  const candidates = useCandidates(doc, slot, query.trim() || undefined, stat ? { stat } : {});
  const counts = useMemo(() => (index ? setCounts(doc, index.items) : new Map<number, number>()), [doc, index]);
  const entry = doc.build.slots.find((e) => e.slot === slot);

  const stats = useMemo(() => {
    const s = new Set<string>();
    for (const i of index?.catalog.items ?? []) if (accepts.includes(i.kind)) for (const k of i.stats) s.add(k);
    return [...s].sort();
  }, [index, accepts]);

  const rows = useMemo(() => {
    const list: { c: Candidate; item: ItemSummary }[] = [];
    for (const c of candidates.data ?? []) {
      const item = index?.items.get(c.key);
      if (!item) continue;
      if (kind === "shard" && color !== ANY && item.color !== color) continue;
      list.push({ c, item });
    }
    return list;
  }, [candidates.data, index, kind, color]);

  const choose = (key: number) => {
    placeItem(slot, contentFor(slot, key));
    onClose();
  };

  const rivenAllowed = kind === "mod" && weapon.summary !== undefined && rivenClassOf(weapon.summary) !== null;

  return (
    <div className="flex flex-col gap-3" data-testid="mod-picker">
      {entry && <CurrentContent slot={slot} />}
      <SearchField
        value={query}
        onChange={setQuery}
        className="flex flex-col gap-1"
        autoFocus
        onKeyDown={(e) => {
          // ArrowDown moves into the results (as in a combobox); Enter takes the only legal result that answers the
          // typed query (the list lags the typing by the debounce). Other keys keep their default handling
          // (React Aria stops propagation unless told otherwise; Escape must reach the sheet).
          if (e.key === "ArrowDown") {
            e.preventDefault();
            listRef.current?.querySelector<HTMLElement>('[role="option"]:not([aria-disabled="true"])')?.focus();
            return;
          }
          if (e.key === "Enter") {
            const q = query.trim().toLocaleLowerCase();
            const legal = rows.filter((r) => r.c.legal && r.item.name.toLocaleLowerCase().includes(q));
            if (q.length > 0 && legal.length === 1 && legal[0]) choose(legal[0].c.key);
            return;
          }
          e.continuePropagation();
        }}
      >
        <Label className="text-xs text-fg-2">{t("loadout.picker.search")}</Label>
        <Input
          placeholder={t("loadout.picker.searchPlaceholder")}
          className="h-8 rounded-md border border-border bg-surface-1 px-2 text-sm text-fg-1 outline-none focus:border-accent"
        />
      </SearchField>
      {stats.length > 0 && (
        <SelectField
          label={t("loadout.picker.stat")}
          value={stat}
          options={[{ id: ANY, label: t("loadout.picker.statAny") }, ...stats.map((s) => ({ id: s, label: dt(`stat.${s}`, undefined, humanize(s)) }))]}
          onChange={setStat}
        />
      )}
      {kind === "shard" && (
        <SelectField
          label={t("loadout.shard.color")}
          value={color}
          options={[{ id: ANY, label: t("loadout.picker.statAny") }, ...SHARD_COLORS.map((c) => ({ id: c, label: t(shardColorLabel(c)) }))]}
          onChange={setColor}
        />
      )}
      {rivenAllowed && (
        <Button
          variant="secondary"
          onPress={() => {
            onClose();
            openRiven(slot);
          }}
        >
          {entry && "riven" in entry.content ? t("loadout.picker.editRiven") : t("loadout.picker.addRiven")}
        </Button>
      )}
      {candidates.isLoading && <Skeleton lines={4} />}
      {candidates.isError && <EmptyState icon="warning" title={t("loadout.picker.error")} />}
      {candidates.data && rows.length === 0 && <EmptyState title={t("loadout.picker.none")} />}
      {rows.length > 0 && (
        <ListBox
          aria-label={t("loadout.picker.results")}
          disabledKeys={rows.filter((r) => !r.c.legal).map((r) => r.c.key)}
          ref={listRef}
          onAction={(k: Key) => choose(Number(k))}
          className="flex flex-col gap-1 outline-none"
          data-testid="candidate-list"
        >
          {rows.map(({ c, item }) => {
            const set = item.set !== undefined ? index?.sets.get(item.set) : undefined;
            const reason = c.legal ? undefined : fmt(c.reason);
            return (
              <ListBoxItem
                key={c.key}
                id={c.key}
                textValue={item.name}
                className="flex min-h-10 cursor-default items-center gap-2 rounded-md border border-border bg-surface-1 px-2 py-1 text-sm text-fg-1 outline-none data-[disabled]:opacity-70 data-[focused]:border-accent data-[focus-visible]:outline-2 data-[focus-visible]:outline-accent"
              >
                <ItemImage imageKey={item.key} name={item.name} hasImage={item.image} size={28} />
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="flex min-w-0 items-center gap-1">
                    {item.polarity && <PolarityGlyph polarity={item.polarity} size={12} />}
                    <span className="truncate font-medium">{item.name}</span>
                  </span>
                  {reason && <span className="text-xs text-fg-2">{t("loadout.picker.blocked", { reason })}</span>}
                </span>
                {set && item.set !== undefined && (
                  <Badge tone="stat">{t("loadout.tile.set", { set: set.name, count: counts.get(item.set) ?? 0, total: set.members.length })}</Badge>
                )}
                {item.status !== "verified" && <StatusBadge status={item.status} />}
                {item.drain !== 0 && <span className="num text-xs text-fg-2">{item.drain}</span>}
              </ListBoxItem>
            );
          })}
        </ListBox>
      )}
    </div>
  );
}

/** Rank, parameters, Tauforged switch and Remove for the slot's current content. */
function CurrentContent({ slot }: { slot: SlotId }) {
  const t = useT();
  const index = useCatalogIndex();
  const entry = useAppStore((s) => s.doc.build.slots.find((e) => e.slot === slot));
  const setItemRank = useAppStore((s) => s.setItemRank);
  const setItemParam = useAppStore((s) => s.setItemParam);
  const placeItem = useAppStore((s) => s.placeItem);
  const removeItem = useAppStore((s) => s.removeItem);
  const itemKey = entry && "item" in entry.content ? entry.content.item.item : undefined;
  const detail = useItemDetail(itemKey);
  if (!entry) return null;
  const c = entry.content;
  const summary = itemKey !== undefined ? index?.items.get(itemKey) : undefined;
  const name = slotItemName(c, index, t);
  return (
    <section className="flex flex-col gap-2 rounded-md border border-border bg-surface-2 p-2" aria-label={t("loadout.picker.current")}>
      <p className="m-0 text-sm font-semibold text-fg-1">{t("loadout.picker.currentItem", { name })}</p>
      {"item" in c && summary && summary.max_rank > 0 && (
        <NumberField
          label={t("loadout.picker.rank")}
          minValue={0}
          maxValue={summary.max_rank}
          step={1}
          value={c.item.rank ?? summary.max_rank}
          onChange={(r) => !Number.isNaN(r) && setItemRank(slot, r === summary.max_rank ? undefined : r)}
        />
      )}
      {"item" in c && detail.data && (
        <ItemParamEditor params={detail.data.params} values={c.item.params} onChange={(k, v) => setItemParam(slot, k, v)} />
      )}
      {"shard" in c && (
        <Toggle
          label={t("loadout.shard.tauforged")}
          isSelected={c.shard.tauforged}
          onChange={(on) => placeItem(slot, { shard: { ...c.shard, tauforged: on } })}
        />
      )}
      <Button variant="danger" size="sm" onPress={() => removeItem(slot)} className="self-start">
        {t("loadout.menu.remove")}
      </Button>
    </section>
  );
}
