// Combine attacks dialog (frontend.md §4 <CombineAttacksDialog>, parity row 22; T-22, 08 §9): lists the weapon's
// combinable attack groups (`WeaponDetail.groups`, 08 E-8.23). `toggles.combine_groups = null` keeps the profile
// default (every family in the game profile, none in the compat profile); a list names the groups evaluated as one
// unit (`[]` = every attack is its own unit). Saved in the share code.
import type { WeaponDetail } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { Button, Dialog, Segmented, Toggle } from "../../design/primitives";
import { useAppStore } from "../../state/store";

/** The names of a group's members. */
export function groupName(weapon: WeaponDetail, members: readonly number[]): string {
  return members.map((m) => weapon.attacks[m]?.name ?? String(m)).join(" + ");
}

export function CombineAttacksDialog({
  weapon,
  isOpen,
  onOpenChange,
}: {
  weapon: WeaponDetail | undefined;
  isOpen: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const t = useT();
  const value = useAppStore((s) => s.doc.scenario.toggles.combine_groups);
  const setToggle = useAppStore((s) => s.setToggle);
  const groups = (weapon?.groups ?? []).map((g, i) => ({ ...g, index: i })).filter((g) => g.combinable);
  const custom = value !== null;
  return (
    <Dialog title={t("target.combine.title")} isOpen={isOpen} onOpenChange={onOpenChange}>
      <div className="flex flex-col gap-3" data-testid="combine-attacks">
        <p className="m-0 text-sm text-fg-2">{t("target.combine.intro")}</p>
        {groups.length === 0 || !weapon ? (
          <p className="m-0 text-sm text-fg-3">{t("target.combine.none")}</p>
        ) : (
          <>
            <Segmented
              label={t("target.combine.mode")}
              options={[
                { value: "default", label: t("target.combine.mode.default") },
                { value: "custom", label: t("target.combine.mode.custom") },
              ]}
              value={custom ? "custom" : "default"}
              onChange={(v) => setToggle("toggles.combine_groups", v === "default" ? null : [])}
            />
            <div className="flex flex-col gap-2">
              {groups.map((g) => (
                <Toggle
                  key={g.index}
                  label={groupName(weapon, g.members)}
                  isDisabled={!custom}
                  isSelected={custom && value.includes(g.index)}
                  onChange={(on) => {
                    const cur = value ?? [];
                    const next = on ? [...new Set([...cur, g.index])].sort((a, b) => a - b) : cur.filter((x) => x !== g.index);
                    setToggle("toggles.combine_groups", next);
                  }}
                />
              ))}
            </div>
          </>
        )}
        <div className="flex justify-end">
          <Button variant="primary" onPress={() => onOpenChange(false)}>
            {t("common.close")}
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
