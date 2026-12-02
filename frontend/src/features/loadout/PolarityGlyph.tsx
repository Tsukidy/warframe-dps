// A polarity mark (09 §6.1 polarities): a small drawn symbol plus its name for assistive technology. Colour is not
// the cue; each polarity has its own shape.
import type { Polarity } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import type { MessageId } from "../../i18n/messages";
import { cx } from "../../design/primitives";

export const POLARITIES: readonly Polarity[] = ["madurai", "vazarin", "naramon", "zenurik", "unairu", "penjaga", "umbra", "any"];

export function polarityLabel(p: Polarity | null | undefined): MessageId {
  return p ? (`loadout.polarity.${p}` as MessageId) : "loadout.polarity.none";
}

const PATHS: Record<Polarity, string> = {
  madurai: "M8 2 L13 14 L8 10 L3 14 Z",
  vazarin: "M3 3 H13 L8 14 Z",
  naramon: "M2 8 H14 M8 4 V12",
  zenurik: "M3 13 L8 3 L13 13 M5 9 H11",
  unairu: "M3 12 Q8 2 13 12 Z",
  penjaga: "M4 3 V13 M8 5 V13 M12 3 V13",
  umbra: "M8 2 A6 6 0 1 0 8 14 A3 6 0 1 1 8 2",
  any: "M8 2 L10 6 L14 8 L10 10 L8 14 L6 10 L2 8 L6 6 Z",
};

/** The glyph of a polarity, or an empty ring for "no polarity". Labelled unless `decorative`. */
export function PolarityGlyph({
  polarity,
  size = 14,
  decorative = false,
  className,
}: {
  polarity: Polarity | null | undefined;
  size?: number;
  decorative?: boolean;
  className?: string;
}) {
  const t = useT();
  const label = t(polarityLabel(polarity));
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      className={cx("shrink-0", className)}
      role={decorative ? undefined : "img"}
      aria-label={decorative ? undefined : label}
      aria-hidden={decorative ? true : undefined}
      focusable="false"
    >
      {polarity ? (
        <path d={PATHS[polarity]} fill="none" stroke="currentColor" strokeWidth={1.6} strokeLinejoin="round" strokeLinecap="round" />
      ) : (
        <circle cx={8} cy={8} r={5} fill="none" stroke="currentColor" strokeWidth={1.2} strokeDasharray="2 2" />
      )}
    </svg>
  );
}
