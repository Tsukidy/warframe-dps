// The attacks of one view as a table (frontend.md §4 <AttackTable>, the card/table toggle): name (with the headline
// selection, as clicking a card), window, burst and sustained DPS, then the parity columns (08 E-8.22) or, on the
// layered view, the time to kill (EV T_EV, MC kill probability and median; 08 E-8.20, E-8.21, E-8.23 for groups), and
// the "Timeline" action of the cards.
import { Button as AriaButton } from "react-aria-components";
import type { ViewEv, ViewMc } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { Button, DataTable, type DataColumn } from "../../design/primitives";
import { cx, INTERACTIVE } from "../../design/primitives/cx";
import { PARITY_KEYS, useParityCell, useTtkEvText, useTtkMcText } from "./ParityColumns";

export interface AttackRow {
  id: string;
  name: string;
  ev: ViewEv;
  mc: ViewMc | undefined;
  /** Attack rows: whether the row is the headline attack, and how to make it so (groups have neither). */
  selected?: boolean;
  onSelect?: () => void;
  onTimeline: () => void;
}

export function AttackTable({ rows, label, layered }: { rows: readonly AttackRow[]; label: string; layered: boolean }) {
  const t = useT();
  const f = useFormat();
  const cell = useParityCell();
  const ttkEv = useTtkEvText();
  const ttkMc = useTtkMcText();
  const opt = (x: number | undefined) => (x === undefined ? t("results.na") : f.damage(x));
  const tail: DataColumn<AttackRow>[] = layered
    ? [
        { id: "ttkEv", header: t("results.ttk.ev"), cell: (r) => ttkEv(r.ev.ttk), numeric: true },
        { id: "ttkKill", header: t("results.ttk.mcKill"), cell: (r) => ttkMc.kill(r.mc?.ttk), numeric: true },
        { id: "ttkMedian", header: t("results.ttk.mcMedian"), cell: (r) => ttkMc.median(r.mc?.ttk), numeric: true },
      ]
    : PARITY_KEYS.map(
        (k): DataColumn<AttackRow> => ({ id: k, header: t(`results.parity.${k}`), cell: (r) => cell(r.mc?.parity, k), numeric: true }),
      );
  const columns: DataColumn<AttackRow>[] = [
    {
      id: "name",
      header: t("results.table.attack"),
      isRowHeader: true,
      cell: (r) =>
        r.onSelect ? (
          <AriaButton
            onPress={r.onSelect}
            aria-pressed={r.selected === true}
            className={cx("rounded text-left data-[hovered]:underline", r.selected && "font-semibold", INTERACTIVE)}
          >
            {r.name}
          </AriaButton>
        ) : (
          r.name
        ),
    },
    { id: "window", header: t("results.metric.window"), cell: (r) => f.damage(r.ev.dps_window), numeric: true },
    { id: "burst", header: t("results.metric.burst"), cell: (r) => opt(r.ev.dps_burst), numeric: true },
    { id: "sustained", header: t("results.metric.sustained"), cell: (r) => opt(r.ev.dps_sustained), numeric: true },
    ...tail,
    {
      id: "timeline",
      header: t("results.table.actions"),
      cell: (r) => (
        <Button size="sm" variant="ghost" onPress={r.onTimeline} aria-label={t("results.timeline.openFor", { attack: r.name })}>
          {t("results.timeline.open")}
        </Button>
      ),
    },
  ];
  return (
    <div className="overflow-x-auto" data-testid="attack-table">
      <DataTable label={label} columns={columns} rows={rows} rowKey={(r) => r.id} />
    </div>
  );
}
