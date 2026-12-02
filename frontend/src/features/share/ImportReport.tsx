// The report of a decode or inspiration import (frontend.md §9; server-api.md §7 `ImportReport`): migrations and other
// warnings, retired items, unmapped link fields, unit conversions and the defaults the inspiration never sets. Every
// line is a server `Message` rendered through i18n, with item keys shown by name.
import { useMemo } from "react";
import type { CodeSource, ImportReport as Report, Message } from "../../api/generated";
import { useCatalog } from "../../api/queries";
import { useServerMessage, useT, type NameResolver } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { Badge } from "../../design/primitives";

export const sourceLabel = (s: CodeSource) => `share.source.${s}` as MessageId;

/** Every line of a report, grouped (exported for tests). */
export function reportGroups(r: Report): { id: MessageId; lines: Message[] }[] {
  return [
    { id: "share.report.warnings" as MessageId, lines: r.warnings },
    { id: "share.report.retired" as MessageId, lines: r.retired_items.map((key): Message => ({ key: "import.retired_item", args: { key } })) },
    {
      id: "share.report.unmapped" as MessageId,
      lines: r.unmapped.map((u): Message => ({ key: "import.unmapped", args: { field: u.field, value: u.value } })),
    },
    { id: "share.report.converted" as MessageId, lines: r.converted },
    { id: "share.report.defaults" as MessageId, lines: r.defaults_applied },
  ].filter((g) => g.lines.length > 0);
}

function useNames(): NameResolver | undefined {
  const catalog = useCatalog().data;
  return useMemo(() => {
    if (!catalog) return undefined;
    const names = new Map<number, string>();
    for (const list of [catalog.weapons, catalog.items, catalog.enemies, catalog.frames]) for (const x of list) names.set(x.key, x.name);
    return (k: number) => names.get(k);
  }, [catalog]);
}

export function ImportReport({ report, source }: { report: Report; source?: CodeSource }) {
  const t = useT();
  const fmt = useServerMessage(useNames());
  const groups = reportGroups(report);
  return (
    <div className="flex flex-col gap-2 text-sm" data-testid="import-report">
      {source && (
        <p className="m-0 flex items-center gap-2 text-xs text-fg-2">
          {t("share.report.source")}
          <Badge tone="stat">{t(sourceLabel(source))}</Badge>
        </p>
      )}
      {groups.length === 0 ? (
        <p className="m-0 text-fg-2">{t("share.report.clean")}</p>
      ) : (
        groups.map((g) => (
          <section key={g.id} aria-label={t(g.id)}>
            <h4 className="m-0 mb-1 text-xs font-semibold text-fg-2">{t(g.id)}</h4>
            <ul className="m-0 list-disc pl-5 text-fg-1">
              {g.lines.map((m, i) => (
                <li key={i}>{fmt(m)}</li>
              ))}
            </ul>
          </section>
        ))
      )}
    </div>
  );
}
