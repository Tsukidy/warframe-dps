// Melee stance, combo and plan (frontend.md §4 StanceSlot + ComboSelect + MeleePlanSelect, §6 row 3, PAR-03; 07 §8.1,
// E-7.0b; T-30). The combo list is the installed stance's (labelled unique / stance / stanceless per E-7.0b); without
// a stance the default combo is shown. The combo is saved in the share code (`build.stance_combo`); the plan is
// `toggles.melee_plan` with its parameters.
import type { ComboView, HeavyPolicy, MeleePlanKind, MeleePlanSel, ThrowKind, WeaponDetail } from "../../api/generated";
import { useT, useDynamicT } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { NumberField } from "../../design/primitives";
import { useAppStore } from "../../state/store";
import { selectSlot } from "../../state/selectors";
import { useSchema } from "../../api/queries";
import { SingleSlot } from "./SingleSlot";
import { SelectField } from "./ItemParamEditor";
import { contentItemKey } from "./model";
import { humanize } from "./names";

const DEFAULT_COMBO = "neutral";

export const comboSourceLabel = (s: ComboView["source"]) => `loadout.combo.source.${s}` as MessageId;

/** The combo selector of the installed stance (E-7.0b). */
export function ComboSelect({ detail }: { detail: WeaponDetail }) {
  const t = useT();
  const stance = useAppStore(selectSlot("stance"));
  const combo = useAppStore((s) => s.doc.build.stance_combo);
  const setStanceCombo = useAppStore((s) => s.setStanceCombo);
  const stanceKey = stance ? contentItemKey(stance.content) : null;
  const view = detail.stances.find((s) => s.key === stanceKey);
  if (!view) {
    return (
      <p className="m-0 text-xs text-fg-2" data-testid="combo-default">
        {t("loadout.combo.default")}
      </p>
    );
  }
  return (
    <SelectField
      label={t("loadout.combo.label")}
      value={combo ?? DEFAULT_COMBO}
      options={view.combos.map((c) => ({ id: c.key, label: t("loadout.combo.option", { name: humanize(c.name), source: t(comboSourceLabel(c.source)) }) }))}
      onChange={(k) => setStanceCombo(k === DEFAULT_COMBO ? null : k)}
    />
  );
}

function planKind(sel: MeleePlanSel | undefined): MeleePlanKind {
  if (sel === undefined) return "auto";
  return typeof sel === "string" ? sel : (Object.keys(sel)[0] as MeleePlanKind);
}

/** The default selection of a plan kind (07 §8.1 defaults: full regen, M_cap, t_slam 1 s, charged throw). */
export function defaultPlan(kind: MeleePlanKind): MeleePlanSel {
  switch (kind) {
    case "heavy_loop":
      return { heavy_loop: { policy: "full_regen" } };
    case "build_spend":
      return { build_spend: {} };
    case "slam_loop":
      return { slam_loop: { t_slam: 1 } };
    case "heavy_slam_loop":
      return { heavy_slam_loop: { t_slam: 1 } };
    case "glaive_cycle":
      return { glaive_cycle: { throw: "charged" } };
    case "data_attack_loop":
      return { data_attack_loop: {} };
    default:
      return kind;
  }
}

/** The melee plan (T-30) and its parameters. */
export function MeleePlanSelect({ detail }: { detail: WeaponDetail }) {
  const t = useT();
  const dt = useDynamicT();
  const schema = useSchema().data;
  const sel = useAppStore((s) => s.doc.scenario.toggles.melee_plan);
  const setToggle = useAppStore((s) => s.setToggle);
  const kind = planKind(sel);
  const toggle = schema?.toggles.find((x) => x.id === "T-30");
  const optionLabel = (k: string) =>
    dt(toggle?.control.options?.find((o) => o.value === k)?.label ?? `toggle.T-30.opt.${k}`, undefined, humanize(k));
  const allowed = detail.melee?.plans.length ? detail.melee.plans : (["auto"] as MeleePlanKind[]);
  const write = (v: MeleePlanSel) => setToggle("toggles.melee_plan", v === "auto" ? undefined : v);
  const policyLabel = (p: HeavyPolicy) => t(`loadout.plan.policy.${p}` as MessageId);
  const throwLabel = (p: ThrowKind) => t(`loadout.plan.throw.${p}` as MessageId);
  return (
    <div className="flex flex-col gap-2" data-testid="melee-plan">
      <SelectField
        label={dt(toggle?.label ?? "toggle.T-30.label", undefined, t("loadout.plan.label"))}
        value={kind}
        options={allowed.map((k) => ({ id: k, label: optionLabel(k) }))}
        onChange={(k) => write(defaultPlan(k as MeleePlanKind))}
      />
      {typeof sel === "object" && "heavy_loop" in sel && (
        <>
          <SelectField
            label={t("loadout.plan.policy")}
            value={sel.heavy_loop.policy}
            options={(["full_regen", "back_to_back"] as const).map((p) => ({ id: p, label: policyLabel(p) }))}
            onChange={(p) => write({ heavy_loop: { ...sel.heavy_loop, policy: p as HeavyPolicy } })}
          />
          <NumberField
            label={t("loadout.plan.heavyCancel")}
            unit={t("common.unit.seconds")}
            minValue={0}
            step={0.01}
            value={sel.heavy_loop.heavy_cancel ?? Number.NaN}
            placeholder={t("common.off")}
            onChange={(v) => {
              const { heavy_cancel: _hc, ...rest } = sel.heavy_loop;
              write({ heavy_loop: Number.isNaN(v) ? rest : { ...rest, heavy_cancel: v } });
            }}
          />
        </>
      )}
      {typeof sel === "object" && "build_spend" in sel && (
        <NumberField
          label={t("loadout.plan.k")}
          minValue={1}
          maxValue={13}
          step={1}
          value={sel.build_spend.k ?? Number.NaN}
          placeholder={t("common.default")}
          onChange={(v) => write({ build_spend: Number.isNaN(v) ? {} : { k: v } })}
        />
      )}
      {typeof sel === "object" && ("slam_loop" in sel || "heavy_slam_loop" in sel) && (
        <NumberField
          label={t("loadout.plan.tSlam")}
          unit={t("common.unit.seconds")}
          minValue={0.1}
          step={0.1}
          value={"slam_loop" in sel ? sel.slam_loop.t_slam : sel.heavy_slam_loop.t_slam}
          onChange={(v) =>
            !Number.isNaN(v) && write("slam_loop" in sel ? { slam_loop: { t_slam: v } } : { heavy_slam_loop: { t_slam: v } })
          }
        />
      )}
      {typeof sel === "object" && "glaive_cycle" in sel && (
        <SelectField
          label={t("loadout.plan.throw")}
          value={sel.glaive_cycle.throw}
          options={(["charged", "quick"] as const).map((p) => ({ id: p, label: throwLabel(p) }))}
          onChange={(p) => write({ glaive_cycle: { throw: p as ThrowKind } })}
        />
      )}
      {typeof sel === "object" && "data_attack_loop" in sel && (
        <NumberField
          label={t("loadout.plan.tCyc")}
          unit={t("common.unit.seconds")}
          minValue={0.01}
          step={0.01}
          value={sel.data_attack_loop.t_cyc ?? Number.NaN}
          placeholder={t("common.default")}
          onChange={(v) => write({ data_attack_loop: Number.isNaN(v) ? {} : { t_cyc: v } })}
        />
      )}
    </div>
  );
}

/** Stance slot, combo and plan of a melee weapon. */
export function StanceSlot({ detail }: { detail: WeaponDetail }) {
  const t = useT();
  if (!detail.slot_layout.slots.includes("stance")) return null;
  return (
    <section className="flex flex-col gap-2" aria-label={t("loadout.stance.section")} data-testid="stance-section">
      <SingleSlot slot="stance" />
      <ComboSelect detail={detail} />
      <MeleePlanSelect detail={detail} />
    </section>
  );
}
