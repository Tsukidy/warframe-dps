// Weapon variant inputs (frontend.md §4 VariantControls, §6 rows 7-9; T-24, T-25): kitgun grip and loader, zaw grip
// and link, progenitor element and value. All of them are saved in the share code (`build.variant`).
import type { DamageType, PartSummary, ProgenitorView, VariantDoc, WeaponDetail } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { NumberField, Slider } from "../../design/primitives";
import { DamageGlyph } from "../../design/Icon";
import { useAppStore } from "../../state/store";
import { SelectField } from "./ItemParamEditor";

const NONE = "";

function partOptions(parts: readonly PartSummary[] | undefined, noneLabel: string) {
  return [{ id: NONE, label: noneLabel }, ...(parts ?? []).map((p) => ({ id: String(p.key), label: p.name }))];
}

/** Kitgun grip (filtered by the chamber's class on the server) and loader (T-25). */
export function KitgunParts({ detail }: { detail: WeaponDetail }) {
  const t = useT();
  const variant = useAppStore((s) => s.doc.build.variant);
  const setVariant = useAppStore((s) => s.setVariant);
  const m = detail.modular;
  if (m?.kind !== "kitgun") return null;
  const cur = variant.kitgun;
  const write = (grip: number | undefined, loader: number | undefined) => {
    const next: VariantDoc = { ...variant };
    if (grip !== undefined && loader !== undefined) next.kitgun = { grip, loader };
    else delete next.kitgun;
    setVariant(next);
  };
  const grip = cur?.grip ?? m.grips[0]?.key;
  const loader = cur?.loader ?? m.loaders?.[0]?.key;
  return (
    <div className="grid grid-cols-2 gap-2" data-testid="kitgun-parts">
      <SelectField
        label={t("loadout.variant.grip")}
        value={cur ? String(cur.grip) : NONE}
        options={partOptions(m.grips, t("loadout.variant.choose"))}
        onChange={(v) => write(v ? Number(v) : undefined, v ? loader : undefined)}
      />
      <SelectField
        label={t("loadout.variant.loader")}
        value={cur ? String(cur.loader) : NONE}
        options={partOptions(m.loaders, t("loadout.variant.choose"))}
        onChange={(v) => write(v ? grip : undefined, v ? Number(v) : undefined)}
      />
    </div>
  );
}

/** Zaw grip and link (T-25). */
export function ZawParts({ detail }: { detail: WeaponDetail }) {
  const t = useT();
  const variant = useAppStore((s) => s.doc.build.variant);
  const setVariant = useAppStore((s) => s.setVariant);
  const m = detail.modular;
  if (m?.kind !== "zaw") return null;
  const cur = variant.zaw;
  const write = (grip: number | undefined, link: number | undefined) => {
    const next: VariantDoc = { ...variant };
    if (grip !== undefined && link !== undefined) next.zaw = { grip, link };
    else delete next.zaw;
    setVariant(next);
  };
  const grip = cur?.grip ?? m.grips[0]?.key;
  const link = cur?.link ?? m.links?.[0]?.key;
  return (
    <div className="grid grid-cols-2 gap-2" data-testid="zaw-parts">
      <SelectField
        label={t("loadout.variant.zawGrip")}
        value={cur ? String(cur.grip) : NONE}
        options={partOptions(m.grips, t("loadout.variant.choose"))}
        onChange={(v) => write(v ? Number(v) : undefined, v ? link : undefined)}
      />
      <SelectField
        label={t("loadout.variant.link")}
        value={cur ? String(cur.link) : NONE}
        options={partOptions(m.links, t("loadout.variant.choose"))}
        onChange={(v) => write(v ? grip : undefined, v ? Number(v) : undefined)}
      />
    </div>
  );
}

/**
 * Progenitor element and value (T-24, 09 E-9.70): the element list and the 25-60 % range come from the weapon detail;
 * the value is stored in tenths of a percent (`v10`), default 60 %.
 */
export function ProgenitorPicker({ view }: { view: ProgenitorView }) {
  const t = useT();
  const variant = useAppStore((s) => s.doc.build.variant);
  const setVariant = useAppStore((s) => s.setVariant);
  const cur = variant.progenitor;
  const element: DamageType = cur?.element ?? (view.elements[0] as DamageType);
  const frac = cur ? cur.v10 / 1000 : view.default;
  const write = (el: DamageType, f: number) => {
    const v10 = Math.round(Math.min(view.max, Math.max(view.min, f)) * 1000);
    setVariant({ ...variant, progenitor: { element: el, v10 } });
  };
  const pct = Math.round(frac * 1000) / 10;
  return (
    <div className="flex flex-col gap-2" data-testid="progenitor">
      <SelectField
        label={t("loadout.variant.progenitorElement")}
        value={element}
        options={view.elements.map((e) => ({ id: e, label: t(`damage.${e}.label` as MessageId) }))}
        onChange={(e) => write(e as DamageType, frac)}
      />
      <div className="flex items-center gap-1 text-xs text-fg-2">
        <DamageGlyph type={element} size={14} decorative />
        <span>{t("loadout.variant.progenitorSummary", { element: t(`damage.${element}.label` as MessageId), value: pct })}</span>
      </div>
      <div className="grid grid-cols-[1fr_7rem] items-end gap-2">
        <Slider
          label={t("loadout.variant.progenitorValue")}
          minValue={view.min * 100}
          maxValue={view.max * 100}
          step={0.1}
          value={pct}
          onChange={(v) => write(element, v / 100)}
        />
        <NumberField
          label={t("loadout.variant.progenitorPercent")}
          hideLabel
          minValue={view.min * 100}
          maxValue={view.max * 100}
          step={0.1}
          value={pct}
          unit={t("common.unit.percent")}
          onChange={(v) => !Number.isNaN(v) && write(element, v / 100)}
        />
      </div>
    </div>
  );
}

/** Every variant control the weapon has. */
export function VariantControls({ detail }: { detail: WeaponDetail }) {
  if (!detail.modular && !detail.progenitor) return null;
  return (
    <div className="flex flex-col gap-2" data-testid="variant-controls">
      <KitgunParts detail={detail} />
      <ZawParts detail={detail} />
      {detail.progenitor && <ProgenitorPicker view={detail.progenitor} />}
    </div>
  );
}
