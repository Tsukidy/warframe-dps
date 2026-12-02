// Enemy inputs and the scaled enemy (frontend.md §4 <EnemyPanel>, parity rows 18 and 19; spec 00 §6.1 T-23): level,
// Steel Path, Eximus (and its kind), mission modifier, party size, the enemy-specific options (context overguard,
// shields weapons cannot damage), and the further T-23 options (Hydroid, squad auras, shield strips, flat strip rate,
// Guardian and Prosecutor auras) under "More enemy options"; then the engine's view of the enemy from
// `CalcReport.enemy` (05 rules: pools, armor before and after strips, DR, innate DR, immunities, faction modifiers,
// status caps) and the unique-DR block with its T-28 switch.
//
// Party size (05 E-5.4, 00 §6.1 T-23): shown for party-scaled enemies and under the mission modifiers it scales
// (`empowered`, `archon_hunt`: (2 + 0.5·n_party); `icebind`: (3 + n_party) with n_party ∈ 1..6), else with the squad
// auras, whose counts it bounds (`SquadAuras.count` ≤ party − 1).
import type { ReactNode } from "react";
import type {
  CalcInput,
  DamageType,
  EnemyDetail,
  EnemyPanel as EnemyPanelDto,
  EnemySetup,
  EximusKind,
  MissionModifier,
  SquadAuras,
  StatusType,
} from "../../api/generated";
import { useT } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { useServerMessage } from "../../i18n/I18nProvider";
import { DamageGlyph } from "../../design/Icon";
import { DAMAGE_TYPES } from "../../design/damageTypes";
import { Badge, Button, Chip, IconButton, NumberField, PercentField, StatRow, Toggle } from "../../design/primitives";
import { useAppStore } from "../../state/store";
import type { Draft } from "immer";
import { SelectField } from "./SelectField";
import { ExplainButton, useNameResolver } from "../results/ExplainDrawer";
import { probes } from "../results/select";

const MISSIONS: readonly MissionModifier[] = ["empowered", "archon_hunt", "icebind", "bolstered_belligerents"];
const NONE = "none";
/** Mission modifiers whose multipliers read the party size (05 E-5.4). */
const PARTY_MISSIONS: ReadonlySet<MissionModifier> = new Set(["empowered", "archon_hunt", "icebind"]);
/** Prosecutor aura elements (05 E-5.27). */
export const PROSECUTOR_ELEMENTS: readonly DamageType[] = ["HEA", "COL", "ELE", "TOX"];
/** `ui.panels` id of "More enemy options". */
export const ENEMY_OPTIONS_PANEL = "target.enemyOptions";

/** The largest party: 6 in The Icebind, else 4 (05 E-5.4). */
export function partyMax(mission: MissionModifier | undefined): number {
  return mission === "icebind" ? 6 : 4;
}

/** Whether the party size changes this enemy's numbers: party-scaled enemies and the party missions (05 E-5.4). */
export function partyMatters(detail: Pick<EnemyDetail, "party_scaled"> | undefined, mission: MissionModifier | undefined): boolean {
  return detail?.party_scaled === true || (mission !== undefined && PARTY_MISSIONS.has(mission));
}

/** Keeps the party and the squad-aura counts in their ranges (party 1..max; count ≤ party − 1; drift ≤ count). */
export function clampSquad(e: Draft<EnemySetup>): void {
  e.party = Math.min(Math.max(1, Math.round(e.party)), partyMax(e.mission));
  for (const k of ["squad_cp", "squad_shield_disruption"] as const) {
    const a = e[k];
    if (!a) continue;
    const count = Math.min(a.count, e.party - 1);
    if (count <= 0) delete e[k];
    else e[k] = { count, coaction_drift: Math.min(a.coaction_drift, count) };
  }
}

/** Whether any option of "More enemy options" differs from its default (the section then stays open). */
export function moreOptionsSet(e: EnemySetup): boolean {
  return (
    e.armor_hydroid === true ||
    e.squad_cp !== undefined ||
    e.squad_shield_disruption !== undefined ||
    (e.shield_strips?.length ?? 0) > 0 ||
    (e.flat_strip_rate ?? 0) !== 0 ||
    e.aura_guardian === true ||
    (e.aura_prosecutor?.length ?? 0) > 0
  );
}

/** The Prosecutor aura list from per-element counts (element order, repeats for counts > 1). */
export function prosecutorList(counts: Partial<Record<DamageType, number>>): DamageType[] {
  return PROSECUTOR_ELEMENTS.flatMap((d) => Array.from({ length: Math.max(0, Math.round(counts[d] ?? 0)) }, () => d));
}

/** Whether the enemy has damage reduction that T-28 governs (00 §6.1 T-28: unique DR and every flat enemy DR). */
export function hasGovernedDr(detail: EnemyDetail | undefined, panel: EnemyPanelDto | undefined): boolean {
  const innate = (v: { OG: number; SH: number; HP: number } | undefined) => v !== undefined && (v.OG !== 0 || v.SH !== 0 || v.HP !== 0);
  return (
    panel?.special_dr !== undefined ||
    detail?.special_dr !== undefined ||
    innate(panel?.innate_dr) ||
    innate(detail?.innate_dr) ||
    (detail?.status_dr ?? 0) !== 0
  );
}

/** One undoable edit of the enemy setup. */
function editEnemy(label: string, recipe: (e: Draft<EnemySetup>) => void) {
  useAppStore.getState().edit(label, (d: Draft<CalcInput>) => recipe(d.scenario.enemy));
}

/** Sets an optional field, removing it at its default (EnemySetup: "omitted when it has its default"). */
function setOptional<K extends keyof EnemySetup>(field: K, value: EnemySetup[K] | undefined, isDefault: boolean) {
  editEnemy(`setEnemy:${String(field)}`, (e) => {
    if (value === undefined || isDefault) delete e[field];
    else e[field] = value;
  });
}

function PartyField({ detail }: { detail: EnemyDetail | undefined }) {
  const t = useT();
  const enemy = useAppStore((s) => s.doc.scenario.enemy);
  const max = partyMax(enemy.mission);
  return (
    <NumberField
      label={t("target.enemy.party")}
      description={
        detail?.party_scaled === true
          ? t("target.enemy.party.help")
          : enemy.mission !== undefined && PARTY_MISSIONS.has(enemy.mission)
            ? t("target.enemy.party.missionHelp", { max })
            : t("target.enemy.party.squadHelp")
      }
      value={enemy.party}
      minValue={1}
      maxValue={max}
      step={1}
      onChange={(n) =>
        !Number.isNaN(n) &&
        editEnemy("setEnemy:party", (e) => {
          e.party = Math.round(n);
          clampSquad(e);
        })
      }
    />
  );
}

export function EnemyInputs({ detail }: { detail: EnemyDetail | undefined }) {
  const t = useT();
  const enemy = useAppStore((s) => s.doc.scenario.enemy);
  const setEnemy = useAppStore((s) => s.setEnemy);
  const kinds = detail?.eximus.kinds ?? [];
  const eximusAvailable = detail?.eximus.available ?? true;
  const flags = detail?.flags ?? [];
  const shieldImmune = flags.includes("shield_weapon_immune") || flags.includes("shield_displayed_type");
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
      {partyMatters(detail, enemy.mission) ? <PartyField detail={detail} /> : <div />}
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
          editEnemy("setEnemy:mission", (e) => {
            if (v === NONE) delete e.mission;
            else e.mission = v as MissionModifier;
            // Leaving The Icebind brings a party of 5 or 6 back to 4 (05 E-5.4).
            clampSquad(e);
          })
        }
      />
      {detail?.overguard_context !== undefined && (
        <div className="col-span-2 flex flex-col gap-1" data-testid="context-overguard">
          <Toggle
            label={t("target.enemy.contextOverguard")}
            isSelected={enemy.context_overguard === true}
            onChange={(v) => setOptional("context_overguard", v, !v)}
          />
          <span className="text-xs text-fg-3">{t("target.enemy.contextOverguard.help", { context: detail.overguard_context })}</span>
        </div>
      )}
      {shieldImmune && (
        <div className="col-span-2 flex flex-col gap-2" data-testid="shield-immune">
          <Toggle
            label={t("target.enemy.shieldRemoved")}
            isSelected={enemy.shield_removed_externally ?? true}
            onChange={(v) => setOptional("shield_removed_externally", v, v)}
          />
          <span className="-mt-1 text-xs text-fg-3">{t("target.enemy.shieldRemoved.help")}</span>
          {flags.includes("shield_displayed_type") && (
            <SelectField
              label={t("target.enemy.ptShieldType")}
              description={t("target.enemy.ptShieldType.help")}
              options={[
                { value: NONE, label: t("target.enemy.ptShieldType.none") },
                ...DAMAGE_TYPES.map((d) => ({ value: d, label: t(`damage.${d}.label`) })),
              ]}
              value={enemy.pt_shield_type ?? NONE}
              onChange={(v) => setOptional("pt_shield_type", v === NONE ? undefined : (v as DamageType), v === NONE)}
            />
          )}
        </div>
      )}
    </div>
  );
}

/** A squad aura count (count and Coaction Drift wearers), 05 E-5.10 / E-5.16. */
function SquadAuraField({ field, label, maxCount }: { field: "squad_cp" | "squad_shield_disruption"; label: string; maxCount: number }) {
  const t = useT();
  const value = useAppStore((s) => s.doc.scenario.enemy[field]);
  const cur: SquadAuras = value ?? { count: 0, coaction_drift: 0 };
  const write = (next: SquadAuras) =>
    editEnemy(`setEnemy:${field}`, (e) => {
      const count = Math.min(Math.max(0, Math.round(next.count)), maxCount);
      if (count === 0) delete e[field];
      else e[field] = { count, coaction_drift: Math.min(Math.max(0, Math.round(next.coaction_drift)), count) };
    });
  return (
    <fieldset className="m-0 grid grid-cols-2 gap-2 border-0 p-0" data-enemy-option={field}>
      <legend className="mb-1 text-xs text-fg-2">{label}</legend>
      <NumberField
        label={t("target.enemy.squad.count")}
        value={cur.count}
        minValue={0}
        maxValue={maxCount}
        step={1}
        isDisabled={maxCount === 0}
        onChange={(n) => !Number.isNaN(n) && write({ ...cur, count: n })}
      />
      <NumberField
        label={t("target.enemy.squad.drift")}
        value={cur.coaction_drift}
        minValue={0}
        maxValue={cur.count}
        step={1}
        isDisabled={cur.count === 0}
        onChange={(n) => !Number.isNaN(n) && write({ ...cur, coaction_drift: n })}
      />
    </fieldset>
  );
}

/** External ability shield strips (05 E-5.16): a list of final fractions. */
function ShieldStripsField() {
  const t = useT();
  const strips = useAppStore((s) => s.doc.scenario.enemy.shield_strips) ?? [];
  const write = (next: number[]) => setOptional("shield_strips", next, next.length === 0);
  return (
    <fieldset className="m-0 flex flex-col gap-2 border-0 p-0" data-enemy-option="shield_strips">
      <legend className="mb-1 text-xs text-fg-2">{t("target.enemy.shieldStrips")}</legend>
      {strips.map((s, i) => (
        <div key={i} className="flex items-end gap-2">
          <PercentField
            className="flex-1"
            label={t("target.enemy.shieldStrip", { n: i + 1 })}
            value={s}
            minValue={0}
            maxValue={1}
            onChange={(n) => !Number.isNaN(n) && write(strips.map((x, j) => (j === i ? n : x)))}
          />
          <IconButton
            icon="close"
            label={t("target.enemy.shieldStrip.remove", { n: i + 1 })}
            onPress={() => write(strips.filter((_, j) => j !== i))}
          />
        </div>
      ))}
      <Button size="sm" variant="secondary" className="self-start" onPress={() => write([...strips, 0.5])}>
        {t("target.enemy.shieldStrip.add")}
      </Button>
      <span className="text-xs text-fg-3">{t("target.enemy.shieldStrips.help")}</span>
    </fieldset>
  );
}

/** The further T-23 options (00 §6.1): Hydroid, squad auras, shield strips, flat strip rate, enemy auras. */
export function MoreEnemyOptions({ detail }: { detail: EnemyDetail | undefined }) {
  const t = useT();
  const enemy = useAppStore((s) => s.doc.scenario.enemy);
  const panelOpen = useAppStore((s) => s.ui.panels[ENEMY_OPTIONS_PANEL] === true);
  const togglePanel = useAppStore((s) => s.togglePanel);
  const set = moreOptionsSet(enemy);
  const open = panelOpen || set;
  const prosecutor = enemy.aura_prosecutor ?? [];
  const counts = Object.fromEntries(PROSECUTOR_ELEMENTS.map((d) => [d, prosecutor.filter((x) => x === d).length])) as Record<DamageType, number>;
  const maxCount = Math.max(0, enemy.party - 1);
  let body: ReactNode = null;
  if (open) {
    body = (
      <div className="flex flex-col gap-3" id="enemy-more-options" data-testid="enemy-more-options">
        <Toggle
          label={t("target.enemy.hydroid")}
          isSelected={enemy.armor_hydroid === true}
          onChange={(v) => setOptional("armor_hydroid", v, !v)}
        />
        {!partyMatters(detail, enemy.mission) && <PartyField detail={detail} />}
        <SquadAuraField field="squad_cp" label={t("target.enemy.squadCp")} maxCount={maxCount} />
        <SquadAuraField field="squad_shield_disruption" label={t("target.enemy.squadSd")} maxCount={maxCount} />
        {maxCount === 0 && <span className="-mt-2 text-xs text-fg-3">{t("target.enemy.squad.solo")}</span>}
        <ShieldStripsField />
        <NumberField
          label={t("target.enemy.flatStripRate")}
          description={t("target.enemy.flatStripRate.help")}
          value={enemy.flat_strip_rate ?? 0}
          minValue={0}
          step={1}
          onChange={(n) => setOptional("flat_strip_rate", Number.isNaN(n) ? undefined : n, Number.isNaN(n) || n === 0)}
        />
        <Toggle
          label={t("target.enemy.auraGuardian")}
          isSelected={enemy.aura_guardian === true}
          onChange={(v) => setOptional("aura_guardian", v, !v)}
        />
        <fieldset className="m-0 grid grid-cols-2 gap-2 border-0 p-0" data-enemy-option="aura_prosecutor">
          <legend className="mb-1 text-xs text-fg-2">{t("target.enemy.auraProsecutor")}</legend>
          {PROSECUTOR_ELEMENTS.map((d) => (
            <NumberField
              key={d}
              label={t("target.enemy.auraProsecutor.of", { type: t(`damage.${d}.label`) })}
              value={counts[d]}
              minValue={0}
              maxValue={10}
              step={1}
              onChange={(n) => {
                if (Number.isNaN(n)) return;
                const list = prosecutorList({ ...counts, [d]: n });
                setOptional("aura_prosecutor", list, list.length === 0);
              }}
            />
          ))}
        </fieldset>
      </div>
    );
  }
  return (
    <section className="flex flex-col gap-2">
      {set ? (
        <p className="m-0 text-xs text-fg-2">{t("target.enemy.more.inUse")}</p>
      ) : (
        <Button
          size="sm"
          variant="ghost"
          className="self-start"
          aria-expanded={open}
          aria-controls={open ? "enemy-more-options" : undefined}
          onPress={() => togglePanel(ENEMY_OPTIONS_PANEL, !panelOpen)}
        >
          {open ? t("target.enemy.more.hide") : t("target.enemy.more.show")}
        </Button>
      )}
      {body}
    </section>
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
  // T-28 off ignores attenuation, M_dps, adaptation and every flat enemy DR (00 §6.1 T-28, 05 §15.5).
  const ignored = (v: string) => (uniqueDr ? v : t("target.enemy.drIgnored", { value: v }));
  const statusDr = detail?.status_dr ?? 0;
  const showT28 = hasGovernedDr(detail, panel) || !uniqueDr;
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
            <StatRow
              key={l}
              label={t("target.enemy.innateDr", { layer: t(`target.enemy.pool.${l}`) })}
              value={ignored(f.percent(panel.innate_dr[l]))}
            />
          ))}
        {statusDr !== 0 && <StatRow label={t("target.enemy.statusDr")} value={ignored(f.percent(statusDr))} />}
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
      {showT28 && (
        <div className="flex flex-col gap-2 rounded-md border border-warning/60 bg-surface-1 p-2" data-testid="unique-dr">
          {specialNote && (
            <>
              <div className="flex items-center gap-2">
                <Badge tone="warning">{t("target.enemy.uniqueDr")}</Badge>
              </div>
              <p className="m-0 text-xs text-fg-2">{msg(specialNote)}</p>
            </>
          )}
          <p className="m-0 text-xs text-fg-3">{t("target.enemy.uniqueDr.help")}</p>
          <Toggle label={t("target.enemy.uniqueDr.switch")} isSelected={uniqueDr} onChange={(v) => setToggle("toggles.unique_dr", v)} />
          {!uniqueDr && !specialNote && <p className="m-0 text-xs text-fg-3">{t("target.enemy.uniqueDr.offHere")}</p>}
        </div>
      )}
    </div>
  );
}

/** The enemy panel (frontend.md §4 <EnemyPanel>): the inputs, further options and the scaled enemy of the report. */
export function EnemyPanel({ detail, panel }: { detail: EnemyDetail | undefined; panel: EnemyPanelDto | undefined }) {
  return (
    <div className="flex flex-col gap-3">
      <EnemyInputs detail={detail} />
      <MoreEnemyOptions detail={detail} />
      <EnemyReadout panel={panel} detail={detail} />
    </div>
  );
}
