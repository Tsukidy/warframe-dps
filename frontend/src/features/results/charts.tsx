// The result charts (frontend.md §4, §7 "charts the inspiration lacks"), each with a table view (§11):
// - DPS over time: the EV series line and the MC p10-p90 band per bin (08 §8.1);
// - breakdown: landed DPS by damage type (08 §8.2, colour + glyph) and by source;
// - status uptime: uptime per status over the window (EV 08 §8.3 curves, else MC) and the steady stacks;
// - crit tiers: the EV window distribution and the MC histogram (08 §8.4; tiers 0-6 and 7+).
// Charts use the design tokens through CSS variables and are mouse-only decoration; the tables carry the numbers.
import {
  Area,
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  ComposedChart,
  Legend,
  Line,
  LineChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import type { DamageType, SourceDps, StatusSeries, ViewEv, ViewMc } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { useWeaponDetail } from "../../api/queries";
import { useAppStore } from "../../state/store";
import { useSourceLabel } from "./labels";
import { DamageGlyph } from "../../design/Icon";
import { DAMAGE_TYPES } from "../../design/damageTypes";
import { DataTable } from "../../design/primitives";
import { ChartTableToggle } from "./ChartTableToggle";
import { CRIT_TIERS, binTimes } from "./select";

const AXIS = { stroke: "var(--text-3)", fontSize: 11 };
const GRID = "var(--border)";
const TOOLTIP_STYLE = { background: "var(--surface-3)", border: "1px solid var(--border)", color: "var(--text-1)", fontSize: 12 };

/** The DPS-over-time rows: bin end time, EV, MC mean and band. */
export function seriesRows(ev: ViewEv, mc: ViewMc | undefined, binS: number) {
  const times = binTimes(ev.series.length, binS);
  return ev.series.map((v, i) => {
    const b = mc?.series[i];
    return { t: times[i] ?? 0, ev: v, mean: b?.mean, band: b ? ([b.p10, b.p90] as [number, number]) : undefined };
  });
}

export function DpsOverTimeChart({ ev, mc, binS }: { ev: ViewEv; mc: ViewMc | undefined; binS: number }) {
  const t = useT();
  const f = useFormat();
  const rows = seriesRows(ev, mc, binS);
  return (
    <ChartTableToggle
      id="dps-over-time"
      title={t("results.chart.dpsOverTime")}
      empty={rows.length === 0 ? t("results.chart.empty") : undefined}
      chart={() => (
        <ResponsiveContainer width="100%" height="100%" initialDimension={{ width: 480, height: 192 }}>
          <ComposedChart data={rows} accessibilityLayer={false} margin={{ top: 4, right: 8, bottom: 0, left: 0 }}>
            <CartesianGrid stroke={GRID} strokeDasharray="2 4" />
            <XAxis dataKey="t" {...AXIS} tickFormatter={(x: number) => f.number(x, 1)} />
            <YAxis {...AXIS} width={56} tickFormatter={(x: number) => f.compact(x)} />
            <Tooltip contentStyle={TOOLTIP_STYLE} formatter={(v) => (Array.isArray(v) ? v.map((x) => f.damage(Number(x))).join(" – ") : f.damage(Number(v)))} />
            {mc && <Area dataKey="band" name={t("results.chart.mcBand")} stroke="none" fill="var(--stat)" fillOpacity={0.2} isAnimationActive={false} />}
            <Line dataKey="ev" name={t("results.chart.ev")} stroke="var(--accent)" dot={false} strokeWidth={1.5} isAnimationActive={false} />
            {mc && <Line dataKey="mean" name={t("results.chart.mcMean")} stroke="var(--stat)" dot={false} strokeWidth={1} strokeDasharray="3 3" isAnimationActive={false} />}
            <Legend wrapperStyle={{ fontSize: 11 }} />
          </ComposedChart>
        </ResponsiveContainer>
      )}
      table={() => (
        <DataTable
          label={t("results.chart.dpsOverTime")}
          rows={rows}
          rowKey={(r) => String(r.t)}
          columns={[
            { id: "t", header: t("results.chart.time"), cell: (r) => f.seconds(r.t), numeric: true, isRowHeader: true },
            { id: "ev", header: t("results.chart.ev"), cell: (r) => f.damage(r.ev), numeric: true },
            { id: "mean", header: t("results.chart.mcMean"), cell: (r) => (r.mean === undefined ? t("results.na") : f.damage(r.mean)), numeric: true },
            { id: "p10", header: t("results.chart.p10"), cell: (r) => (r.band ? f.damage(r.band[0]) : t("results.na")), numeric: true },
            { id: "p90", header: t("results.chart.p90"), cell: (r) => (r.band ? f.damage(r.band[1]) : t("results.na")), numeric: true },
          ]}
        />
      )}
    />
  );
}

/** Per-type rows in spec order, nonzero only. */
export function typeRows(perType: ViewEv["per_type"]): { type: DamageType; dps: number }[] {
  return DAMAGE_TYPES.filter((d) => (perType[d] ?? 0) !== 0).map((d) => ({ type: d, dps: perType[d] ?? 0 }));
}

export function BreakdownChart({ ev, mc }: { ev: ViewEv; mc: ViewMc | undefined }) {
  const t = useT();
  const f = useFormat();
  const weaponKey = useAppStore((s) => s.doc.build.weapon);
  const sourceLabel = useSourceLabel(useWeaponDetail(weaponKey).data?.attacks);
  const types = typeRows(ev.per_type);
  const sources: SourceDps[] = mc?.breakdown.length ? mc.breakdown : ev.per_source;
  const total = types.reduce((s, r) => s + r.dps, 0);
  return (
    <ChartTableToggle
      id="breakdown"
      title={t("results.chart.breakdown")}
      empty={types.length === 0 && sources.length === 0 ? t("results.chart.empty") : undefined}
      chart={() => (
        <ResponsiveContainer width="100%" height="100%" initialDimension={{ width: 480, height: 192 }}>
          <BarChart data={types} layout="vertical" accessibilityLayer={false} margin={{ top: 4, right: 8, bottom: 0, left: 0 }}>
            <CartesianGrid stroke={GRID} strokeDasharray="2 4" horizontal={false} />
            <XAxis type="number" {...AXIS} tickFormatter={(x: number) => f.compact(x)} />
            <YAxis type="category" dataKey="type" {...AXIS} width={44} tickFormatter={(d: DamageType) => t(`damage.${d}.short`)} />
            <Tooltip contentStyle={TOOLTIP_STYLE} formatter={(v) => f.damage(Number(v))} labelFormatter={(d) => t(`damage.${d as DamageType}.label`)} />
            <Bar dataKey="dps" name={t("results.chart.dps")} isAnimationActive={false}>
              {types.map((r) => (
                <Cell key={r.type} fill={`var(--dt-${r.type})`} />
              ))}
            </Bar>
          </BarChart>
        </ResponsiveContainer>
      )}
      table={() => (
        <div className="flex flex-col gap-3">
          <DataTable
            label={t("results.chart.byType")}
            rows={types}
            rowKey={(r) => r.type}
            columns={[
              {
                id: "type",
                header: t("results.chart.type"),
                isRowHeader: true,
                cell: (r) => (
                  <span className="inline-flex items-center gap-1">
                    <DamageGlyph type={r.type} size={12} decorative />
                    {t(`damage.${r.type}.label`)}
                  </span>
                ),
              },
              { id: "dps", header: t("results.chart.dps"), cell: (r) => f.damage(r.dps), numeric: true },
              { id: "share", header: t("results.chart.share"), cell: (r) => f.percent(total > 0 ? r.dps / total : 0), numeric: true },
            ]}
          />
          <DataTable
            label={t("results.chart.bySource")}
            rows={sources}
            rowKey={(r) => r.source}
            columns={[
              { id: "source", header: t("results.chart.source"), cell: (r) => sourceLabel(r.source), isRowHeader: true },
              { id: "dps", header: t("results.chart.dps"), cell: (r) => f.damage(r.dps), numeric: true },
            ]}
          />
        </div>
      )}
    />
  );
}

export function StatusUptimeChart({ ev, mc, binS }: { ev: ViewEv; mc: ViewMc | undefined; binS: number }) {
  const t = useT();
  const f = useFormat();
  const series: StatusSeries[] = ev.uptime?.length ? ev.uptime : (mc?.uptime ?? []);
  const n = Math.max(0, ...series.map((s) => s.uptime.length));
  const times = binTimes(n, binS);
  const rows = times.map((time, i) => ({ t: time, ...Object.fromEntries(series.map((s) => [s.status, s.uptime[i] ?? 0])) }));
  return (
    <ChartTableToggle
      id="status-uptime"
      title={t("results.chart.uptime")}
      empty={series.length === 0 && ev.stacks.length === 0 ? t("results.chart.noStatus") : undefined}
      chart={() =>
        series.length === 0 ? (
          <p className="m-0 text-sm text-fg-3">{t("results.chart.uptimeSteadyOnly")}</p>
        ) : (
          <ResponsiveContainer width="100%" height="100%" initialDimension={{ width: 480, height: 192 }}>
            <LineChart data={rows} accessibilityLayer={false} margin={{ top: 4, right: 8, bottom: 0, left: 0 }}>
              <CartesianGrid stroke={GRID} strokeDasharray="2 4" />
              <XAxis dataKey="t" {...AXIS} tickFormatter={(x: number) => f.number(x, 1)} />
              <YAxis {...AXIS} width={44} domain={[0, 1]} tickFormatter={(x: number) => f.percent(x, 0)} />
              <Tooltip contentStyle={TOOLTIP_STYLE} formatter={(v) => f.percent(Number(v))} />
              {series.map((s) => (
                <Line key={s.status} dataKey={s.status} name={t(`damage.${s.status}.label`)} stroke={`var(--dt-${s.status})`} dot={false} isAnimationActive={false} />
              ))}
              <Legend wrapperStyle={{ fontSize: 11 }} />
            </LineChart>
          </ResponsiveContainer>
        )
      }
      table={() => (
        <DataTable
          label={t("results.chart.stacks")}
          rows={ev.stacks}
          rowKey={(r) => r.status}
          columns={[
            {
              id: "status",
              header: t("results.chart.status"),
              isRowHeader: true,
              cell: (r) => (
                <span className="inline-flex items-center gap-1">
                  <DamageGlyph type={r.status} size={12} decorative />
                  {t(`damage.${r.status}.label`)}
                </span>
              ),
            },
            { id: "mean", header: t("results.chart.meanStacks"), cell: (r) => f.number(r.mean, 2), numeric: true },
            { id: "any", header: t("results.chart.pAny"), cell: (r) => f.percent(r.p_any), numeric: true },
            { id: "cap", header: t("results.chart.pCap"), cell: (r) => f.percent(r.p_cap), numeric: true },
            {
              id: "uptime",
              header: t("results.chart.windowUptime"),
              cell: (r) => {
                const s = series.find((x) => x.status === r.status);
                return s && s.uptime.length > 0 ? f.percent(s.uptime.reduce((a, b) => a + b, 0) / s.uptime.length) : t("results.na");
              },
              numeric: true,
            },
          ]}
        />
      )}
    />
  );
}

export function CritTierChart({ ev, mc }: { ev: ViewEv; mc: ViewMc | undefined }) {
  const t = useT();
  const f = useFormat();
  const rows = CRIT_TIERS.map((k) => ({
    tier: k === 7 ? t("results.chart.tierPlus", { n: 7 }) : String(k),
    ev: ev.crit_tiers[k] ?? 0,
    steady: ev.crit_tiers_steady?.[k],
    mc: mc?.crit_hist[k],
  }));
  return (
    <ChartTableToggle
      id="crit-tiers"
      title={t("results.chart.critTiers")}
      chart={() => (
        <ResponsiveContainer width="100%" height="100%" initialDimension={{ width: 480, height: 192 }}>
          <BarChart data={rows} accessibilityLayer={false} margin={{ top: 4, right: 8, bottom: 0, left: 0 }}>
            <CartesianGrid stroke={GRID} strokeDasharray="2 4" vertical={false} />
            <XAxis dataKey="tier" {...AXIS} />
            <YAxis {...AXIS} width={44} tickFormatter={(x: number) => f.percent(x, 0)} />
            <Tooltip contentStyle={TOOLTIP_STYLE} formatter={(v) => f.percent(Number(v))} />
            <Bar dataKey="ev" name={t("results.chart.ev")} fill="var(--accent)" isAnimationActive={false} />
            {mc && <Bar dataKey="mc" name={t("results.chart.mc")} fill="var(--stat)" isAnimationActive={false} />}
            <Legend wrapperStyle={{ fontSize: 11 }} />
          </BarChart>
        </ResponsiveContainer>
      )}
      table={() => (
        <DataTable
          label={t("results.chart.critTiers")}
          rows={rows}
          rowKey={(r) => r.tier}
          columns={[
            { id: "tier", header: t("results.chart.tier"), cell: (r) => r.tier, isRowHeader: true },
            { id: "ev", header: t("results.chart.ev"), cell: (r) => f.percent(r.ev), numeric: true },
            { id: "steady", header: t("results.chart.steady"), cell: (r) => (r.steady === undefined ? t("results.na") : f.percent(r.steady)), numeric: true },
            { id: "mc", header: t("results.chart.mc"), cell: (r) => (r.mc === undefined ? t("results.na") : f.percent(r.mc)), numeric: true },
          ]}
        />
      )}
    />
  );
}
