// Weapon stats (frontend.md §4 <WeaponStatsPanel>, parity row 5's live modded stats; 08 §8.10): per attack, base →
// modded with the relative change, the per-type damage bars (colour + glyph + label, never colour alone), magazine,
// Incarnon magazine, reload and the further rows of `WeaponPanel.extra`; forced procs and falloff. The panel is a
// region named by its heading ("Weapon stats"), the interface T30's PAR-05 binds to (CONTRACTS.md T30-R1).
import { useId } from "react";
import type { BaseModded, StatBlock, WeaponPanel, WeaponPanelAttack } from "../../api/generated";
import { useDynamicT, useT } from "../../i18n/I18nProvider";
import { extNumber, useFormat, type ExtNumber } from "../../i18n/format";
import { DamageGlyph } from "../../design/Icon";
import { Chip, StatRow } from "../../design/primitives";
import { DAMAGE_TYPES } from "../../design/damageTypes";
import { ExplainButton } from "./ExplainDrawer";
import { probes } from "./select";
import type { MessageId } from "../../i18n/messages";

type StatKey = "cc" | "cd" | "sc" | "multishot" | "fire_rate" | "efr" | "charge_time" | "burst_delay" | "radius" | "punch_through" | "ammo_cost";

/** Rows of the stat block: key, kind of number, probe name (engine.md §11.2). */
const ROWS: readonly { key: StatKey; kind: "percent" | "mult" | "number" | "seconds" | "metres"; probe?: string }[] = [
  { key: "cc", kind: "percent", probe: "cc" },
  { key: "cd", kind: "mult", probe: "cd" },
  { key: "sc", kind: "percent", probe: "sc" },
  { key: "multishot", kind: "number", probe: "ms" },
  { key: "fire_rate", kind: "number", probe: "fr" },
  { key: "efr", kind: "number", probe: "efr" },
  { key: "charge_time", kind: "seconds" },
  { key: "burst_delay", kind: "seconds" },
  { key: "radius", kind: "metres" },
  { key: "punch_through", kind: "metres" },
  { key: "ammo_cost", kind: "number" },
];

/** Relative change modded / base − 1 (null when not meaningful). */
export function change(base: ExtNumber | undefined, modded: ExtNumber | undefined): number | null {
  if (base === undefined || modded === undefined) return null;
  const b = extNumber(base);
  const m = extNumber(modded);
  if (!Number.isFinite(b) || !Number.isFinite(m) || b === 0 || b === m) return null;
  return m / b - 1;
}

function useStatFormat() {
  const t = useT();
  const f = useFormat();
  return (kind: (typeof ROWS)[number]["kind"], x: ExtNumber | undefined): string => {
    if (x === undefined) return t("results.na");
    switch (kind) {
      case "percent":
        return f.percent(extNumber(x));
      case "mult":
        return t("results.stats.mult", { x: f.number(x, 2) });
      case "seconds":
        return f.seconds(x);
      case "metres":
        return t("common.value.withUnit", { value: f.number(x, 1), unit: t("common.unit.metres") });
      case "number":
        return f.number(x, 2);
    }
  };
}

function Change({ c }: { c: number | null }) {
  const f = useFormat();
  if (c === null) return null;
  return <span className={c > 0 ? "text-xs text-success" : "text-xs text-danger"}>{f.deltaPercent(c)}</span>;
}

function TypeBars({ perType }: { perType: WeaponPanelAttack["per_type"] }) {
  const t = useT();
  const f = useFormat();
  const rows = DAMAGE_TYPES.filter((d) => (perType[d] ?? 0) > 0).map((d) => ({ d, v: perType[d] ?? 0 }));
  const max = Math.max(1e-9, ...rows.map((r) => r.v));
  if (rows.length === 0) return null;
  return (
    <ul className="m-0 flex list-none flex-col gap-1 p-0" aria-label={t("results.stats.perType")}>
      {rows.map(({ d, v }) => (
        <li key={d} className="grid grid-cols-[5.5rem_1fr_4.5rem] items-center gap-2 text-xs">
          <span className="inline-flex items-center gap-1 text-fg-2">
            <DamageGlyph type={d} size={12} decorative />
            {t(`damage.${d}.label`)}
          </span>
          <span className="h-2 rounded-full bg-surface-3" aria-hidden>
            <span className="block h-2 rounded-full" style={{ width: `${(v / max) * 100}%`, background: `var(--dt-${d})` }} />
          </span>
          <span className="num-table text-right text-fg-1">{f.number(v, 1)}</span>
        </li>
      ))}
    </ul>
  );
}

function AttackStats({ a }: { a: WeaponPanelAttack }) {
  const t = useT();
  const f = useFormat();
  const fmt = useStatFormat();
  const rows = ROWS.filter((r) => a.base[r.key as keyof StatBlock] !== undefined || a.modded[r.key as keyof StatBlock] !== undefined);
  return (
    <section className="flex flex-col gap-2 rounded-md border border-border bg-surface-1 p-2" aria-label={a.name} data-testid="weapon-attack">
      <div className="flex items-baseline justify-between gap-2">
        <h5 className="m-0 text-sm font-semibold text-fg-1">{a.name}</h5>
        <span className="num-table text-xs text-fg-2">{t("results.stats.total", { value: f.number(a.total, 1) })}</span>
      </div>
      <dl className="m-0 text-xs">
        {rows.map((r) => {
          const b = a.base[r.key as keyof StatBlock] as ExtNumber | undefined;
          const m = a.modded[r.key as keyof StatBlock] as ExtNumber | undefined;
          const label = t(`results.stats.${r.key}` as MessageId);
          return (
            <StatRow
              key={r.key}
              label={label}
              base={b !== undefined && b !== m ? fmt(r.kind, b) : undefined}
              value={
                <span className="inline-flex items-center gap-1">
                  {fmt(r.kind, m ?? b)}
                  {r.probe && <ExplainButton probe={probes.attack(a.key.slug, r.probe)} label={t("results.explain.statOf", { stat: label, attack: a.name })} />}
                </span>
              }
              delta={<Change c={change(b, m)} />}
            />
          );
        })}
        {a.modded.falloff && (
          <StatRow
            label={t("results.stats.falloff")}
            value={t("results.stats.falloffValue", {
              start: f.number(a.modded.falloff.start, 1),
              end: f.number(a.modded.falloff.end, 1),
              min: f.percent(a.modded.falloff.min_factor),
            })}
          />
        )}
      </dl>
      <TypeBars perType={a.per_type} />
      {a.modded.forced.length > 0 && (
        <div className="flex flex-wrap items-center gap-1 text-xs">
          <span className="text-fg-2">{t("results.stats.forced")}</span>
          {a.modded.forced.map((s) => (
            <Chip key={s}>
              <DamageGlyph type={s} size={12} decorative />
              {t(`damage.${s}.label`)}
            </Chip>
          ))}
        </div>
      )}
    </section>
  );
}

function BaseModdedRow({ label, v, kind }: { label: string; v: BaseModded; kind: "number" | "seconds" }) {
  const fmt = useStatFormat();
  return (
    <StatRow
      label={label}
      base={v.base !== v.modded ? fmt(kind, v.base) : undefined}
      value={fmt(kind, v.modded)}
      delta={<Change c={change(v.base, v.modded)} />}
    />
  );
}

export function WeaponStatsPanel({ panel }: { panel: WeaponPanel }) {
  const t = useT();
  const dt = useDynamicT();
  const f = useFormat();
  const extra = Object.entries(panel.extra);
  const titleId = useId();
  return (
    <section className="flex flex-col gap-2 rounded-lg border border-border bg-surface-2 p-3" aria-labelledby={titleId} data-testid="weapon-stats">
      <h4 id={titleId} className="m-0 text-sm font-semibold text-fg-1">
        {t("results.stats.title")}
      </h4>
      <dl className="m-0 text-xs">
        {panel.magazine && <BaseModdedRow label={t("results.stats.magazine")} v={panel.magazine} kind="number" />}
        {panel.incarnon_magazine !== undefined && (
          <StatRow label={t("results.stats.incarnonMagazine")} value={f.number(panel.incarnon_magazine, 0)} />
        )}
        {panel.reload && <BaseModdedRow label={t("results.stats.reload")} v={panel.reload} kind="seconds" />}
        {extra.map(([k, v]) => (
          <BaseModdedRow key={k} label={dt(`results.stats.extra.${k}`, undefined, k)} v={v} kind="number" />
        ))}
      </dl>
      <div className="grid grid-cols-1 gap-2 xl:grid-cols-2">
        {panel.attacks.map((a) => (
          <AttackStats key={`${a.key.slug}-${a.key.idx}`} a={a} />
        ))}
      </div>
    </section>
  );
}
