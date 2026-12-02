// Conditions control (frontend.md §4 <ConditionsControl>, parity row 23): the T-02 mode (all at maximum, the
// default; none; simulated; spec 00 §6.2) and per-effect overrides of the conditional effects the report lists
// (`CalcReport.conditions`, domain-model.md §9.4): force on, force off, a fixed stack count, or an uptime.
import type { CondOverride, ConditionMode, ConditionView, ConditionsSchema } from "../../api/generated";
import { useDynamicT, useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { Badge, Button, NumberField, PercentField, Segmented } from "../../design/primitives";
import { useAppStore, type StoreState } from "../../state/store";
import { useNameResolver } from "../results/ExplainDrawer";
import { SelectField } from "./SelectField";

export type OverrideKind = "default" | "on" | "off" | "stacks" | "uptime";

/** The kind of an override (absent = default). */
export function overrideKind(o: CondOverride | undefined): OverrideKind {
  if (o === undefined) return "default";
  if ("force" in o) return o.force ? "on" : "off";
  if ("stacks" in o) return "stacks";
  return "uptime";
}

/** The override written when the kind changes. */
export function makeOverride(kind: OverrideKind, prev: CondOverride | undefined): CondOverride | null {
  switch (kind) {
    case "default":
      return null;
    case "on":
      return { force: true };
    case "off":
      return { force: false };
    case "stacks":
      return { stacks: prev && "stacks" in prev ? prev.stacks : 1 };
    case "uptime":
      return { uptime: { u: prev && "uptime" in prev ? prev.uptime.u : 0.5 } };
  }
}

function OverrideRow({ c }: { c: ConditionView }) {
  const t = useT();
  const dt = useDynamicT();
  const f = useFormat();
  const resolve = useNameResolver();
  const override = useAppStore((s) => s.doc.scenario.conditions.overrides[c.effect]);
  const setOverride = useAppStore((s) => s.setOverride);
  const kind = overrideKind(override);
  const name = resolve(c.item) ?? c.effect;
  const kinds: OverrideKind[] = ["default", "on", "off", "stacks", "uptime"];
  return (
    <li className="flex flex-col gap-2 rounded-md border border-border bg-surface-1 p-2" data-effect={c.effect}>
      <div className="flex flex-wrap items-center gap-1.5">
        <span className="text-sm font-medium text-fg-1">{name}</span>
        {c.class.map((k) => (
          <Badge key={k} tone="stat">
            {dt(`condclass.${k}.label`, undefined, k)}
          </Badge>
        ))}
        <Badge>{t(`target.conditions.treatment.${c.treatment}`)}</Badge>
        <span className="num-table ml-auto text-xs text-fg-2">{t("target.conditions.value", { value: f.number(c.value, 3) })}</span>
      </div>
      <code className="text-[11px] break-all text-fg-3">{c.effect}</code>
      <SelectField
        label={t("target.conditions.override", { name })}
        options={kinds.map((k) => ({ value: k, label: t(`target.conditions.kind.${k}`) }))}
        value={kind}
        onChange={(v) => setOverride(c.effect, makeOverride(v as OverrideKind, override))}
      />
      {override && "stacks" in override && (
        <NumberField
          label={t("target.conditions.stacks")}
          value={override.stacks}
          minValue={0}
          maxValue={1000}
          step={1}
          onChange={(n) => !Number.isNaN(n) && setOverride(c.effect, { stacks: Math.round(n) })}
        />
      )}
      {override && "uptime" in override && (
        <PercentField
          label={t("target.conditions.uptime")}
          value={override.uptime.u}
          minValue={0}
          maxValue={1}
          onChange={(n) => !Number.isNaN(n) && setOverride(c.effect, { uptime: { ...override.uptime, u: n } })}
        />
      )}
    </li>
  );
}

export function ConditionsControl({ schema, conditions }: { schema: ConditionsSchema | undefined; conditions: readonly ConditionView[] }) {
  const t = useT();
  const dt = useDynamicT();
  const mode = useAppStore((s) => s.doc.scenario.conditions.mode);
  const overrides = useAppStore((s) => s.doc.scenario.conditions.overrides);
  const setMode = useAppStore((s) => s.setConditionsMode);
  const edit = (...a: Parameters<StoreState["edit"]>) => useAppStore.getState().edit(...a);
  const modes = schema?.modes ?? (["all_max", "none", "simulated"] as ConditionMode[]);
  const label = dt("toggle.T-02.label");
  const nOverrides = Object.keys(overrides).length;
  return (
    <div className="flex flex-col gap-3" data-testid="conditions-control">
      <div className="flex flex-col gap-1">
        <span className="text-xs text-fg-2" aria-hidden>
          {label}
        </span>
        <Segmented
          label={label}
          options={modes.map((m) => ({ value: m, label: dt(`toggle.T-02.opt.${m}`, undefined, m) }))}
          value={mode}
          onChange={(m) => setMode(m)}
        />
        <span className="text-xs text-fg-3">{dt("toggle.T-02.help", undefined, "")}</span>
      </div>
      <div className="flex items-center justify-between gap-2">
        <h4 className="m-0 text-[11px] font-semibold tracking-wide text-fg-3 uppercase">{t("target.conditions.effects")}</h4>
        {nOverrides > 0 && (
          <Button
            size="sm"
            variant="ghost"
            onPress={() =>
              edit("clearOverrides", (d) => {
                d.scenario.conditions.overrides = {};
              })
            }
          >
            {t("target.conditions.clear", { n: nOverrides })}
          </Button>
        )}
      </div>
      {conditions.length === 0 ? (
        <p className="m-0 text-sm text-fg-3">{t("target.conditions.none")}</p>
      ) : (
        <ul className="m-0 flex list-none flex-col gap-2 p-0">
          {conditions.map((c) => (
            <OverrideRow key={c.effect} c={c} />
          ))}
        </ul>
      )}
    </div>
  );
}
