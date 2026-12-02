// Buffs panel (frontend.md §4 <BuffsPanel>, parity row 20: Roar, Eclipse, Xata's Whisper, Toxic Lash, Nourish, flat
// crit chance, Phoenix Talons, plus every other buff of the bundle): renders `ScenarioSchema.buffs` grouped by
// `group`. A buff is on while the document holds a `BuffPick` for it; its parameters come from the schema's
// `ParamView`s. A buff with a caster choice shows it: "self" (the build's Strength, T-20) or an ally (`Caster`) with
// their own Strength for Strength-scaled buffs and Duration for Duration-scaled buffs (T-33, 04 E-4.10). T-13 Roar's
// caster is the T-37 toggle (default ally; it feeds the Helminth rule 09 E-9.32) although its values are final (not
// Strength-scaled); T-14 Eclipse, T-15 Xata's Whisper and T-16 Toxic Lash are always self-cast (00 §6.1 T-37).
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

/** An ally caster's Ability Duration (1 = 100 %). */
export function allyDuration(c: Caster | undefined): number {
  return c !== undefined && c !== "self" ? (c.ally.duration ?? 1) : 1;
}

/** Buffs that act only on the caster's own weapons, so always self-cast (00 §6.1 T-37). */
const SELF_ONLY_TOGGLES = new Set(["T-14", "T-15", "T-16"]);

/** Whether the buff offers a caster choice: T-13 Roar (T-37), an ally-cast default, or a Strength/Duration-scaled buff. */
export function hasCasterChoice(buff: BuffSchema): boolean {
  if (buff.toggle !== undefined && SELF_ONLY_TOGGLES.has(buff.toggle)) return false;
  return buff.toggle === "T-13" || buff.default_caster === "ally" || buff.strength_scaled || buff.duration_scaled;
}

/**
 * The `Caster` written for a choice: `undefined` (the schema default, omitted) when the choice is the default and an
 * ally carries no number; else `"self"` or the ally with Strength and, for Duration-scaled buffs, Duration.
 */
export function casterValue(buff: BuffSchema, kind: "self" | "ally", prev: Caster | undefined): Caster | undefined {
  if (kind === "self") return buff.default_caster === "self" ? undefined : "self";
  if (!buff.strength_scaled && !buff.duration_scaled && buff.default_caster === "ally") return undefined;
  return {
    ally: {
      strength: allyStrength(prev),
      ...(buff.duration_scaled ? { duration: allyDuration(prev) } : {}),
    },
  };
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
  const choice = hasCasterChoice(buff);
  const params = pick?.params ?? {};
  const prev = pick?.caster;
  const writeAlly = (patch: { strength?: number; duration?: number }) =>
    setBuffCaster(buff.key, {
      ally: {
        strength: patch.strength ?? allyStrength(prev),
        ...(buff.duration_scaled ? { duration: patch.duration ?? allyDuration(prev) } : {}),
      },
    });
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
      {on && (buff.params.length > 0 || choice) && (
        <div className="ml-11 flex flex-col gap-2">
          {buff.params.map((p) => (
            <ParamControl
              key={p.key}
              p={p}
              value={params[p.key]}
              onChange={(v) => setBuff(buff.key, { ...(pick?.caster !== undefined ? { caster: pick?.caster } : {}), params: { ...params, [p.key]: v } })}
            />
          ))}
          {choice && (
            <div className="flex flex-col gap-1" data-caster={caster}>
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
                onChange={(v) => setBuffCaster(buff.key, casterValue(buff, v === "self" ? "self" : "ally", prev))}
              />
              {caster === "ally" && buff.strength_scaled && (
                <PercentField
                  label={t("target.buffs.allyStrength")}
                  value={allyStrength(prev)}
                  minValue={0}
                  maxValue={10}
                  onChange={(n) => !Number.isNaN(n) && writeAlly({ strength: n })}
                />
              )}
              {caster === "ally" && buff.duration_scaled && (
                <PercentField
                  label={t("target.buffs.allyDuration")}
                  value={allyDuration(prev)}
                  minValue={0}
                  maxValue={10}
                  onChange={(n) => !Number.isNaN(n) && writeAlly({ duration: n })}
                />
              )}
              <span className="text-xs text-fg-3">
                {caster === "self"
                  ? buff.strength_scaled
                    ? t("target.buffs.caster.selfHelp")
                    : t("target.buffs.caster.selfFinalHelp")
                  : buff.strength_scaled
                    ? t("target.buffs.caster.allyHelp", { strength: Math.round(allyStrength(prev) * 100) })
                    : t("target.buffs.caster.allyFinalHelp")}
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
