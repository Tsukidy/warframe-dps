// The loadout pane (frontend.md §3, §4 LoadoutPane; the shell finds it through features/registry.ts): weapon picker
// and variant controls, the mod grid with exilus, stance/combo/plan for melee, arcanes, Incarnon evolutions,
// polarities and capacity, and the warframe panel. The item picker sheet and the riven editor live once per pane.
import { useMemo, useState } from "react";
import { Button as AriaButton, Disclosure, DisclosurePanel, Heading } from "react-aria-components";
import { useT } from "../../i18n/I18nProvider";
import { Card, EmptyState, Skeleton, cx } from "../../design/primitives";
import { INTERACTIVE } from "../../design/primitives/cx";
import { Icon } from "../../design/Icon";
import { useAppStore, type SlotId } from "../../state/store";
import { usePrefsStore } from "../../state/prefs";
import { WeaponPicker } from "./WeaponPicker";
import { VariantControls } from "./VariantControls";
import { ModGrid } from "./ModGrid";
import { StanceSlot } from "./StanceSlot";
import { ArcaneSlots } from "./ArcaneSlots";
import { IncarnonTrack } from "./IncarnonTrack";
import { CapacityBar, CapacityModeSelect, PolarityEditor, effectivePolarity } from "./PolarityEditor";
import { FramePanel } from "./FramePanel";
import { ModPickerSheet } from "./ModPickerSheet";
import { RivenEditor } from "./RivenEditor";
import { ToastProvider } from "./Toast";
import { LoadoutActionsContext, type LoadoutActions } from "./LoadoutContext";
import { GRID_SLOTS } from "./model";
import { useCurrentWeapon, useReport } from "./useLoadout";

const POLARITY_PANEL_ID = "loadout.polarity";

function WeaponSection() {
  const t = useT();
  const weapon = useCurrentWeapon();
  const item = useAppStore((s) => s.doc.build.weapon_item);
  const report = useReport();
  const detail = weapon.detail;
  const gridSlots = useMemo(
    () => (detail ? GRID_SLOTS.filter((s) => detail.slot_layout.slots.includes(s)) : GRID_SLOTS),
    [detail],
  );
  if (!detail) return <Skeleton lines={6} />;
  return (
    <>
      <VariantControls detail={detail} />
      <ModGrid
        label={t("loadout.grid.label", { weapon: detail.name })}
        slots={gridSlots}
        polarityOf={(s) => effectivePolarity(detail, item, s)}
        testId="mod-grid"
      />
      <CapacityBar capacity={report?.capacity} />
      <StanceSlot detail={detail} />
      <ArcaneSlots detail={detail} />
      <IncarnonTrack detail={detail} />
      <PolarityPanel />
    </>
  );
}

function PolarityPanel() {
  const t = useT();
  const weapon = useCurrentWeapon();
  const collapsed = usePrefsStore((s) => s.prefs.collapsed[POLARITY_PANEL_ID] ?? true);
  const setPrefs = usePrefsStore((s) => s.setPrefs);
  if (!weapon.detail) return null;
  return (
    <Disclosure
      isExpanded={!collapsed}
      onExpandedChange={(open) => setPrefs({ collapsed: { ...usePrefsStore.getState().prefs.collapsed, [POLARITY_PANEL_ID]: !open } })}
      className="rounded-lg border border-border bg-surface-2 p-2"
    >
      <Heading level={3} className="m-0">
        <AriaButton slot="trigger" className={cx("flex w-full items-center gap-2 rounded text-left text-sm font-semibold text-fg-1", INTERACTIVE)}>
          <Icon name="chevron-right" size={14} className={cx("transition-transform duration-[var(--motion)]", !collapsed && "rotate-90")} />
          {t("loadout.capacity.section")}
        </AriaButton>
      </Heading>
      <DisclosurePanel>
        {!collapsed && (
          <div className="flex flex-col gap-3 pt-2">
            <CapacityModeSelect />
            <PolarityEditor detail={weapon.detail} />
          </div>
        )}
      </DisclosurePanel>
    </Disclosure>
  );
}

export function LoadoutPane() {
  const t = useT();
  const [picker, setPicker] = useState<SlotId | null>(null);
  const [riven, setRiven] = useState<SlotId | null>(null);
  const weapon = useAppStore((s) => s.doc.build.weapon);
  const actions = useMemo<LoadoutActions>(() => ({ openPicker: setPicker, openRiven: setRiven }), []);
  return (
    <ToastProvider>
      <LoadoutActionsContext.Provider value={actions}>
        <div className="flex flex-col gap-3" data-testid="loadout-pane">
          <Card title={t("loadout.weapon.section")} className="flex flex-col gap-3">
            <div className="flex flex-col gap-3">
              <WeaponPicker />
              {weapon ? <WeaponSection /> : <EmptyState icon="loadout" title={t("loadout.weapon.pickFirst")} />}
            </div>
          </Card>
          <FramePanel />
        </div>
        <ModPickerSheet slot={picker} onClose={() => setPicker(null)} />
        <RivenEditor slot={riven} onClose={() => setRiven(null)} />
      </LoadoutActionsContext.Provider>
    </ToastProvider>
  );
}
