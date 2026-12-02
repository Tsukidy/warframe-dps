// Polarities and capacity (frontend.md §4 PolarityEditor + CapacityBar; 09 §6, E-9.14-E-9.19; T-35). The editor sets
// the weapon rank, Orokin Catalyst, a capacity override and each slot's polarity after Forma (absent = innate,
// `null` = Forma'd to none, M-8); the warframe panel uses the same select for the frame's slots. The bars show the
// server's capacity report: used / capacity, the minimum Forma of E-9.19 (regular and Umbra), the overlevel bound
// and the capacity mode for the weapon, and `capacity.warframe` for a complete frame.
import type { ReactNode } from "react";
import type { CapacityMode, CapacityReport, ItemCapacity, Polarity, WeaponDetail, WeaponItemDoc } from "../../api/generated";
import { Checkbox, CheckboxGroup, Label } from "react-aria-components";
import { useT } from "../../i18n/I18nProvider";
import { Icon } from "../../design/Icon";
import { INTERACTIVE } from "../../design/primitives/cx";
import type { MessageId } from "../../i18n/messages";
import { Badge, NumberField, Toggle, cx } from "../../design/primitives";
import { useAppStore, type SlotId } from "../../state/store";
import { useSchema } from "../../api/queries";
import { useDynamicT } from "../../i18n/I18nProvider";
import { SelectField } from "./ItemParamEditor";
import { POLARITIES, polarityLabel } from "./PolarityGlyph";
import { GEN_SLOTS } from "./model";
import { slotName, humanize } from "./names";

const INNATE = "innate";
const NONE = "none";

/** A slot → polarity-after-Forma map (`WeaponItemDoc.polarities`, `WarframeDoc.polarities`; M-8). */
export type PolarityMap = Partial<Record<SlotId, Polarity | null>>;

/**
 * Innate polarity of a weapon slot (WeaponDetail.polarities in general-slot order; exilus). The stance slot's innate
 * polarity is not in `WeaponDetail` (CONTRACTS.md T30-R9), so it is `undefined` (unknown), not "no polarity".
 */
export function innatePolarity(detail: WeaponDetail, slot: SlotId): Polarity | null | undefined {
  if (slot === "stance") return undefined;
  if (slot === "exilus") return detail.exilus_polarity ?? null;
  const i = (GEN_SLOTS as readonly string[]).indexOf(slot);
  return i >= 0 ? (detail.polarities[i] ?? null) : null;
}

/** The polarity after Forma from a map (`polarities[slot]`: absent = innate, null = none), else the innate one. */
export function afterForma(map: PolarityMap | undefined, slot: SlotId, innate: Polarity | null | undefined): Polarity | null | undefined {
  if (map && slot in map) return map[slot] ?? null;
  return innate;
}

/** The slot's polarity after Forma (`polarities[slot]`: absent = innate, null = none). */
export function effectivePolarity(detail: WeaponDetail, item: WeaponItemDoc | undefined, slot: SlotId): Polarity | null | undefined {
  return afterForma(item?.polarities, slot, innatePolarity(detail, slot));
}

/** `map` with `slot` set from a select value (innate removes the entry, none is `null`); undefined when empty. */
export function withPolarity(map: PolarityMap | undefined, slot: SlotId, v: string): PolarityMap | undefined {
  const next: PolarityMap = { ...(map ?? {}) };
  if (v === INNATE) delete next[slot];
  else next[slot] = v === NONE ? null : (v as Polarity);
  return Object.keys(next).length > 0 ? next : undefined;
}

/** One slot's polarity select: innate (named, or "unknown"), none, or a polarity (09 §6.1). */
export function PolaritySelect({
  slot,
  map,
  innate,
  onChange,
}: {
  slot: SlotId;
  map: PolarityMap | undefined;
  innate: Polarity | null | undefined;
  onChange: (v: string) => void;
}) {
  const t = useT();
  const value = map && slot in map ? (map[slot] ?? NONE) : INNATE;
  return (
    <SelectField
      label={slotName(slot, t)}
      value={value}
      options={[
        {
          id: INNATE,
          label: innate === undefined ? t("loadout.polarity.innateUnknown") : t("loadout.polarity.innate", { polarity: t(polarityLabel(innate)) }),
        },
        { id: NONE, label: t("loadout.polarity.none") },
        ...POLARITIES.map((x) => ({ id: x, label: t(polarityLabel(x)) })),
      ]}
      onChange={onChange}
    />
  );
}

export function PolarityEditor({ detail }: { detail: WeaponDetail }) {
  const t = useT();
  const item = useAppStore((s) => s.doc.build.weapon_item);
  const setWeaponItem = useAppStore((s) => s.setWeaponItem);
  const slots = detail.slot_layout.slots.filter((s) => s.startsWith("gen") || s === "exilus" || s === "stance");
  return (
    <div className="flex flex-col gap-2" data-testid="polarity-editor">
      <div className="grid grid-cols-2 gap-2">
        <NumberField
          label={t("loadout.capacity.rank")}
          minValue={0}
          maxValue={detail.max_rank}
          step={1}
          value={item?.rank ?? detail.max_rank}
          onChange={(r) => !Number.isNaN(r) && setWeaponItem({ rank: r === detail.max_rank ? undefined : r })}
        />
        <NumberField
          label={t("loadout.capacity.override")}
          minValue={0}
          maxValue={200}
          step={1}
          value={item?.capacity_override ?? Number.NaN}
          placeholder={t("common.default")}
          onChange={(v) => setWeaponItem({ capacity_override: Number.isNaN(v) ? undefined : v })}
        />
      </div>
      <Toggle
        label={t("loadout.capacity.catalyst")}
        isSelected={item?.catalyst ?? true}
        onChange={(on) => setWeaponItem({ catalyst: on ? undefined : false })}
      />
      <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
        {slots.map((slot) => (
          <PolaritySelect
            key={slot}
            slot={slot}
            map={item?.polarities}
            innate={innatePolarity(detail, slot)}
            onChange={(v) => setWeaponItem({ polarities: withPolarity(item?.polarities, slot, v) })}
          />
        ))}
      </div>
    </div>
  );
}

function modeValue(mode: CapacityMode | undefined): string {
  if (mode === undefined) return "any_forma";
  return typeof mode === "string" ? mode : "budget";
}

/** The capacity mode control (T-35, a custom toggle of the build group). */
export function CapacityModeSelect() {
  const t = useT();
  const dt = useDynamicT();
  const schema = useSchema().data;
  const mode = useAppStore((s) => s.doc.scenario.toggles.capacity);
  const setToggle = useAppStore((s) => s.setToggle);
  const toggle = schema?.toggles.find((x) => x.id === "T-35");
  const options = ["ignore", "current", "any_forma", "budget"].map((v) => ({
    id: v,
    label: dt(toggle?.control.options?.find((o) => o.value === v)?.label ?? `toggle.T-35.opt.${v}`, undefined, humanize(v)),
  }));
  const value = modeValue(mode);
  return (
    <div className="grid grid-cols-[1fr_7rem] items-end gap-2">
      <SelectField
        label={dt(toggle?.label ?? "toggle.T-35.label", undefined, t("loadout.capacity.mode"))}
        value={value}
        options={options}
        onChange={(v) => setToggle("toggles.capacity", v === "budget" ? { budget: 1 } : v === "any_forma" ? undefined : v)}
      />
      {typeof mode === "object" && (
        <NumberField
          label={t("loadout.capacity.budget")}
          minValue={0}
          maxValue={20}
          step={1}
          value={mode.budget}
          onChange={(n) => !Number.isNaN(n) && setToggle("toggles.capacity", { budget: n })}
        />
      )}
      <FormaTypes className="col-span-2" />
    </div>
  );
}

const FORMA_TYPES = ["forma", "umbra", "omni", "stance", "aura"] as const;
type FormaType = (typeof FORMA_TYPES)[number];

/** The Forma types the minimum-Forma search may use (T-35 `toggles.forma_types`, 09 §6.1; default all). */
export function FormaTypes({ className }: { className?: string }) {
  const t = useT();
  const types = useAppStore((s) => s.doc.scenario.toggles.forma_types);
  const setToggle = useAppStore((s) => s.setToggle);
  const value = types ?? [...FORMA_TYPES];
  return (
    <CheckboxGroup
      value={value}
      onChange={(v) => {
        const next: FormaType[] = FORMA_TYPES.filter((x) => v.includes(x));
        setToggle("toggles.forma_types", next.length === FORMA_TYPES.length ? undefined : next);
      }}
      className={cx("flex flex-col gap-1", className)}
    >
      <Label className="text-xs text-fg-2">{t("loadout.capacity.formaTypes")}</Label>
      <div className="flex flex-wrap gap-x-3 gap-y-1">
        {FORMA_TYPES.map((x) => (
          <Checkbox key={x} value={x} className={cx("group flex min-h-6 items-center gap-1.5 text-sm text-fg-1", INTERACTIVE)}>
            <span
              aria-hidden
              className="inline-flex size-4 items-center justify-center rounded border border-border-strong bg-surface-1 group-data-[selected]:border-accent-fill group-data-[selected]:bg-accent-fill"
            >
              <Icon name="check" size={10} className="hidden text-on-accent group-data-[selected]:block" />
            </span>
            {t(`loadout.capacity.formaType.${x}` as MessageId)}
          </Checkbox>
        ))}
      </div>
    </CheckboxGroup>
  );
}

/** Used / capacity and the minimum Forma of one item (09 E-9.17, E-9.19): the weapon's or the warframe's. */
function ItemCapacityBar({
  capacity,
  label,
  testId,
  children,
}: {
  capacity: ItemCapacity;
  label: string;
  testId: string;
  children?: ReactNode;
}) {
  const t = useT();
  const over = capacity.used > capacity.capacity;
  const frac = capacity.capacity > 0 ? Math.min(1, Math.max(0, capacity.used / capacity.capacity)) : 0;
  return (
    <div className="flex flex-col gap-1" data-testid={testId}>
      <div className="flex items-baseline justify-between gap-2 text-xs">
        <span className="text-fg-2">{label}</span>
        <span className={cx("num font-semibold", over ? "text-danger" : "text-fg-1")}>
          {t("loadout.capacity.used", { used: capacity.used, capacity: capacity.capacity })}
        </span>
      </div>
      <div
        role="meter"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={capacity.capacity}
        aria-valuenow={Math.max(0, Math.min(capacity.used, capacity.capacity))}
        aria-valuetext={t("loadout.capacity.used", { used: capacity.used, capacity: capacity.capacity })}
        className="h-1.5 w-full overflow-hidden rounded-full bg-surface-3"
      >
        <div className={cx("h-full rounded-full", over ? "bg-danger" : "bg-accent-fill")} style={{ width: `${frac * 100}%` }} />
      </div>
      <div className="flex flex-wrap items-center gap-1 text-xs text-fg-2">
        {capacity.forma === null ? (
          <Badge tone="danger">{t("loadout.capacity.noLayout")}</Badge>
        ) : (
          <Badge tone={capacity.forma + (capacity.umbra_forma ?? 0) > 0 ? "warning" : "success"}>
            {t("loadout.capacity.forma", { forma: capacity.forma, umbra: capacity.umbra_forma ?? 0 })}
          </Badge>
        )}
        {children}
      </div>
    </div>
  );
}

/** Used / capacity, minimum Forma and the overlevel bound of the weapon from `CalcReport.capacity` (09 §6). */
export function CapacityBar({ capacity }: { capacity: CapacityReport | undefined }) {
  const t = useT();
  if (!capacity) {
    return (
      <p className="m-0 text-xs text-fg-3" data-testid="capacity-bar">
        {t("loadout.capacity.unknown")}
      </p>
    );
  }
  return (
    <ItemCapacityBar capacity={capacity} label={t("loadout.capacity.label")} testId="capacity-bar">
      {capacity.forma_applied_min !== undefined && <Badge>{t("loadout.capacity.formaApplied", { n: capacity.forma_applied_min })}</Badge>}
      <span>{t(`loadout.capacity.modeShort.${modeValue(capacity.mode)}` as MessageId)}</span>
      {capacity.riven_defaults && capacity.riven_defaults.length > 0 && (
        <span>{t("loadout.capacity.rivenDefaults", { count: capacity.riven_defaults.length })}</span>
      )}
    </ItemCapacityBar>
  );
}

/**
 * The warframe's capacity (`CalcReport.capacity.warframe`, 09 E-9.17 warframe form), which the server reports, and
 * E-9.18 checks, only when `frame_complete` is on.
 */
export function FrameCapacityBar({ capacity }: { capacity: CapacityReport | undefined }) {
  const t = useT();
  if (!capacity?.warframe) {
    return (
      <p className="m-0 text-xs text-fg-3" data-testid="frame-capacity-bar">
        {t("loadout.frame.capacityUnknown")}
      </p>
    );
  }
  return <ItemCapacityBar capacity={capacity.warframe} label={t("loadout.frame.capacity")} testId="frame-capacity-bar" />;
}
