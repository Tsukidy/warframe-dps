// The attacks of one view as a table (frontend.md §4 <AttackTable>, the card/table toggle): name, window, burst and
// sustained DPS, then the parity columns (08 E-8.22).
import type { ParityOut, ViewEv } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { DataTable, type DataColumn } from "../../design/primitives";
import { PARITY_KEYS, useParityCell } from "./ParityColumns";

export interface AttackRow {
  id: string;
  name: string;
  ev: ViewEv;
  parity: ParityOut | undefined;
}

export function AttackTable({ rows, label }: { rows: readonly AttackRow[]; label: string }) {
  const t = useT();
  const f = useFormat();
  const cell = useParityCell();
  const opt = (x: number | undefined) => (x === undefined ? t("results.na") : f.damage(x));
  const columns: DataColumn<AttackRow>[] = [
    { id: "name", header: t("results.table.attack"), cell: (r) => r.name, isRowHeader: true },
    { id: "window", header: t("results.metric.window"), cell: (r) => f.damage(r.ev.dps_window), numeric: true },
    { id: "burst", header: t("results.metric.burst"), cell: (r) => opt(r.ev.dps_burst), numeric: true },
    { id: "sustained", header: t("results.metric.sustained"), cell: (r) => opt(r.ev.dps_sustained), numeric: true },
    ...PARITY_KEYS.map(
      (k): DataColumn<AttackRow> => ({ id: k, header: t(`results.parity.${k}`), cell: (r) => cell(r.parity, k), numeric: true }),
    ),
  ];
  return (
    <div className="overflow-x-auto" data-testid="attack-table">
      <DataTable label={label} columns={columns} rows={rows} rowKey={(r) => r.id} />
    </div>
  );
}
