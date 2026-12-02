// A labelled single-choice dropdown (React Aria Select) for the target and results features: the same markup as the
// schema renderer's select (schema/SchemaControl.tsx), for option lists that do not come from a toggle descriptor
// (mission, Eximus kind, condition overrides, zoom levels, melee-plan parameters).
import { Button as AriaButton, Label, ListBox, ListBoxItem, Popover, Select, SelectValue, Text, type Key } from "react-aria-components";
import { Icon } from "../../design/Icon";
import { cx, INTERACTIVE } from "../../design/primitives/cx";

export interface SelectOption {
  value: string;
  label: string;
}

export interface SelectFieldProps {
  label: string;
  options: readonly SelectOption[];
  value: string;
  onChange: (value: string) => void;
  description?: string;
  hideLabel?: boolean;
  isDisabled?: boolean;
  className?: string;
}

export function SelectField({ label, options, value, onChange, description, hideLabel, isDisabled, className }: SelectFieldProps) {
  return (
    <Select
      selectedKey={value}
      onSelectionChange={(k: Key | null) => k != null && onChange(String(k))}
      isDisabled={isDisabled}
      className={cx("flex flex-col gap-1", className)}
    >
      <Label className={cx("text-xs text-fg-2", hideLabel && "sr-only")}>{label}</Label>
      <AriaButton
        className={cx(
          "flex h-8 items-center justify-between gap-2 rounded-md border border-border bg-surface-1 px-2 text-left text-sm text-fg-1 data-[disabled]:text-fg-3",
          INTERACTIVE,
        )}
      >
        <SelectValue className="truncate" />
        <Icon name="chevron-down" size={14} />
      </AriaButton>
      {description != null && (
        <Text slot="description" className="text-xs text-fg-3">
          {description}
        </Text>
      )}
      <Popover className="min-w-[var(--trigger-width)] rounded-md border border-border bg-surface-1 shadow-[var(--shadow-raised)]">
        <ListBox className="max-h-80 overflow-auto p-1 outline-none">
          {options.map((o) => (
            <ListBoxItem
              key={o.value}
              id={o.value}
              textValue={o.label}
              className="flex min-h-8 items-center rounded px-2 text-sm text-fg-1 outline-none data-[focused]:bg-surface-3 data-[selected]:font-semibold"
            >
              {o.label}
            </ListBoxItem>
          ))}
        </ListBox>
      </Popover>
    </Select>
  );
}
