// Buffs panel (frontend.md §4 <BuffsPanel>, parity row 20: Roar, Eclipse, Xata's Whisper, Toxic Lash, Nourish, flat
// crit chance, Phoenix Talons, plus every other buff of the bundle): renders `ScenarioSchema.buffs` grouped by
// `group`. A buff is on while the document holds a `BuffPick` for it; its parameters come from the schema's
// `ParamView`s. Strength-scaled buffs show their caster: "self" (the build's Strength, T-20) or an ally with their
// own Strength (T-37; `Caster`).
import type { BuffPick, BuffSchema, Caster, ParamValue, ParamView } from "../../api/generated";
import { useDynamicT, useT } from "../../i18n/I18nProvider";
import { NumberField, PercentField, Segmented, Toggle } from "../../design/primitives";
import { useAppStore } from "../../state/store";
import { SelectField } from "./SelectField";

const GROUP_ORDER = ["ability", "debuff", "squad", "companion", "focus"];

/** The parameter defaults of a buff (the pick written when it is switched on). */
export function defaultParams(params: readonly ParamView[]): Record<string, ParamValue> | undefined {
  if (params.length === 0) return undefined;
  return Object.fromEntries(params.map((p) => [p.key, p.default]));
}

/** The caster of a pick, with the schema default when the pick has none. */
export function casterOf(pick: BuffPick | undefined, buff: BuffSchema): "self" | "ally" {
  const c = pick?.caster;
  if (c === undefined) return buff.default_caster;
  return c === "self" ? "self" : "ally";
}

/** An ally caster's Strength (1 = 100 %). */
export function allyStrength(c: Caster | undefined): number {
  return c !== undefined && c !== "self" ? c.ally.strength : 1;
}

function ParamControl({ p, value, onChange }: { p: ParamView; value: ParamValue | undefined; onChange: (v: ParamValue) => void }) {
  const dt = useDynamicT();
  const label = dt(p.label, undefined, dt(`target.param.${p.key}`, undefined, p.key));
  switch (p.kind) {
    case "percent":
      return (
        <PercentField
          label={label}
          value={typeof value === "number" ? value : Number.NaN}
          minValue={p.min}
          maxValue={p.max}
          onChange={(n) => onChange(Number.isNaN(n) ? p.default : n)}
        />
      );
    case "number":
      return (
        <NumberField
          label={label}
          value={typeof value === "number" ? value : Number.NaN}
          minValue={p.min}
          maxValue={p.max}
          onChange={(n) => onChange(Number.isNaN(n) ? p.default : n)}
        />
      );
    case "bool":
      return <Toggle label={label} isSelected={value === true} onChange={onChange} />;
    case "choice":
      return (
        <SelectField
          label={label}
          options={(p.choices ?? []).map((c) => ({ value: c.value, label: dt(c.label, undefined, dt(`target.param.${p.key}.${c.value}`, undefined, c.value)) }))}
          value={typeof value === "string" ? value : String(p.default)}
          onChange={onChange}
        />
      );
  }
}

function BuffRow({ buff }: { buff: BuffSchema }) {
  const t = useT();
  const dt = useDynamicT();
  const pick = useAppStore((s) => s.doc.scenario.buffs.find((b) => b.buff === buff.key));
  const setBuff = useAppStore((s) => s.setBuff);
  const setBuffCaster = useAppStore((s) => s.setBuffCaster);
  const on = pick !== undefined;
  const help = buff.toggle ? dt(`toggle.${buff.toggle}.help`, undefined, "") : "";
  const caster = casterOf(pick, buff);
  const params = pick?.params ?? {};
  return (
    <div className="flex flex-col gap-2" data-buff={buff.key}>
      <Toggle
        label={buff.name}
        isSelected={on}
        onChange={(v) => {
          const p = defaultParams(buff.params);
          setBuff(buff.key, v ? (p ? { params: p } : {}) : null);
        }}
      />
      {help.length > 0 && <span className="-mt-1 text-xs text-fg-3">{help}</span>}
      {on && (buff.params.length > 0 || buff.strength_scaled) && (
        <div className="ml-11 flex flex-col gap-2">
          {buff.params.map((p) => (
            <ParamControl
              key={p.key}
              p={p}
              value={params[p.key]}
              onChange={(v) => setBuff(buff.key, { ...(pick?.caster !== undefined ? { caster: pick?.caster } : {}), params: { ...params, [p.key]: v } })}
            />
          ))}
          {buff.strength_scaled && (
            <div className="flex flex-col gap-1">
              <span className="text-xs text-fg-2" aria-hidden>
                {t("target.buffs.caster")}
              </span>
              <Segmented
                label={t("target.buffs.casterOf", { buff: buff.name })}
                options={[
                  { value: "self", label: t("target.buffs.caster.self") },
                  { value: "ally", label: t("target.buffs.caster.ally") },
                ]}
                value={caster}
                onChange={(v) => setBuffCaster(buff.key, v === "self" ? "self" : { ally: { strength: allyStrength(pick?.caster) } })}
              />
              {caster === "ally" && (
                <PercentField
                  label={t("target.buffs.allyStrength")}
                  value={allyStrength(pick?.caster)}
                  minValue={0}
                  maxValue={10}
                  onChange={(n) => !Number.isNaN(n) && setBuffCaster(buff.key, { ally: { strength: n } })}
                />
              )}
              <span className="text-xs text-fg-3">
                {caster === "self"
                  ? t("target.buffs.caster.selfHelp")
                  : t("target.buffs.caster.allyHelp", { strength: Math.round(allyStrength(pick?.caster) * 100) })}
              </span>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

export function BuffsPanel({ buffs }: { buffs: readonly BuffSchema[] }) {
  const dt = useDynamicT();
  const t = useT();
  const groups = new Map<string, BuffSchema[]>();
  for (const b of buffs) groups.set(b.group, [...(groups.get(b.group) ?? []), b]);
  const rank = (g: string) => (GROUP_ORDER.includes(g) ? GROUP_ORDER.indexOf(g) : GROUP_ORDER.length);
  const ordered = [...groups.entries()].sort((a, b) => rank(a[0]) - rank(b[0]));
  if (buffs.length === 0) return <p className="m-0 text-sm text-fg-3">{t("target.buffs.none")}</p>;
  return (
    <div className="flex flex-col gap-4" data-testid="buffs-panel">
      {ordered.map(([g, list]) => (
        <section key={g} className="flex flex-col gap-3">
          <h4 className="m-0 text-[11px] font-semibold tracking-wide text-fg-3 uppercase">
            {dt(`target.buffs.group.${g}`, undefined, g)}
          </h4>
          {[...list]
            .sort((a, b) => a.name.localeCompare(b.name))
            .map((b) => (
              <BuffRow key={b.key} buff={b} />
            ))}
        </section>
      ))}
    </div>
  );
}
