// The riven builder (frontend.md §4 RivenEditor, §6 row 16, PAR-16; 04 §8, 09 §12): up to four trait rows from the
// weapon's riven class (09 E-9.50), values typed as the card shows them (04 §8.2 units: %, ×faction, metres/seconds/
// counts), at most three base elements, rank, polarity and drain, a live card preview, and the legal value range of
// each installed trait from `CalcReport.riven` (09 E-9.56, API-14). Fire rate on a bow counts double (04 §8.1).
import { useMemo, useState } from "react";
import type { Polarity, Riven, RivenClass, RivenTrait, RivenTraitSchema } from "../../api/generated";
import { useSchema } from "../../api/queries";
import { useT, useDynamicT } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { Badge, Button, Dialog, IconButton, NumberField, Skeleton, cx } from "../../design/primitives";
import { useAppStore, type SlotId } from "../../state/store";
import { SelectField } from "./ItemParamEditor";
import { PolarityGlyph, polarityLabel } from "./PolarityGlyph";
import {
  BASE_ELEMENTS,
  MAX_RIVEN_BASE_ELEMENTS,
  MAX_RIVEN_TRAITS,
  rivenClassOf,
  rivenDisplayToModel,
  rivenLayout,
  rivenModelToDisplay,
  rivenRole,
} from "./model";
import { humanize, slotName } from "./names";
import { useCurrentWeapon, useReport } from "./useLoadout";

const NO_TRAIT = "";
const UNKNOWN = "unknown";
/** A riven's polarity is one of madurai, naramon, vazarin or unknown (09 §12.2). */
export const RIVEN_POLARITIES: readonly Polarity[] = ["madurai", "naramon", "vazarin"];

export interface DraftRow {
  trait: string;
  /** The value as the card shows it (percent, multiplier or raw). */
  shown: number;
}

export const rivenClassLabel = (c: RivenClass) => `loadout.riven.class.${c}` as MessageId;

/** The card text of a trait value: `+150.3%`, `×1.535`, `+2.7`. */
export function formatShown(t: RivenTraitSchema | undefined, shown: number, locale = "en"): string {
  if (!t) return String(shown);
  const n = new Intl.NumberFormat(locale, { maximumFractionDigits: 3, signDisplay: t.unit === "faction_multiplier" ? "never" : "always" });
  if (t.unit === "percent") return `${n.format(shown)}%`;
  if (t.unit === "faction_multiplier") return `×${n.format(shown)}`;
  return n.format(shown);
}

/** Converts the editor rows to a riven document (model units, 04 §8.2). */
export function rowsToTraits(rows: readonly DraftRow[], schema: ReadonlyMap<string, RivenTraitSchema>): RivenTrait[] {
  return rows
    .filter((r) => r.trait !== NO_TRAIT && schema.has(r.trait) && !Number.isNaN(r.shown))
    .map((r) => ({ trait: r.trait, value: rivenDisplayToModel((schema.get(r.trait) as RivenTraitSchema).unit, r.trait, r.shown) }));
}

/** The traits a row may choose: the class's traits not used by other rows, base elements capped at three. */
export function traitChoices(
  all: readonly RivenTraitSchema[],
  cls: RivenClass | null,
  rows: readonly DraftRow[],
  row: number,
): RivenTraitSchema[] {
  const used = new Set(rows.filter((_, i) => i !== row).map((r) => r.trait));
  const elems = rows.filter((r, i) => i !== row && isBaseElement(all, r.trait)).length;
  return all.filter(
    (tr) =>
      (cls === null || tr.classes.includes(cls)) &&
      !used.has(tr.id) &&
      (elems < MAX_RIVEN_BASE_ELEMENTS || !isBaseElement(all, tr.id)),
  );
}

function isBaseElement(all: readonly RivenTraitSchema[], id: string): boolean {
  const e = all.find((x) => x.id === id)?.element;
  return e !== undefined && BASE_ELEMENTS.includes(e);
}

export interface RivenEditorProps {
  slot: SlotId | null;
  onClose: () => void;
}

export function RivenEditor({ slot, onClose }: RivenEditorProps) {
  const t = useT();
  const loaded = useSchema().data !== undefined;
  return (
    <Dialog
      isOpen={slot !== null}
      onOpenChange={(o) => !o && onClose()}
      size="lg"
      title={slot ? t("loadout.riven.title", { slot: slotName(slot, t) }) : ""}
    >
      {slot && (loaded ? <RivenForm slot={slot} onClose={onClose} /> : <Skeleton lines={4} />)}
    </Dialog>
  );
}

function RivenForm({ slot, onClose }: { slot: SlotId; onClose: () => void }) {
  const t = useT();
  const dt = useDynamicT();
  const schema = useSchema().data;
  const weapon = useCurrentWeapon();
  const report = useReport();
  const entry = useAppStore((s) => s.doc.build.slots.find((e) => e.slot === slot));
  const setRiven = useAppStore((s) => s.setRiven);
  const removeItem = useAppStore((s) => s.removeItem);
  const existing = entry && "riven" in entry.content ? entry.content.riven : undefined;
  const cls: RivenClass | null = existing?.class ?? (weapon.summary ? rivenClassOf(weapon.summary) : null);
  const traits = useMemo(() => schema?.riven_traits ?? [], [schema]);
  const byId = useMemo(() => new Map(traits.map((x) => [x.id, x])), [traits]);
  const [rows, setRows] = useState<DraftRow[]>(() =>
    (existing?.traits ?? []).map((tr) => ({
      trait: tr.trait,
      shown: byId.size > 0 && byId.has(tr.trait) ? rivenModelToDisplay((byId.get(tr.trait) as RivenTraitSchema).unit, tr.trait, tr.value) : tr.value,
    })),
  );
  const [rank, setRank] = useState<number>(existing?.rank ?? 8);
  const [polarity, setPolarity] = useState<string>(
    existing?.polarity !== undefined && RIVEN_POLARITIES.includes(existing.polarity) ? existing.polarity : UNKNOWN,
  );
  const [drain, setDrain] = useState<number>(existing?.drain ?? Number.NaN);

  const traitLabel = (id: string) => dt(byId.get(id)?.label ?? `riven.trait.${id}`, undefined, humanize(id));
  const isBow = weapon.summary?.class === "bow" || weapon.summary?.traits.includes("bow");
  const ranges = (report?.riven ?? []).filter((r) => r.slot === slot);
  const traitsOut = rowsToTraits(rows, byId);
  // Roles by sgn(v/b) and the full layout rule of 09 E-9.54 (2 or 3 positives, at most 1 negative; v = 0 has no role).
  const layout = rivenLayout(traitsOut);
  const layoutBad = !layout.legal;

  const update = (i: number, patch: Partial<DraftRow>) => setRows((rs) => rs.map((r, j) => (j === i ? { ...r, ...patch } : r)));
  const save = () => {
    if (!cls) return;
    const riven: Riven = { class: cls, traits: traitsOut };
    if (rank !== 8) riven.rank = rank;
    if (polarity !== UNKNOWN) riven.polarity = polarity as Polarity;
    if (!Number.isNaN(drain)) riven.drain = drain;
    if (existing?.family !== undefined) riven.family = existing.family;
    setRiven(slot, riven);
    onClose();
  };

  if (cls === null) {
    return <p className="m-0 text-sm text-fg-2">{t("loadout.riven.noClass")}</p>;
  }

  return (
    <div className="grid gap-4 md:grid-cols-[minmax(0,1fr)_16rem]" data-testid="riven-editor">
      <div className="flex flex-col gap-3">
        <p className="m-0 text-xs text-fg-2">
          {t("loadout.riven.classIs", { cls: t(rivenClassLabel(cls)) })}
          {isBow && <span className="ml-2">{t("loadout.riven.bowFireRate")}</span>}
        </p>
        {rows.map((row, i) => {
          const sch = byId.get(row.trait);
          const range = ranges.find((r) => r.trait_id === row.trait);
          const unitText =
            sch?.unit === "percent" ? t("common.unit.percent") : sch?.unit === "faction_multiplier" ? t("loadout.riven.unit.multiplier") : undefined;
          return (
            <fieldset key={i} className="m-0 flex flex-col gap-1 rounded-md border border-border p-2" data-testid="riven-row">
              <legend className="px-1 text-xs text-fg-2">{t("loadout.riven.trait", { n: i + 1 })}</legend>
              <div className="grid grid-cols-[minmax(0,1fr)_8rem_auto] items-end gap-2">
                <SelectField
                  label={t("loadout.riven.stat")}
                  value={row.trait}
                  options={[
                    { id: NO_TRAIT, label: t("loadout.riven.chooseStat") },
                    ...traitChoices(traits, cls, rows, i).map((x) => ({ id: x.id, label: traitLabel(x.id) })),
                  ]}
                  onChange={(v) => update(i, { trait: v, shown: v === NO_TRAIT ? Number.NaN : row.shown })}
                />
                <NumberField
                  label={t("loadout.riven.value")}
                  value={row.shown}
                  step={sch?.unit === "faction_multiplier" ? 0.001 : 0.1}
                  unit={unitText}
                  isDisabled={row.trait === NO_TRAIT}
                  onChange={(v) => update(i, { shown: v })}
                />
                <IconButton icon="close" label={t("loadout.riven.removeTrait", { n: i + 1 })} onPress={() => setRows((rs) => rs.filter((_, j) => j !== i))} />
              </div>
              {sch?.unit === "faction_multiplier" && <span className="text-xs text-fg-3">{t("loadout.riven.factionHelp")}</span>}
              {range?.range && sch && (
                <span className="text-xs text-fg-2" data-testid="riven-range">
                  {t("loadout.riven.range", {
                    min: formatShown(sch, rivenModelToDisplay(sch.unit, row.trait, range.range.min)),
                    max: formatShown(sch, rivenModelToDisplay(sch.unit, row.trait, range.range.max)),
                  })}
                </span>
              )}
              {range && !range.range && row.trait !== NO_TRAIT && (
                <span className="text-xs text-warning">{t("loadout.riven.noRange")}</span>
              )}
            </fieldset>
          );
        })}
        {rows.length < MAX_RIVEN_TRAITS && (
          <Button variant="secondary" size="sm" className="self-start" onPress={() => setRows((rs) => [...rs, { trait: NO_TRAIT, shown: Number.NaN }])}>
            {t("loadout.riven.addTrait")}
          </Button>
        )}
        {layoutBad && traitsOut.length > 0 && (
          <p className="m-0 text-xs text-danger" role="alert">
            {t("loadout.riven.layout", { positive: layout.positive, negative: layout.negative })}
          </p>
        )}
        <div className="grid grid-cols-3 gap-2">
          <NumberField label={t("loadout.riven.rank")} minValue={0} maxValue={8} step={1} value={rank} onChange={(v) => !Number.isNaN(v) && setRank(v)} />
          <SelectField
            label={t("loadout.riven.polarity")}
            value={polarity}
            options={[{ id: UNKNOWN, label: t("loadout.riven.polarityUnknown") }, ...RIVEN_POLARITIES.map((p) => ({ id: p, label: t(polarityLabel(p)) }))]}
            onChange={setPolarity}
          />
          <NumberField label={t("loadout.riven.drain")} minValue={0} maxValue={30} step={1} value={drain} placeholder={t("common.default")} onChange={setDrain} />
        </div>
        <div className="flex flex-wrap gap-2">
          <Button variant="primary" onPress={save} isDisabled={layoutBad}>
            {t("loadout.riven.save")}
          </Button>
          {existing && (
            <Button
              variant="danger"
              onPress={() => {
                removeItem(slot);
                onClose();
              }}
            >
              {t("loadout.menu.remove")}
            </Button>
          )}
          <Button variant="ghost" onPress={onClose}>
            {t("common.cancel")}
          </Button>
        </div>
      </div>
      <RivenCard cls={cls} rows={rows} byId={byId} traitLabel={traitLabel} rank={rank} polarity={polarity === UNKNOWN ? undefined : (polarity as Polarity)} drain={drain} />
    </div>
  );
}

/** The live card preview. */
function RivenCard({
  cls,
  rows,
  byId,
  traitLabel,
  rank,
  polarity,
  drain,
}: {
  cls: RivenClass;
  rows: readonly DraftRow[];
  byId: ReadonlyMap<string, RivenTraitSchema>;
  traitLabel: (id: string) => string;
  rank: number;
  polarity: Polarity | undefined;
  drain: number;
}) {
  const t = useT();
  return (
    <figure
      className="m-0 flex flex-col gap-2 self-start rounded-lg border-2 bg-surface-1 p-3"
      style={{ borderColor: "#a77de3" }}
      data-testid="riven-card"
      aria-label={t("loadout.riven.preview")}
    >
      <figcaption className="flex items-center gap-2 text-sm font-semibold text-fg-1">
        <PolarityGlyph polarity={polarity} size={14} />
        <span className="flex-1">{t("loadout.riven.cardTitle", { cls: t(rivenClassLabel(cls)) })}</span>
        {!Number.isNaN(drain) && <span className="num text-fg-2">{drain}</span>}
      </figcaption>
      <ul className="m-0 flex list-none flex-col gap-1 p-0 text-sm">
        {rows
          .filter((r) => r.trait !== NO_TRAIT && !Number.isNaN(r.shown))
          .map((r) => {
            const sch = byId.get(r.trait);
            // A curse by its role sgn(v/b) (09 E-9.54), not by the sign of v: +Ammo Efficiency and −Recoil are bonuses.
            const negative = rivenRole(r.trait, rivenDisplayToModel(sch?.unit ?? "percent", r.trait, r.shown)) < 0;
            return (
              <li key={r.trait} className={cx("flex items-baseline gap-1", negative ? "text-danger" : "text-fg-1")}>
                <span className="num font-semibold">{formatShown(sch, r.shown)}</span>
                <span>{traitLabel(r.trait)}</span>
                {negative && <Badge tone="danger">{t("loadout.riven.negative")}</Badge>}
              </li>
            );
          })}
      </ul>
      <span className="text-xs text-fg-2">{t("loadout.riven.cardRank", { rank })}</span>
    </figure>
  );
}
