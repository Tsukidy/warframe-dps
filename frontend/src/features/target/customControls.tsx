// Controls for the `custom` toggles of the target pane (T03b-R5: toggles whose value is structured have a component
// of their own, frontend.md §4): T-05 CO status count, T-30 melee plan with its parameters, T-33 Strength mode and
// ability duration, T-38 aiming and zoom level, T-41 pellet hit fractions, T-43 external statuses. Optional selects
// (a `select` whose default is null, T-34) get a switch plus the choice. Each control reads and writes the paths the
// descriptor's `field` names (`|`-separated for several paths).
import type {
  AttackFraction,
  ConditionMode,
  CoStatusCount,
  MeleePlanSchema,
  MeleePlanSel,
  StatusType,
  ToggleSchema,
  WeaponDetail,
} from "../../api/generated";
import { useDynamicT, useT } from "../../i18n/I18nProvider";
import { DamageGlyph } from "../../design/Icon";
import { IconButton, NumberField, PercentField, Segmented, Toggle } from "../../design/primitives";
import { STATUS_TYPES } from "../../design/damageTypes";
import { useAppStore } from "../../state/store";
import { getPath } from "../../state/paths";
import { SelectField } from "./SelectField";

/** The option list of a descriptor, labelled through i18n. */
function useOptions(toggle: ToggleSchema) {
  const dt = useDynamicT();
  return (toggle.control.options ?? []).map((o) => ({ value: o.value, label: dt(o.label, undefined, o.value) }));
}

/** T-05: `{ mode, n? }` (D-056): expected, weapon types, or a manual count N. */
export function CoStatusCountControl({ toggle }: { toggle: ToggleSchema }) {
  const dt = useDynamicT();
  const t = useT();
  const value = useAppStore((s) => getPath(s.doc, toggle.field)) as CoStatusCount | undefined;
  const setToggle = useAppStore((s) => s.setToggle);
  const options = useOptions(toggle);
  const label = dt(toggle.label);
  const cur: CoStatusCount = value ?? { mode: "expected" };
  return (
    <div className="flex flex-col gap-1" data-toggle={toggle.id}>
      <span className="text-xs text-fg-2" aria-hidden>
        {label}
      </span>
      <Segmented
        label={label}
        options={options}
        value={cur.mode}
        onChange={(mode) =>
          setToggle(toggle.field, mode === "manual" ? { mode, n: cur.n ?? toggle.control.min ?? 1 } : { mode })
        }
      />
      {cur.mode === "manual" && (
        <NumberField
          label={t("target.options.coCount")}
          value={cur.n ?? Number.NaN}
          minValue={toggle.control.min}
          maxValue={toggle.control.max}
          step={1}
          onChange={(n) => !Number.isNaN(n) && setToggle(toggle.field, { mode: "manual", n: Math.round(n) })}
        />
      )}
      <span className="text-xs text-fg-3">{dt(toggle.help, undefined, "")}</span>
    </div>
  );
}

/** Melee plans whose `MeleePlanSel` variant carries fields (serialised as `{ id: { … } }`; 07 §8.1). */
const PLANS_WITH_FIELDS = new Set(["heavy_loop", "build_spend", "slam_loop", "heavy_slam_loop", "glaive_cycle", "data_attack_loop"]);

/** The plan id of a `MeleePlanSel` value. */
export function planId(sel: MeleePlanSel | undefined): string {
  if (sel === undefined) return "auto";
  return typeof sel === "string" ? sel : (Object.keys(sel)[0] ?? "auto");
}

/** The parameters of a `MeleePlanSel` value. */
export function planParams(sel: MeleePlanSel | undefined): Record<string, unknown> {
  if (sel === undefined || typeof sel === "string") return {};
  const v = Object.values(sel)[0] as Record<string, unknown> | undefined;
  return v ?? {};
}

/** Builds a `MeleePlanSel` from an id and parameters (absent or null parameters take the model defaults). */
export function makePlan(id: string, params: Record<string, unknown>, schema?: MeleePlanSchema): MeleePlanSel {
  const hasFields = schema ? schema.params.length > 0 : PLANS_WITH_FIELDS.has(id);
  if (!hasFields) return id as MeleePlanSel;
  const clean = Object.fromEntries(Object.entries(params).filter(([, v]) => v !== null && v !== undefined));
  return { [id]: clean } as MeleePlanSel;
}

/**
 * T-30: the melee plan and its parameters (07 §8.1; `ScenarioSchema.melee_plans`). The plan list is the descriptor's
 * options; the parameters of the chosen plan come from the schema.
 */
export function MeleePlanControl({ toggle, plans }: { toggle: ToggleSchema; plans: readonly MeleePlanSchema[] }) {
  const dt = useDynamicT();
  const t = useT();
  const sel = useAppStore((s) => s.doc.scenario.toggles.melee_plan);
  const setToggle = useAppStore((s) => s.setToggle);
  const options = useOptions(toggle);
  const id = planId(sel);
  const params = planParams(sel);
  const schema = plans.find((p) => p.id === id);
  const write = (nextId: string, nextParams: Record<string, unknown>) =>
    setToggle("toggles.melee_plan", makePlan(nextId, nextParams, plans.find((p) => p.id === nextId)));
  return (
    <div className="flex flex-col gap-2" data-toggle={toggle.id}>
      <SelectField
        label={dt(toggle.label)}
        description={dt(toggle.help, undefined, "")}
        options={options}
        value={id}
        onChange={(v) => write(v, {})}
      />
      {schema?.params.map((p) => {
        const label = dt(`target.plan.param.${p.key}`, undefined, p.key);
        const cur = params[p.key];
        if (p.kind === "select") {
          const opts = (p.options ?? []).map((o) => ({ value: o, label: dt(`target.plan.param.${p.key}.${o}`, undefined, o) }));
          return (
            <SelectField
              key={p.key}
              label={label}
              options={opts}
              value={typeof cur === "string" ? cur : typeof p.default === "string" ? p.default : (opts[0]?.value ?? "")}
              onChange={(v) => write(id, { ...params, [p.key]: v })}
            />
          );
        }
        return (
          <NumberField
            key={p.key}
            label={label}
            value={typeof cur === "number" ? cur : typeof p.default === "number" ? p.default : Number.NaN}
            placeholder={t("shell.schema.serverDefault")}
            minValue={0}
            onChange={(n) => write(id, { ...params, [p.key]: Number.isNaN(n) ? undefined : n })}
          />
        );
      })}
    </div>
  );
}

/** T-33 (advanced): Strength mode (manual total or derived from the frame) and ability duration. */
export function StrengthModeControl({ toggle }: { toggle: ToggleSchema }) {
  const dt = useDynamicT();
  const t = useT();
  const mode = useAppStore((s) => s.doc.scenario.toggles.strength_mode ?? "manual");
  const duration = useAppStore((s) => s.doc.scenario.toggles.ability_duration ?? 1);
  const setToggle = useAppStore((s) => s.setToggle);
  const options = useOptions(toggle);
  return (
    <div className="flex flex-col gap-2" data-toggle={toggle.id}>
      <span className="text-xs text-fg-2" aria-hidden>
        {dt(toggle.label)}
      </span>
      <Segmented
        label={dt(toggle.label)}
        options={options}
        value={mode}
        onChange={(v) => setToggle("toggles.strength_mode", v)}
      />
      <PercentField
        label={t("target.options.abilityDuration")}
        value={duration}
        minValue={0}
        maxValue={10}
        onChange={(n) => setToggle("toggles.ability_duration", Number.isNaN(n) ? 1 : n)}
      />
      <span className="text-xs text-fg-3">{dt(toggle.help, undefined, "")}</span>
    </div>
  );
}

/**
 * The zoom-level choices of T-38 (04 D-406): `null` is the default, which is the highest level under T-02 `all_max`
 * (and `simulated`) and no zoom under `none`; then each level of `WeaponDetail.zoom` by index. The model has no
 * explicit "no zoom" while aiming (aiming off, `toggles.aiming = false`, is the way to evaluate unzoomed fire).
 */
export function zoomChoices(levels: readonly { name: string }[]): { value: string; index: number | null; name?: string }[] {
  return [{ value: "default", index: null }, ...levels.map((z, i) => ({ value: String(i), index: i, name: z.name }))];
}

/** The `toggles.zoom_level` value of a choice. */
export function zoomValue(choice: string): number | null {
  return choice === "default" ? null : Number(choice);
}

/**
 * The level index the engine uses for `zoom_level = null` (04 D-406, 00 §6.1 T-38): the highest under `all_max`,
 * none (`null`) under `none`; `undefined` under `simulated`, for which the spec names no default.
 */
export function zoomDefaultLevel(mode: ConditionMode, levels: number): number | null | undefined {
  if (mode === "none" || levels === 0) return null;
  return mode === "all_max" ? levels - 1 : undefined;
}

/** T-38: aiming, and the zoom level when the weapon has zoom levels (06 §4; `WeaponDetail.zoom`). */
export function ZoomControl({ toggle, weapon }: { toggle: ToggleSchema; weapon: WeaponDetail | undefined }) {
  const dt = useDynamicT();
  const t = useT();
  const aiming = useAppStore((s) => s.doc.scenario.toggles.aiming ?? true);
  const zoom = useAppStore((s) => s.doc.scenario.toggles.zoom_level ?? null);
  const mode = useAppStore((s) => s.doc.scenario.conditions.mode);
  const setToggle = useAppStore((s) => s.setToggle);
  const levels = weapon?.zoom ?? [];
  const dflt = zoomDefaultLevel(mode, levels.length);
  const defaultLabel =
    dflt === undefined
      ? t("target.options.zoomLevel.defaultMode")
      : dflt === null
        ? t("target.options.zoomLevel.defaultNone")
        : t("target.options.zoomLevel.default", { level: levels[dflt]?.name ?? String(dflt + 1) });
  return (
    <div className="flex flex-col gap-2" data-toggle={toggle.id}>
      <Toggle label={t("target.options.aiming")} isSelected={aiming} onChange={(v) => setToggle("toggles.aiming", v)} />
      {levels.length > 0 && (
        <SelectField
          label={t("target.options.zoomLevel")}
          description={t("target.options.zoomLevel.help")}
          options={zoomChoices(levels).map((c) => ({ value: c.value, label: c.index === null ? defaultLabel : (c.name ?? c.value) }))}
          value={zoom === null ? "default" : String(zoom)}
          onChange={(v) => setToggle("toggles.zoom_level", zoomValue(v))}
        />
      )}
      <span className="text-xs text-fg-3">{dt(toggle.help, undefined, "")}</span>
    </div>
  );
}

/** T-41: the fraction of pellets that hit, per attack (multi-pellet attacks only); empty = every pellet hits. */
export function PelletHitControl({ toggle, weapon }: { toggle: ToggleSchema; weapon: WeaponDetail | undefined }) {
  const dt = useDynamicT();
  const raw = useAppStore((s) => s.doc.scenario.toggles.pellet_hit);
  const value = raw ?? [];
  const setToggle = useAppStore((s) => s.setToggle);
  const attacks = (weapon?.attacks ?? []).filter((a) => a.multishot > 1);
  if (attacks.length === 0) return null;
  const write = (slug: string, idx: number, fraction: number | null) => {
    const rest: AttackFraction[] = value.filter((f) => !(f.attack.slug === slug && f.attack.idx === idx));
    setToggle("toggles.pellet_hit", fraction === null ? rest : [...rest, { attack: { slug, idx }, fraction }]);
  };
  return (
    <fieldset className="m-0 flex flex-col gap-2 border-0 p-0" data-toggle={toggle.id}>
      <legend className="mb-1 text-xs text-fg-2">{dt(toggle.label)}</legend>
      {attacks.map((a) => {
        const cur = value.find((f) => f.attack.slug === a.key.slug && f.attack.idx === a.key.idx);
        return (
          <PercentField
            key={`${a.key.slug}-${a.key.idx}`}
            label={a.name}
            value={cur?.fraction ?? Number.NaN}
            minValue={toggle.control.min ?? 0}
            maxValue={toggle.control.max ?? 1}
            onChange={(n) => write(a.key.slug, a.key.idx, Number.isNaN(n) ? null : n)}
          />
        );
      })}
      <span className="text-xs text-fg-3">{dt(toggle.help, undefined, "")}</span>
    </fieldset>
  );
}

/** T-43: statuses kept on the target by other sources, with their stack counts. */
export function ExternalStatusesControl({ toggle }: { toggle: ToggleSchema }) {
  const dt = useDynamicT();
  const t = useT();
  const raw = useAppStore((s) => s.doc.scenario.toggles.external_statuses);
  const value = raw ?? {};
  const setToggle = useAppStore((s) => s.setToggle);
  const entries = Object.entries(value) as [StatusType, number][];
  const free = STATUS_TYPES.filter((s) => !(s in value));
  const write = (next: Partial<Record<StatusType, number>>) => setToggle("toggles.external_statuses", next);
  return (
    <fieldset className="m-0 flex flex-col gap-2 border-0 p-0" data-toggle={toggle.id}>
      <legend className="mb-1 text-xs text-fg-2">{dt(toggle.label)}</legend>
      {entries.map(([s, n]) => (
        <div key={s} className="flex items-end gap-2">
          <DamageGlyph type={s} size={16} decorative className="mb-2" />
          <NumberField
            className="flex-1"
            label={t("target.options.externalStacks", { type: t(`damage.${s}.label`) })}
            value={n}
            minValue={toggle.control.min ?? 1}
            maxValue={toggle.control.max ?? 10}
            step={1}
            onChange={(x) => !Number.isNaN(x) && write({ ...value, [s]: Math.round(x) })}
          />
          <IconButton
            icon="close"
            label={t("target.options.externalRemove", { type: t(`damage.${s}.label`) })}
            onPress={() => {
              const next = { ...value };
              delete next[s];
              write(next);
            }}
          />
        </div>
      ))}
      {free.length > 0 && (
        <SelectField
          label={t("target.options.externalAdd")}
          options={[{ value: "", label: t("target.options.externalAdd.choose") }, ...free.map((s) => ({ value: s, label: t(`damage.${s}.label`) }))]}
          value=""
          onChange={(v) => v !== "" && write({ ...value, [v]: toggle.control.min ?? 1 })}
        />
      )}
      <span className="text-xs text-fg-3">{dt(toggle.help, undefined, "")}</span>
    </fieldset>
  );
}

/** A `select` whose default is null (00 §6.1 T-34): a switch, and the choice while on. */
export function OptionalSelectControl({ toggle }: { toggle: ToggleSchema }) {
  const dt = useDynamicT();
  const value = useAppStore((s) => getPath(s.doc, toggle.field));
  const setToggle = useAppStore((s) => s.setToggle);
  const options = useOptions(toggle);
  const on = typeof value === "string";
  const label = dt(toggle.label);
  return (
    <div className="flex flex-col gap-1" data-toggle={toggle.id}>
      <Toggle label={label} isSelected={on} onChange={(v) => setToggle(toggle.field, v ? (options[0]?.value ?? null) : null)} />
      {on && <SelectField label={label} hideLabel options={options} value={value} onChange={(v) => setToggle(toggle.field, v)} />}
      <span className="text-xs text-fg-3">{dt(toggle.help, undefined, "")}</span>
    </div>
  );
}
