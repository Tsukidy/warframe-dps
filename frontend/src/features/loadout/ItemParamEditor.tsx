// Generic editor of an item's user parameters (frontend.md §6 row 10: Chromatic Blade and Reactive Storm element
// choice, Theorem Demulcent bonuses …) from its `ParamView`s (server-api.md §5.4). Values are stored in the slot's
// `params` in model units; the default value is not stored (an absent parameter takes it on the server).
import { Button as AriaButton, Label, ListBox, ListBoxItem, Popover, Select, SelectValue, type Key } from "react-aria-components";
import type { ParamValue, ParamView } from "../../api/generated";
import { useDynamicT, useT } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { NumberField, PercentField, Toggle, cx } from "../../design/primitives";
import { INTERACTIVE } from "../../design/primitives/cx";
import { Icon } from "../../design/Icon";
import { DAMAGE_TYPES } from "../../design/damageTypes";
import { humanize } from "./names";

export interface ItemParamEditorProps {
  params: readonly ParamView[];
  values: Readonly<Record<string, ParamValue>> | undefined;
  onChange: (key: string, value: ParamValue | undefined) => void;
}

/** Label of a choice: its i18n key, a damage type's name, or the readable value. */
export function useChoiceLabel() {
  const dt = useDynamicT();
  const t = useT();
  return (label: string | undefined, value: string) =>
    (DAMAGE_TYPES as readonly string[]).includes(value)
      ? t(`damage.${value}.label` as MessageId)
      : label
        ? dt(label, undefined, humanize(value))
        : humanize(value);
}

export function SelectField({
  label,
  value,
  options,
  onChange,
  className,
}: {
  label: string;
  value: string;
  options: readonly { id: string; label: string }[];
  onChange: (v: string) => void;
  className?: string;
}) {
  return (
    <Select
      selectedKey={value}
      onSelectionChange={(k: Key | null) => k !== null && onChange(String(k))}
      className={cx("flex flex-col gap-1", className)}
    >
      <Label className="text-xs text-fg-2">{label}</Label>
      <AriaButton
        className={cx(
          "flex h-8 items-center justify-between gap-2 rounded-md border border-border bg-surface-1 px-2 text-sm text-fg-1",
          INTERACTIVE,
        )}
      >
        <SelectValue className="truncate" />
        <Icon name="chevron-down" size={14} />
      </AriaButton>
      <Popover className="min-w-[var(--trigger-width)] rounded-md border border-border bg-surface-1 p-1 shadow-[var(--shadow-raised)]">
        <ListBox className="max-h-72 overflow-auto outline-none">
          {options.map((o) => (
            <ListBoxItem
              key={o.id}
              id={o.id}
              textValue={o.label}
              className="flex min-h-8 cursor-default items-center rounded px-2 text-sm text-fg-1 outline-none data-[focused]:bg-surface-3 data-[selected]:font-semibold"
            >
              {o.label}
            </ListBoxItem>
          ))}
        </ListBox>
      </Popover>
    </Select>
  );
}

export function ItemParamEditor({ params, values, onChange }: ItemParamEditorProps) {
  const dt = useDynamicT();
  const choice = useChoiceLabel();
  if (params.length === 0) return null;
  return (
    <div className="flex flex-col gap-2" data-testid="item-params">
      {params.map((p) => {
        const label = dt(p.label, undefined, humanize(p.key));
        const v = values?.[p.key] ?? p.default;
        const write = (x: ParamValue) => onChange(p.key, x === p.default ? undefined : x);
        switch (p.kind) {
          case "choice":
            return (
              <SelectField
                key={p.key}
                label={label}
                value={String(v)}
                options={(p.choices ?? []).map((c) => ({ id: c.value, label: choice(c.label, c.value) }))}
                onChange={write}
              />
            );
          case "percent":
            return (
              <PercentField
                key={p.key}
                label={label}
                value={Number(v)}
                minValue={p.min}
                maxValue={p.max}
                onChange={(x) => !Number.isNaN(x) && write(x)}
              />
            );
          case "number":
            return (
              <NumberField
                key={p.key}
                label={label}
                value={Number(v)}
                minValue={p.min}
                maxValue={p.max}
                onChange={(x) => !Number.isNaN(x) && write(x)}
              />
            );
          case "bool":
            return <Toggle key={p.key} label={label} isSelected={v === true} onChange={write} />;
        }
      })}
    </div>
  );
}
