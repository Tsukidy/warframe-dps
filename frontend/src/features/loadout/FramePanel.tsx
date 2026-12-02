// The warframe part of the build (frontend.md §4 FramePanel, §6 row 13, PAR-13; 09 §2, §9, §10): collapsible (the
// state is remembered in prefs), with the optional frame identity (`Catalog.frames`: polarities, aura count, Helminth
// host), Reactor and "complete frame" switches (with the warframe capacity of the report while on, E-9.18), 8 frame
// mod slots plus exilus, the aura (two on Jade), two warframe arcanes, five archon shards (colour, bonus, Tauforged),
// the subsumed Helminth ability, and the frame's slot polarities after Forma (`WarframeDoc.polarities`).
import { Button as AriaButton, Disclosure, DisclosurePanel, Heading } from "react-aria-components";
import type { FrameSummary, Polarity } from "../../api/generated";
import { useCatalogIndex, useReport } from "./useLoadout";
import { FrameCapacityBar, PolaritySelect, afterForma, withPolarity, type PolarityMap } from "./PolarityEditor";
import { useT } from "../../i18n/I18nProvider";
import { ComboBox, ItemImage, Toggle, cx } from "../../design/primitives";
import { INTERACTIVE } from "../../design/primitives/cx";
import { Icon } from "../../design/Icon";
import { useAppStore, type SlotId } from "../../state/store";
import { selectSlot } from "../../state/selectors";
import { usePrefsStore } from "../../state/prefs";
import { AURA_SLOTS, FRAME_ARCANE_SLOTS, FRAME_GEN_SLOTS, FRAME_GRID_SLOTS, SHARD_SLOTS } from "./model";
import { ModGrid } from "./ModGrid";
import { SingleSlot } from "./SingleSlot";
import { SelectField } from "./ItemParamEditor";

export const FRAME_PANEL_ID = "loadout.frame";
const NO_FRAME = 0;

/** Innate polarity of a warframe slot from the frame identity (general slots, exilus, aura); undefined = unknown. */
export function frameInnatePolarity(frame: FrameSummary | undefined, slot: SlotId): Polarity | null | undefined {
  if (!frame) return undefined;
  if (slot === "fexilus") return frame.exilus_polarity ?? null;
  const g = (FRAME_GEN_SLOTS as readonly string[]).indexOf(slot);
  if (g >= 0) return frame.polarities[g] ?? null;
  const a = (AURA_SLOTS as readonly string[]).indexOf(slot);
  if (a >= 0) return frame.aura_polarities[a] ?? null;
  return undefined;
}

/** A warframe slot's polarity: after Forma (`WarframeDoc.polarities`, M-8) first, else the frame's innate one. */
export function framePolarity(
  frame: FrameSummary | undefined,
  slot: SlotId,
  polarities?: PolarityMap,
): Polarity | null | undefined {
  return afterForma(polarities, slot, frameInnatePolarity(frame, slot));
}

/** Sets the frame slot polarities after Forma (`build.warframe.polarities`; one undo step). */
function setFramePolarities(next: PolarityMap | undefined) {
  useAppStore.getState().edit("setWarframe.polarities", (d) => {
    const wf = (d.build.warframe ??= {});
    if (next === undefined) delete wf.polarities;
    else wf.polarities = next;
    if (Object.keys(wf).length === 0) delete d.build.warframe;
  });
}

/** The warframe's slot polarities after Forma (frontend.md §4 PolarityEditor; 09 §6.1, E-9.17 warframe form). */
export function FramePolarityEditor({ frame, auras }: { frame: FrameSummary | undefined; auras: readonly SlotId[] }) {
  const t = useT();
  const polarities = useAppStore((s) => s.doc.build.warframe?.polarities);
  return (
    <section aria-label={t("loadout.frame.polarities")} className="flex flex-col gap-1" data-testid="frame-polarity-editor">
      <h4 className="m-0 text-xs font-semibold text-fg-2">{t("loadout.frame.polarities")}</h4>
      <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
        {[...FRAME_GRID_SLOTS, ...auras].map((slot) => (
          <PolaritySelect
            key={slot}
            slot={slot}
            map={polarities}
            innate={frameInnatePolarity(frame, slot)}
            onChange={(v) => setFramePolarities(withPolarity(polarities, slot, v))}
          />
        ))}
      </div>
    </section>
  );
}

/** Sets (or with `undefined` removes, so the default applies) one field of `build.warframe`. */
function setFrameField<K extends "reactor" | "frame_complete">(field: K, value: boolean | undefined) {
  useAppStore.getState().edit(`setWarframe.${field}`, (d) => {
    const wf = (d.build.warframe ??= {});
    if (value === undefined) delete wf[field];
    else wf[field] = value;
    if (Object.keys(wf).length === 0) delete d.build.warframe;
  });
}

export function FramePicker() {
  const t = useT();
  const index = useCatalogIndex();
  const frame = useAppStore((s) => s.doc.build.warframe?.frame);
  const setWarframe = useAppStore((s) => s.setWarframe);
  const frames = [...(index?.catalog.frames ?? [])].sort((a, b) => a.name.localeCompare(b.name));
  return (
    <ComboBox
      label={t("loadout.frame.picker")}
      placeholder={t("loadout.frame.none")}
      items={[
        { id: NO_FRAME, textValue: t("loadout.frame.none") },
        ...frames.map((f) => ({
          id: f.key,
          textValue: f.name,
          content: (
            <span className="flex items-center gap-2">
              <ItemImage imageKey={f.key} name={f.name} hasImage={f.image} size={20} />
              {f.name}
            </span>
          ),
        })),
      ]}
      selectedKey={frame ?? NO_FRAME}
      onSelectionChange={(k) => {
        if (k === null) return;
        const key = Number(k);
        if (key !== NO_FRAME) {
          setWarframe({ frame: key });
          return;
        }
        useAppStore.getState().edit("setWarframe", (d) => {
          if (!d.build.warframe) return;
          delete d.build.warframe.frame;
          if (Object.keys(d.build.warframe).length === 0) delete d.build.warframe;
        });
      }}
    />
  );
}

/** The Helminth ability (09 §10): a subsumable buff and, with a known frame, the ability it replaces. */
export function SubsumedSelect({ frame }: { frame: FrameSummary | undefined }) {
  const t = useT();
  const entry = useAppStore(selectSlot("subsumed"));
  const placeItem = useAppStore((s) => s.placeItem);
  const content = entry && "subsumed" in entry.content ? entry.content.subsumed : undefined;
  return (
    <div className="flex flex-col gap-2" data-testid="subsumed">
      <SingleSlot slot="subsumed" />
      {content && frame && (
        <SelectField
          label={t("loadout.helminth.replaced")}
          value={content.replaced ?? ""}
          options={[
            { id: "", label: t("loadout.helminth.replacedUnset") },
            ...frame.abilities.map((a) => ({ id: a.name, label: a.name })),
          ]}
          onChange={(v) => placeItem("subsumed", { subsumed: v ? { ...content, replaced: v } : { ability: content.ability } })}
        />
      )}
    </div>
  );
}

function FrameBody() {
  const t = useT();
  const index = useCatalogIndex();
  const wf = useAppStore((s) => s.doc.build.warframe);
  const frame = wf?.frame !== undefined ? index?.frames.get(wf.frame) : undefined;
  const auras = frame && frame.aura_slots >= 2 ? AURA_SLOTS : AURA_SLOTS.slice(0, 1);
  const complete = wf?.frame_complete ?? false;
  const report = useReport();
  return (
    <div className="flex flex-col gap-3 pt-2" data-testid="frame-body">
      <FramePicker />
      <div className="flex flex-wrap gap-x-4 gap-y-1">
        <Toggle label={t("loadout.frame.reactor")} isSelected={wf?.reactor ?? true} onChange={(on) => setFrameField("reactor", on ? undefined : false)} />
        <Toggle
          label={t("loadout.frame.complete")}
          isSelected={complete}
          onChange={(on) => setFrameField("frame_complete", on ? true : undefined)}
        />
      </div>
      {complete && <FrameCapacityBar capacity={report?.capacity} />}
      <ModGrid
        label={t("loadout.frame.mods")}
        slots={FRAME_GRID_SLOTS}
        polarityOf={(s) => framePolarity(frame, s, wf?.polarities)}
        testId="frame-mod-grid"
      />
      <section aria-label={t("loadout.frame.auraSection")} className="grid grid-cols-2 gap-1.5" data-testid="aura-slots">
        {auras.map((s) => (
          <SingleSlot key={s} slot={s} polarity={framePolarity(frame, s, wf?.polarities)} />
        ))}
      </section>
      <section aria-label={t("loadout.frame.arcaneSection")} className="grid grid-cols-2 gap-1.5" data-testid="frame-arcanes">
        {FRAME_ARCANE_SLOTS.map((s) => (
          <SingleSlot key={s} slot={s} />
        ))}
      </section>
      <section aria-label={t("loadout.frame.shardSection")} className="grid grid-cols-2 gap-1.5 sm:grid-cols-3" data-testid="shard-slots">
        {SHARD_SLOTS.map((s) => (
          <SingleSlot key={s} slot={s} />
        ))}
      </section>
      <SubsumedSelect frame={frame} />
      <FramePolarityEditor frame={frame} auras={auras} />
    </div>
  );
}

export function FramePanel() {
  const t = useT();
  const collapsed = usePrefsStore((s) => s.prefs.collapsed[FRAME_PANEL_ID] ?? true);
  const setPrefs = usePrefsStore((s) => s.setPrefs);
  const count = useAppStore((s) => s.doc.build.slots.filter((e) => /^(fgen|fexilus|aura|farcane|shard|subsumed)/.test(e.slot)).length);
  return (
    <Disclosure
      isExpanded={!collapsed}
      onExpandedChange={(open) =>
        setPrefs({ collapsed: { ...usePrefsStore.getState().prefs.collapsed, [FRAME_PANEL_ID]: !open } })
      }
      className="rounded-lg border border-border bg-surface-2 p-2"
      data-testid="frame-panel"
    >
      <Heading level={3} className="m-0">
        <AriaButton
          slot="trigger"
          className={cx("flex w-full items-center gap-2 rounded text-left text-sm font-semibold text-fg-1", INTERACTIVE)}
        >
          <Icon name="chevron-right" size={14} className={cx("transition-transform duration-[var(--motion)]", !collapsed && "rotate-90")} />
          <span className="flex-1">{t("loadout.frame.title")}</span>
          <span className="text-xs font-normal text-fg-2">{t("loadout.frame.count", { count })}</span>
        </AriaButton>
      </Heading>
      <DisclosurePanel>{!collapsed && <FrameBody />}</DisclosurePanel>
    </Disclosure>
  );
}
