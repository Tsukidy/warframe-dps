// Display labels of the engine's source ids (CLAUDE.md: every UI string goes through i18n): breakdown sources
// (`SourceDps` ids of 08 §8.2: `direct.<type>`, `dot.<status>`, `heat`, `blast`, `xh.<EffectKey>`, `duplicate`,
// `child.<slug>`, `magnetic_break`) and the extra-hit kinds of the hit timeline (`TimelineHit.extra_hits`: `xata`,
// `toxic_lash`, `toxic_lash_tick`, `flat_per_status`, or an effect key; 08 §8.9).
import type { AttackDetail } from "../../api/generated";
import { useDynamicT, useT } from "../../i18n/I18nProvider";
import { shortEffectKey, splitSource } from "./select";

/** Extra-hit kinds with a message of their own (`results.extra.<kind>`). */
const EXTRA_KINDS = ["xata", "toxic_lash", "toxic_lash_tick", "flat_per_status"] as const;
type ExtraKind = (typeof EXTRA_KINDS)[number];
const isExtraKind = (k: string): k is ExtraKind => (EXTRA_KINDS as readonly string[]).includes(k);

/** The label of a breakdown source id; `attacks` names child attacks by slug. */
export function useSourceLabel(attacks?: readonly AttackDetail[]): (id: string) => string {
  const t = useT();
  const dt = useDynamicT();
  return (id: string) => {
    const [kind, arg] = splitSource(id);
    const damage = (x: string) => dt(`damage.${x}.label`, undefined, x);
    switch (kind) {
      case "direct":
        return arg ? t("results.source.direct", { type: damage(arg) }) : t("results.source.directAll");
      case "dot":
        return arg ? t("results.source.dot", { type: damage(arg) }) : t("results.source.dotAll");
      case "heat":
        return t("results.source.heat");
      case "blast":
        return t("results.source.blast");
      case "duplicate":
        return t("results.source.duplicate");
      case "magnetic_break":
        return t("results.source.magnetic_break");
      case "xh":
        return t("results.source.xh", { effect: arg ? shortEffectKey(arg) : "" });
      case "child": {
        const name = attacks?.find((a) => a.key.slug === arg)?.name ?? arg ?? "";
        return t("results.source.child", { attack: name });
      }
      default:
        return t("results.source.other", { id });
    }
  };
}

/** The label of an extra-hit kind of the timeline. */
export function useExtraHitLabel(): (kind: string) => string {
  const t = useT();
  return (kind: string) =>
    isExtraKind(kind) ? t(`results.extra.${kind}`) : t("results.source.xh", { effect: shortEffectKey(kind) });
}
