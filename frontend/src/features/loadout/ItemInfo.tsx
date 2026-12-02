// Item information (frontend.md §6 row 30, PAR-30: mod, arcane and shard info): kind, rarity, polarity, drain and rank,
// set with the equipped piece count, curation status, the upstream text and the sources of the encoding. Opened from
// every tile by its info button (React Aria popover: Enter opens, Escape closes, focus returns).
import { useItemDetail } from "../../api/queries";
import type { ItemSummary } from "../../api/generated";
import { useT, useDynamicT } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { InfoPopover, Skeleton, StatusBadge } from "../../design/primitives";
import { PolarityGlyph, polarityLabel } from "./PolarityGlyph";
import { useCatalogIndex } from "./useLoadout";
import { humanize } from "./names";

export const kindLabel = (k: ItemSummary["kind"]) => `loadout.kind.${k}` as MessageId;

export function ItemInfoContent({ itemKey, setCount }: { itemKey: number; setCount?: number }) {
  const t = useT();
  const dt = useDynamicT();
  const index = useCatalogIndex();
  const detail = useItemDetail(itemKey);
  const summary = index?.items.get(itemKey);
  const d = detail.data;
  const name = d?.name ?? summary?.name ?? String(itemKey);
  const set = d?.set ?? (summary?.set !== undefined ? index?.sets.get(summary.set) : undefined);
  return (
    <div className="flex w-72 max-w-full flex-col gap-1.5 text-sm" data-testid="item-info">
      <p className="m-0 font-semibold text-fg-1">{name}</p>
      {summary && (
        <p className="m-0 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs text-fg-2">
          <span>{t(kindLabel(summary.kind))}</span>
          <span>{t(`design.rarity.${summary.rarity}` as MessageId)}</span>
          {summary.polarity && (
            <span className="inline-flex items-center gap-1">
              <PolarityGlyph polarity={summary.polarity} size={12} decorative />
              {t(polarityLabel(summary.polarity))}
            </span>
          )}
          {summary.max_rank > 0 && <span>{t("loadout.info.maxRank", { rank: summary.max_rank })}</span>}
          {summary.drain !== 0 && <span>{t("loadout.info.drain", { drain: summary.drain })}</span>}
        </p>
      )}
      {summary && <StatusBadge status={summary.status} />}
      {set && (
        <p className="m-0 text-xs text-fg-2">
          {t("loadout.info.set", { set: set.name, count: setCount ?? 0, total: set.members.length })}
        </p>
      )}
      {detail.isLoading && <Skeleton lines={2} />}
      {d?.effects.some((e) => e.target.element === "target_weakness") && (
        <p className="m-0 text-xs text-fg-2">{t("loadout.info.weakness")}</p>
      )}
      {d?.upstream_text && <p className="m-0 text-xs whitespace-pre-line text-fg-1">{d.upstream_text}</p>}
      {d && d.params.length > 0 && (
        <p className="m-0 text-xs text-fg-2">
          {t("loadout.info.params", { params: d.params.map((p) => dt(p.label, undefined, humanize(p.key))).join(", ") })}
        </p>
      )}
      {d && d.sources.length > 0 && (
        <p className="m-0 text-[11px] break-words text-fg-3">{t("loadout.info.sources", { sources: d.sources.join(" · ") })}</p>
      )}
    </div>
  );
}

/** The info button of a tile. */
export function ItemInfoButton({ itemKey, name, setCount }: { itemKey: number; name: string; setCount?: number }) {
  const t = useT();
  return (
    <InfoPopover label={t("loadout.info.label", { name })}>
      <ItemInfoContent itemKey={itemKey} setCount={setCount} />
    </InfoPopover>
  );
}
