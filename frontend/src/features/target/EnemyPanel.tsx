// Enemy inputs and the scaled enemy (frontend.md §4 <EnemyPanel>, parity rows 18 and 19): level, Steel Path, Eximus
// (and its kind), mission modifier, party size for party-scaled enemies only; then the engine's view of the enemy
// from `CalcReport.enemy` (05 rules: pools, armor before and after strips, DR, innate DR, immunities, faction
// modifiers, status caps) and the unique-DR badge with its T-28 switch.
import type { EnemyDetail, EnemyPanel as EnemyPanelDto, EximusKind, MissionModifier, StatusType } from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { useServerMessage } from "../../i18n/I18nProvider";
import { DamageGlyph } from "../../design/Icon";
import { Badge, Chip, NumberField, StatRow, Toggle } from "../../design/primitives";
import { useAppStore, type StoreState } from "../../state/store";
import { SelectField } from "./SelectField";
import { ExplainButton, useNameResolver } from "../results/ExplainDrawer";
import { probes } from "../results/select";

const MISSIONS: readonly MissionModifier[] = ["empowered", "archon_hunt", "icebind", "bolstered_belligerents"];
const NONE = "none";

export function EnemyInputs({ detail }: { detail: EnemyDetail | undefined }) {
  const t = useT();
  const enemy = useAppStore((s) => s.doc.scenario.enemy);
  const setEnemy = useAppStore((s) => s.setEnemy);
  const edit = (...a: Parameters<StoreState["edit"]>) => useAppStore.getState().edit(...a);
  const kinds = detail?.eximus.kinds ?? [];
  const eximusAvailable = detail?.eximus.available ?? true;
  return (
    <div className="grid grid-cols-2 gap-3">
      <NumberField
        label={t("target.enemy.level")}
        value={enemy.level}
        minValue={1}
        maxValue={9999}
        step={1}
        onChange={(n) => !Number.isNaN(n) && setEnemy({ level: Math.round(n) })}
      />
      {detail?.party_scaled === true ? (
        <NumberField
          label={t("target.enemy.party")}
          description={t("target.enemy.party.help")}
          value={enemy.party}
          minValue={1}
          maxValue={4}
          step={1}
          onChange={(n) => !Number.isNaN(n) && setEnemy({ party: Math.round(n) })}
        />
      ) : (
        <div />
      )}
      <Toggle label={t("target.enemy.steelPath")} isSelected={enemy.steel_path} onChange={(v) => setEnemy({ steel_path: v })} />
      <Toggle
        label={t("target.enemy.eximus")}
        isSelected={enemy.eximus}
        isDisabled={!eximusAvailable && !enemy.eximus}
        onChange={(v) => setEnemy({ eximus: v })}
      />
      {enemy.eximus && kinds.length > 1 && (
        <SelectField
          className="col-span-2"
          label={t("target.enemy.eximusKind")}
          options={kinds.map((k) => ({ value: k, label: t(`target.enemy.eximusKind.${k}`) }))}
          value={enemy.eximus_kind ?? kinds[0] ?? "generic"}
          onChange={(v) => setEnemy({ eximus_kind: v as EximusKind })}
        />
      )}
      <SelectField
        className="col-span-2"
        label={t("target.enemy.mission")}
        options={[
          { value: NONE, label: t("target.enemy.mission.none") },
          ...MISSIONS.map((m) => ({ value: m, label: t(`target.enemy.mission.${m}`) })),
        ]}
        value={enemy.mission ?? NONE}
        onChange={(v) =>
          edit("setEnemy", (d) => {
            if (v === NONE) delete d.scenario.enemy.mission;
            else d.scenario.enemy.mission = v as MissionModifier;
          })
        }
      />
    </div>
  );
}

/** The scaled enemy from the report (05) with Explain buttons on the pool, armor and DR numbers. */
export function EnemyReadout({ panel, detail }: { panel: EnemyPanelDto | undefined; detail: EnemyDetail | undefined }) {
  const t = useT();
  const f = useFormat();
  const uniqueDr = useAppStore((s) => s.doc.scenario.toggles.unique_dr);
  const setToggle = useAppStore((s) => s.setToggle);
  const resolve = useNameResolver();
  const msg = useServerMessage(resolve);
  if (!panel) return null;
  const pool = (layer: "HP" | "SH" | "OG", label: string) =>
    panel.pools[layer] > 0 || layer === "HP" ? (
      <StatRow
        label={label}
        value={
          <span className="inline-flex items-center gap-1">
            {f.damage(panel.pools[layer])}
            <ExplainButton probe={probes.enemy(`pool.${layer}`)} label={label} scope="target" />
          </span>
        }
      />
    ) : null;
  const factionMods = Object.entries(panel.faction_mods).filter(([, v]) => v !== undefined && v !== 1) as [StatusType, number][];
  const caps = Object.entries(panel.caps ?? {}) as [StatusType, number][];
  const specialNote = panel.special_dr ?? detail?.special_dr?.note;
  return (
    <div className="flex flex-col gap-2" data-testid="enemy-readout">
      <dl className="m-0 text-sm">
        <StatRow label={t("target.enemy.readout.level")} value={f.number(panel.level, 0)} />
        {pool("HP", t("target.enemy.pool.HP"))}
        {pool("SH", t("target.enemy.pool.SH"))}
        {pool("OG", t("target.enemy.pool.OG"))}
        <StatRow
          label={t("target.enemy.armor")}
          base={panel.armor0 !== panel.armor_eff ? f.number(panel.armor0, 1) : undefined}
          value={
            <span className="inline-flex items-center gap-1">
              {f.number(panel.armor_eff, 1)}
              <ExplainButton probe={probes.enemy("armor_eff")} label={t("target.enemy.armor")} scope="target" />
            </span>
          }
        />
        <StatRow
          label={t("target.enemy.dr")}
          value={
            <span className="inline-flex items-center gap-1">
              {f.percent(panel.dr)}
              <ExplainButton probe={probes.enemy("dr")} label={t("target.enemy.dr")} scope="target" />
            </span>
          }
        />
        {(["HP", "SH", "OG"] as const)
          .filter((l) => panel.innate_dr[l] !== 0)
          .map((l) => (
            <StatRow key={l} label={t("target.enemy.innateDr", { layer: t(`target.enemy.pool.${l}`) })} value={f.percent(panel.innate_dr[l])} />
          ))}
        {panel.party > 1 && <StatRow label={t("target.enemy.party")} value={f.number(panel.party, 0)} />}
      </dl>
      {panel.immune.length > 0 && (
        <div className="flex flex-col gap-1">
          <span className="text-xs text-fg-2">{t("target.enemy.immune")}</span>
          <div className="flex flex-wrap gap-1">
            {panel.immune.map((s) => (
              <Chip key={s}>
                <DamageGlyph type={s} size={12} decorative />
                {t(`damage.${s}.label`)}
              </Chip>
            ))}
          </div>
        </div>
      )}
      {factionMods.length > 0 && (
        <div className="flex flex-col gap-1">
          <span className="text-xs text-fg-2">{t("target.enemy.factionMods")}</span>
          <div className="flex flex-wrap gap-1">
            {factionMods.map(([d, v]) => (
              <Chip key={d} stripe={`var(--dt-${d})`}>
                {t("target.enemy.factionMod", { type: t(`damage.${d}.label`), mult: f.number(v, 2) })}
              </Chip>
            ))}
          </div>
        </div>
      )}
      {caps.length > 0 && (
        <div className="flex flex-wrap gap-1">
          {caps.map(([s, n]) => (
            <Chip key={s}>{t("target.enemy.cap", { type: t(`damage.${s}.label`), n })}</Chip>
          ))}
        </div>
      )}
      {specialNote && (
        <div className="flex flex-col gap-2 rounded-md border border-warning/60 bg-surface-1 p-2" data-testid="unique-dr">
          <div className="flex items-center gap-2">
            <Badge tone="warning">{t("target.enemy.uniqueDr")}</Badge>
          </div>
          <p className="m-0 text-xs text-fg-2">{msg(specialNote)}</p>
          <p className="m-0 text-xs text-fg-3">{t("target.enemy.uniqueDr.help")}</p>
          <Toggle label={t("target.enemy.uniqueDr.switch")} isSelected={uniqueDr} onChange={(v) => setToggle("toggles.unique_dr", v)} />
        </div>
      )}
    </div>
  );
}

/** The enemy panel (frontend.md §4 <EnemyPanel>): the inputs and the scaled enemy of the report. */
export function EnemyPanel({ detail, panel }: { detail: EnemyDetail | undefined; panel: EnemyPanelDto | undefined }) {
  return (
    <div className="flex flex-col gap-3">
      <EnemyInputs detail={detail} />
      <EnemyReadout panel={panel} detail={detail} />
    </div>
  );
}
