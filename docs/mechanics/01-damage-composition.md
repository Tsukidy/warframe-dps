Status: reviewed (spec)

# Damage-calculation spec, part 01: damage composition

This document turns an attack's listed base damage into the quantized per-type composition `ratio_q[t]` and the
two scalar buckets that sit next to it: the base-damage bucket `sum_base_dmg` (A) and the faction bucket
`sum_faction` (F). It owns stages ST-1 to ST-3, the base-damage part of ST-4 and the faction part of ST-5. It follows
[00-overview.md](00-overview.md) (notation, symbols, IDs, CD-02 and E-1 to E-3); where this document adds detail to
an overview rule it says so, and where it would change an overview decision it proposes the change in
[section 9](#9-open-questions).

Related documents: [00-overview.md](00-overview.md) (master), `02-crit-status-multishot.md` (proc weights read
`ratio_q`), `03-status-effects.md` (DoT seeds, `dot_elem`, faction twice on DoT), `04-conditional-bonuses-and-buffs.md`
(CO term, `G_F`, `G`, effect values and conditions, melee-projectile buckets), `05-enemies.md` (faction data, type
modifiers), `06-ranged-firing-model.md` (falloff Φ(d), kitgun assembly), `07-melee.md` (stance data, zaw assembly,
heavy attacks, Tennokai), `08-evaluation-and-outputs.md` (EV state distributions), `09-build-rules.md` (slots, riven
legality, Incarnon tiers, valence fusion).

Contents:

- [1. Scope and stages](#1-scope-and-stages)
- [2. Inputs](#2-inputs)
- [3. Outputs and symbols added](#3-outputs-and-symbols-added)
- [4. Rules and formulas](#4-rules-and-formulas)
- [5. Worked example](#5-worked-example)
- [6. Edge cases](#6-edge-cases)
- [7. Inspiration differences](#7-inspiration-differences)
- [8. Test vectors](#8-test-vectors)
- [9. Open questions](#9-open-questions)
- [Review notes](#review-notes)

Citation keys are those of the overview §0.2. `W:<Page>` line numbers refer to the raw copy in
`research/external/cache/wiki/` (`/` → `__`). Pages added to that cache for this document: `Chromatic_Blade`,
`Reactive_Storm`, `Comet_Rounds`, `Smite_Infusion`, `Fireball_Frenzy`, `Shock_Trooper`, `Freeze_Force`,
`Venom_Dose`, `Thermal_Transfer`, `Sentient_Incision`, `Kuva_Nukor`, `Tenet_Glaxion`, `Alchemy`,
`The_Perita_Rebellion`, `Decree`, `Summoner's_Wrath`, `Paracesis`, `Sacrificial_Pressure`, `Gale_Kick`,
`Exalted_Shadow`. The Update 45 round (2026-12-30) cites pages by section, not by line; older line numbers refer to the
page revisions of 2026-11-23. `Module:Mods/data`, `Module:Arcane/data` and `Module:Weapons/data` line numbers refer to
`research/external/cache/wiki-modules/raw/`. Every number in this document was computed with `python3` (reference
implementation of sections 4.2-4.16, kept outside the repository; the 48-cell HCET table check of TV-01-23 was run
against the rendered wiki table).

---

## 1. Scope and stages

Scope (overview §7.1, row `01-damage-composition.md`): ST-1 to ST-4 except the CO term: per-attack base damage per
pellet; exalted base scaling by Strength; kitgun and zaw base damage as delivered by `06`/`07`; progenitor bonus (value,
fusion range only as input); Incarnon flat damage (split, quantization scale, falloff exception data); damage-type
conversion mods; physical mods; Tau mods and the combined types Bind, Marrow and Rend; elemental mods; element
combination order (slots, exilus position, riven bottom-up order, innate last, HCET, non-mod and non-combining sources:
Nourish, field elements, Valence Formation, Unairu Impact, Phoenix Talons arithmetic); quantization (E-3, CD-02);
base-damage bucket membership; faction bucket (members, which bane applies to which enemy faction and sub-faction).

Not in scope: the CO term, `G_F` and `G` (`04`), proc weights (`02`), the falloff curve Φ(d) (`06`), stance data (`07`),
kitgun and zaw assembly (`06`, `07`), effect values and condition states of individual mods, arcanes and buffs (`04`;
this document gives values only for the few sources `04` does not catalogue, Table 4.10-B), build legality (`09`), the
EV time walk (`08`). Decrees and other mode-specific blessings are in scope since 2026-12-29 (overview §1.2); ticket
SPEC-19 writes their rules, which replace `04` EC-04-88, and they are not computed until then. Section 4.10.3 and the
"Not members" list of 4.8 only record their composition class.

| Stage | Owned here | Shared with |
|---|---|---|
| ST-1 Base vector | all (E-1.0 to E-1.4, E-1.13) | inputs from `06` (kitgun), `07` (zaw; stance and heavy multipliers S_j, H_j, `07` E-7.20, E-7.20b) |
| ST-2 Composition | all (E-1.6 to E-1.9, E-1.14 to E-1.16) | stance physical `S^phys_t` from `07`; Phoenix Talons value and every effect value from `04`; state distributions from `08` |
| ST-3 Quantization | all (E-1.10) | — |
| ST-4 Base scalar | the factor `B'·max(0, 1 + A)` (E-1.11) and the membership of A (E-1.5) | CO term, behaviour, `G_F` and the melee-projectile split of A (`04`) |
| ST-5 Weapon-side multipliers | the factor `(1 + F)` and its membership (E-1.12) | `G` (`04`, `06`, `07`) |

---

## 2. Inputs

| Input | Symbol | Unit | Owner | Notes |
|---|---|---|---|---|
| Attack list of the weapon; per attack the listed base damage per pellet, by type | `base_listed[t]`, B0_t | HP | data pipeline (`docs/data/`); kitgun base `06`, zaw base `07` | per pellet, per beam tick, per melee hit before the stance multiplier (`DS:wiki` §3 "`Damage` is a per-pellet map", Hek 75 × 7; `DS:wfcd` "the attack `damage` is per pellet") |
| Exalted Strength model of the weapon | `exalted_model` | enum | this document: Table 4.3-A, hand-authored (no data source describes it: `DS:wfcd` "Ability-strength scaling is not described"; `DS:wiki` has only `Class`/`Traits`) | `base_x_str` (model 1), `mult_in_A` (model 2), `peacemaker` (model 3), `none`, `out_of_scope` (section 4.3) |
| Rank of the ability that summons an exalted weapon | `exalted_rank` r | 0-3 | user input T-31, default 3 (maximum) | "Damage dealt by Exalted Weapons depends on the rank of the weapon's ability. The weapon's rank only affects mod capacity" (`W:Exalted_Weapon` §Notes) |
| Caster Ability Strength | `strength`, Str | factor | T-20; value at the caster per `04` §4.4 | for an exalted weapon, the Strength of its summoning ability, ability-specific Strength included (e.g. Precision Intensify "+90% Ability Strength for your 4th Ability", `Module:Mods/data`); Shadow Claws use Sevagoth's Strength, not the Shadow's (`W:Shadow_Claws` line 20) |
| Progenitor element and fraction | `progenitor_type` e_v, `progenitor_frac` v | DamageType, fraction | T-24 (legality and fusion range `09`) | v ∈ [0.25, 0.60] |
| Flat base damage per source | x_s | HP per pellet | value, condition and state `04`; tier choice `09` | Incarnon perks and Secondary Dauntless; 0 when the source is absent or its condition is inactive (section 4.6) |
| Behaviour fields read here | BP-03, BP-06, BP-07, BP-08, BP-09, BP-10, BP-25 | enum | `10` §2.2 | bucket of Primary Compression (4.8), reach and place of a flat source (4.6), stance on the flat (4.7), base mods locked (4.3), form of exalted model 2 (4.3), choice of the combined type (4.12) |
| Build layout | — | — | `09` | slot index 0-7 for the 8 weapon mod slots in reading order, 8 = exilus; riven stat rows in display order; weapon arcane, Incarnon perk tiers, innate weapon passive, warframe arcanes (positions of 4.10.1) |
| Active contributions (each effect's bucket here, value, condition class and state from `04`, T-02; state distribution in EV from `08`) | — | — | `04`, `08` | one record per effect: bucket, element, value, condition state (point mass, or a distribution in EV: E-1.14), `dot_scaling` |
| Stance physical bonus of the current hit | `stance_phys[t]`, S^phys_t | bonus | `07` | 0 outside stance hits |
| Phoenix Talons value | `phys_talons_frac` pt | fraction | `04` (Focus catalogue), T-19 | 0.30 at max rank |
| Melee-projectile bucket mode of the attack | `mproj_mode` | enum | `04` §3.4 | selects the form of E-1.11 |
| Chromatic Blade element (Excalibur's primary emission colour); Crucible Overflow element; Valence Formation element; Theorem Demulcent Residual element(s); Reactive Storm equipped | — | DamageType, bool | T-25 and `04` | the Reactive Storm element is derived from the target (Table 4.10-A), not chosen (overview T-25; D-101) |
| Target affiliation `faction` | f | enum | `05` (`faction`, §4.1) | F (E-1.12) |
| Target health type `damage_faction` and overguard presence on the layer being hit | — | enum, bool | `05` (`damage_faction`, §4.1, §5.2) | weakness-element map (Table 4.10-A) |

---

## 3. Outputs and symbols added

Outputs that use overview symbols (overview §2.4): `base[t]` (B'_t), `base_total` (B'), `base_ref` (B_ref),
`progenitor[t]` (V_t), `incarnon_flat[t]` (X_t), `str_base_mult` (m_str), `sum_base_dmg` (A), `sum_phys[t]` (P_t),
`sum_elem[t]` (E_t), `sum_tau` (T), `ratio[t]` (r_t), `ratio_q[t]` (q_t), `sum_faction` (F).

**Symbols added** (overview §0.3: domain-word prefixes `base_`, `elem_`, `phys_`, `comp_`, `faction_`, `exalted_`,
and the overview's own `progenitor_` and `incarnon_`):

| ID | Symbol | Unit | Meaning | Consumers |
|---|---|---|---|---|
| `exalted_model` | — | enum | Strength model of the weapon (Table 4.3-A) | data pipeline, UI |
| `exalted_rank` | r | 0-3 | rank of the summoning ability (default 3) | `04` (value tables that depend on it) |
| `exalted_rank_frac` | R_r | factor | `s_r / s_3` for model 1 (Table 4.3-A), 1 otherwise | — |
| `base_weapon[t]`, `base_weapon_total` | Bw_t, Bw | HP | `B0_t·m_str` after base conversions (E-1.13); the part of B' that follows the weapon's own falloff | `06` (falloff), `07` (heavy) |
| `progenitor_total` | V_tot | HP | `Σ_t V_t = v·Σ_t B0_t` | `06` (progenitor falloff) |
| `incarnon_flat_total` | X | HP | the flat base damage of this attack, summed over its sources (equals the overview's scalar `incarnon_flat`) | `04` (CO), `06` (falloff exception), `07` (stance and heavy exception) |
| `base_flat_after` | X_a | HP | flat damage that enters after the bucket A (BP-08 `after_damage_mods`, E-1.3) | E-1.11, `04` (E-11) |
| `phys_talons_frac` | pt | fraction | Phoenix Talons value (value `04`, T-19) | — |
| `phys_talons_w[t]` | ω_t | HP | Phoenix Talons weight of physical type t (E-1.7) | tests |
| `phys_talons[t]` | PT_t | dimensionless | Phoenix Talons share added to physical type t (E-1.7) | UI |
| `phys_mod_order` | O_phys | list of IPS | physical types named by the active physical mods and riven rows, in combine order (E-1.16) | tests |
| `comp_tau_type` | c | BIN, MAR, REN or none | combined type of the attack (E-1.16; override BP-25) | `02`, `03`, UI |
| `elem_contrib` | — | list | every active element or Impact-like contribution: {source, pos, sub, type, value, class ∈ {combining, innate_group, noncombining}, `dot_scaling`, condition state} (section 4.10) | `03` (via `elem_dot_sum`), UI |
| `elem_seq` | seq | list of ≤ 4 PE | de-duplicated combine sequence of primary elements (E-1.8) | UI, tests |
| `elem_group[t]` | Grp_t | set of PE | primaries that form final type t (a pair, a single leftover, or empty) | `03`, UI |
| `elem_mod_sum[p]` | ê_p | bonus | Σ of every combining and innate-group contribution of primary p, combined or not (composition only) | UI, tests |
| `elem_noncomb[t]` | η_t | bonus | Σ of non-combining contributions of type t (section 4.10.3) | UI |
| `elem_dot_sum[t]` | — | bonus | Σ of the contributions of type t whose `dot_scaling` is true, all classes (E-1.15); a computation only: which sources count is `03` §9.3's rule (owner of `dot_elem`, overview §2.4) | `03` (E^dot_t), overview E-14 |
| `comp_sum_q` | Σq | dimensionless | `Σ_t q_t` | `02`, `08`, tests |
| `comp_approx` | — | bool | true when E-1.14 used its approximation | `08`, UI |
| `base_y0` | Y0 | HP | `B'·max(0, 1 + A)` and its melee-projectile forms (E-1.11): the base scalar before `04` adds CO and `G_F` | `04` (E-11) |
| `faction_group(f)` | — | enum | bane group of target faction f (Table 4.15-C) | UI |

`sum_elem[t]` (E_t) is defined here as the bonus part of r_t for elemental t: `E_t = Σ_{p ∈ Grp_t} ê_p + η_t`, so
that the overview's `r_t = B'_t/B' + E_t` holds with `B'_t` read as the summed innate base of the group (E-1.9).

---

## 4. Rules and formulas

### 4.1 Order of operations

For one attack a (and, where noted, one stance hit or one target layer), the engine computes, in this order:

1. Read B0_t (E-1.0). Kitgun and zaw parts are already assembled by `06`/`07`.
2. Exalted Strength scaling: `Bw_t = B0_t·m_str` (E-1.1, Table 4.3-A).
3. Base conversions that act on base damage (Chromatic Blade; generic `convert_base` hooks) (E-1.13).
4. Progenitor bonus V_t from the listed total (E-1.2).
5. Incarnon flat split X_t (E-1.3).
6. Base vector B'_t, B', B_ref (E-1.4).
7. Collect the active contributions of the build (T-02 state from `04`): A (E-1.5), P_t (E-1.6), pt (E-1.7), T and the
   order of the physical mods (E-1.16), element contributions (section 4.10), F (E-1.12).
8. Element combination: sequence, pairs, groups (E-1.8).
9. Composition r_t, in this order: (a) physical step (E-1.6 with P_t and S^phys_t; E-1.7 Phoenix Talons); (b) Tau step
   (E-1.16: Bind, Marrow, Rend or plain Tau); (c) E-1.9: conversions that act after physical mods (Reactive Storm),
   element groups, innate secondaries and other types, non-combining additions.
10. Quantization q_t (E-1.10), once per final type.
11. Base scalar part Y0 (E-1.11), handed to `04` for E-11.
12. Faction bucket F for the target's affiliation (E-1.12), used at ST-5 (and again by `03`, `04`).
13. Elemental DoT hand-off `elem_dot_sum` (E-1.15) for `03`.

Steps 9-10 are repeated per stance hit when `S^phys_t` differs between hits (EC-01-34), and per target layer when a
target-dependent effect is active (Reactive Storm, Sentient Incision: EC-01-38, EC-01-39). The composition (seq, Grp_t,
r_t, q_t) is a function of the discrete activity and stack state of every conditional contribution that enters steps
7-10 (a conditional physical mod can also change the combined type of E-1.16): the MC evaluator recomputes it whenever
such a state changes (it reads the state before the instance, CD-04 step 1); the EV evaluator evaluates it per state and
weights by the state probability (E-1.14, section 4.16). All arithmetic is f64 (overview U-4); sums over types are taken
in `DamageType` enumeration order.

### 4.2 Per-attack base damage per pellet

```text
E-1.0  B0_t = base_listed[t] of attack a, per pellet (per beam tick for continuous attacks, per hit for melee)
```

- Every attack of a weapon (normal, charged, alt-fire, Incarnon Form, AoE child, slam) has its own B0 and is composed
  on its own; mods apply to each attack on its own base (`F:weapon` §10.1; overview CD-12).
- Kitgun B0 is the chamber's per-grip damage vector (`Module:Modular/data` `Damage[grip]`, `F:weapon` §11). Two chambers
  are no single attack: `06` §11.1 splits Tombfinger and Sporelacer into a direct attack and a radial child (Sporelacer:
  Impact direct, Toxin explosion; Tombfinger: a Radiation explosion beside the direct hit; `W:Tombfinger`,
  `W:Sporelacer`, AC-09), and each part has its own B0, composition and scale here (EC-01-55). Zaw B0
  is the assembled strike (+ grip, + link) vector from `07`. This document consumes them unchanged.
- An attack whose damage map sums to 0 has no composition. In the weapon source of record (`Module:Weapons/data`,
  `DS:wiki` §3) these are the Simulor and Synoid Simulor "Orb Launch" attacks (`{ Impact = 0 }`) and the 21 kitgun
  placeholder attacks of `Module:Weapons/data/modular` (all-zero vectors for Catchmoon, Gaze, Rattleguts, Sporelacer,
  Tombfinger, Vermisplicer; `python3` scan of the cached modules: 23 zero-sum attacks in all). The kitgun placeholder
  records are never read as B0: `06` assembles every kitgun attack from `Module:Modular/data` and takes only the attack
  structure (direct hit, explosion) from the placeholders. Any other zero-sum attack is a data error: reported, and the
  attack is excluded (EC-01-13).

### 4.3 Exalted base scaling by Strength

Three models exist (`F:weapon` §14, `F:melee` §13). No data source states which one a weapon uses, so the model, the
per-rank values and the attack filter of every `Class = "Exalted Weapon"` entry of `Module:Weapons/data` (36 entries,
`python3` scan of 2026-12-30) are hand-authored in Table 4.3-A.

```text
E-1.1  r = exalted_rank (0-3, default 3; T-31); s_r, m_r, p_r from Table 4.3-A; data B0 is the rank-3 value
       model 1 (base_x_str):  m_str = Str · R_r,  R_r = s_r / s_3
       model 2 (mult_in_A):   m_str = 1;  A += m_r·Str − 1             (BP-10 `exalted_form`)
       model 3 (peacemaker):  m_str = 1;  A += p_r·Str
       none:                  m_str = 1
       out_of_scope:          no model written yet; the weapon is not computed
       Bw_t = B0_t · m_str                                (every attack of the weapon unless the table says otherwise)
```

Table 4.3-A. Exalted Strength models.

| Weapons (data names, Prime and Umbra variants included) | Ability | Model | Per-rank values (ranks 0 / 1 / 2 / 3) | Source |
|---|---|---|---|---|
| Exalted Blade, Exalted Prime Blade, Exalted Umbra Blade | Exalted Blade | 1 | s = 100 / 125 / 200 / 250 | `W:Exalted_Blade` lines 11, 16 |
| Valkyr Talons, Valkyr Prime Talons | Hysteria | 1 | s = 100 / 125 / 200 / 250 | `W:Hysteria` lines 11, 17-23 (normal, slide and wall, aerial and slam damage all carry the Strength icon) |
| Iron Staff, Iron Staff Prime | Primal Fury | 1 | s = 100 / 200 / 250 / 300 | `W:Primal_Fury` lines 11, 15 |
| Desert Wind, Desert Wind Prime | Serene Storm | 1 | s = 100 / 125 / 200 / 250 | `W:Serene_Storm` lines 13, 28-32 |
| Shadow Claws, Shadow Claws Prime | Exalted Shadow | 1 | s = 100 / 125 / 200 / 250 (the infobox row still says 150 at rank 1; the description of the base damage is the newer text, OQ-123) | `W:Exalted_Shadow` (rev 2816185); `W:Shadow_Claws` line 20 |
| Diwata, Diwata Prime | Razorwing | 1 | s = 150 / 165 / 180 / 200 | `W:Razorwing` lines 9, 48 ("Ability Strength modifies the base damage properties of the weapon, damage bonuses like Pressure Point … are fully multiplicative") |
| Dex Pixia, Dex Pixia Prime | Razorwing | 1 | s = 50 / 80 / 120 / 160 | `W:Razorwing` lines 9, 35-36 |
| Artemis Bow, Artemis Bow Prime | Artemis Bow | 1 | s = 75 / 120 / 180 / 240 | `W:Artemis_Bow` lines 11, 16 |
| Balefire Charger, Balefire Charger Prime | Balefire | 1 | s = 100 / 200 / 350 / 500 (charged 300 / 600 / 1050 / 1500, same ratio) | `W:Balefire` lines 12, 20-22 |
| Noctua | Noctua | 1 | s = 175 / 200 / 225 / 250 (normal); 2000 / 2250 / 2500 / 2750 (active attack) | `W:Noctua` lines 10, 20, 26, 55 |
| Glory | Glory on High | 1 | s = 75 / 100 / 125 / 150 (normal); 750 / 1000 / 1250 / 1500 (alternate fire, which takes no base damage mods: see below) | `W:Glory_on_High` lines 5, 16, 24 |
| Shadow Clones, Shadow Clones Prime | Blade Storm | 1 | s = 562 / 750 / 1125 / 1500 | `W:Blade_Storm` lines 12, 41 ("Base Damage × Ability Strength × Melee Damage × …") |
| Whipclaw, Whipclaw Prime | Whipclaw | 1 (Accumulating Whipclaw adds to the Strength factor, value `04`) | s = 100 / 112 / 125 / 150 | `W:Whipclaw` lines 10, 18 ("Ability Strength and Accumulating Whipclaw are additive with each other and multiplicative to base damage") |
| Landslide Fists, Landslide Fists Prime | Landslide | 1 | s = 100 / 200 / 300 / 350 | `W:Landslide` (rev 2828461: "Ability Strength is multiplicative to base damage modifiers") |
| Shattered Lash, Shattered Lash Prime | Shattered Lash | 1 (UNVERIFIED wording, OQ-123) | s = 250 / 300 / 350 / 400 | `W:Shattered_Lash` lines 9, 17 |
| Neutralizer | Neutralize | 2 | m = 1 / 1.08 / 1.16 / 1.25; base fixed (255, Cryo Grenade 20) | `W:Neutralize` lines 10, 19, 29 ("Damage multiplier is additive to base damage mods such as Serration") |
| Lizzie | Exalted Solo | 2 | m = 1 / 1.08 / 1.15 / 1.25; base fixed (85, sigils 100) | `W:Exalted_Solo` lines 9, 17, 20 |
| Corecracker | Corecracker | 2 | m = 1 / 1.08 / 1.15 / 1.25; base fixed (550; alternate fire 75 direct and 100 radial). The beams of its overspheres are ability damage (overview §1.3) | `W:Corecracker` ("receives a 1x / 1.08x / 1.15x / 1.25x Weapon Damage multiplier when it is summoned, additive with damage bonuses like Hornet Strike"; "Oversphere damage is not [affected] by damage mods on Corecracker") |
| Regulators, Regulators Prime | Peacemaker | 3 | p = 1.00 / 1.15 / 1.33 / 1.50; base fixed 50 | `W:Peacemaker` lines 10, 22-23, 35 ("50 fixed base damage, with an innate damage bonus of +100% / +115% / +133% / +150%"; "stacks additively with base damage mods such as Hornet Strike") |
| Arquebex, Ironbride | Necramech Guard Mode, Exalted Ironbride | `out_of_scope` (placeholder) | — | Necramech exalted weapons (`W:Exalted_Weapon` §Necramech). In scope since 2026-12-29 (overview §1.2): ticket SPEC-17 writes the model and replaces the placeholder; not computed until then |
| Garuda Talons (not `Class = "Exalted Weapon"`) | passive | none | — | `W:Garuda_Talons` line 41 ("Does not scale with Ability Strength") |

Sources: model 1 `W:Razorwing` lines 36, 48 ("Because Ability Strength modifies the base damage properties of the
weapon, damage bonuses like Hornet Strike … are fully multiplicative with the effects of Ability Strength mods"),
`F:melee` §13 ("Base damage scales with Ability Strength"); model 2 `W:Neutralize` line 19, `W:Exalted_Solo` line 17
("Damage multiplier is additive to base damage mods such as Serration and Galvanized Aptitude") and `W:Corecracker`;
model 3 `W:Peacemaker` lines 22-35 (`50 × ramp × (1 + 1.5 × Strength + DamageMods) × (1 + ElementalMods)` at rank 3; the
ramp is a `G` factor of `04` §3.2). The form `m·Str − 1` of model 2 is stated for Neutralizer, with a number: the
multiplier "is subtracted by 1 before being added to the weapon's Weapon Damage bonus, thus giving a real Damage
Multiplier of -0.85 at 12% Strength" (`W:Neutralizer` §Notes, rev 2838795; 1.25 × 0.12 − 1 = −0.85). Lizzie and
Corecracker have the same wording, "additive", without a number; the same form is inferred for them (OQ-109, closed;
D-104; field BP-10). Model 1 at a lower rank scales the data base by `s_r /
s_3` (Decision: the data lists the rank-3 base, and every model-1 page lists the base per rank with the Strength icon).
m_str applies to every attack of a model-1 weapon, slams and AoE children included. The explosion of Artemis Bow's
Concentrated Arrow has the Strength icon on its 500 Blast damage (`W:Concentrated_Arrow` §Notes, rev 2821676), and the
pages that list slide, wall, aerial and slam values give them with the Strength icon (`W:Hysteria`
lines 21-23, `W:Serene_Storm` lines 30-32). `07` E-7.43 and E-7.44 use this table.

**Glory's alternate fire** (the Judgment explosion) keeps its Strength scaling but takes none of the base-damage bucket:
A = 0 on this attack, whatever the build holds (BP-09 `no_base_mods`). The page lists it as "not affected by" base
damage (Hornet Strike, Secondary Merciless, Deathbringer's weapon damage bonus), multishot, fire rate and reload speed;
crit, elemental, faction and status bonuses apply (`W:Glory` §Characteristics; AC-92). Its multishot and fire rate are
`06` §11.3's, the arcanes it ignores `04`'s.

### 4.4 Base conversions

```text
E-1.13 Chromatic Blade (Exalted Blade, every attack except Slam Attack and Heavy Slam Attack):
         Bw_c += Σ_{t∈IPS} Bw_t ;  Bw_t = 0 for t ∈ IPS        c = element of Excalibur's primary emission colour (T-25)
       generic convert_base(a → b, fraction k) hook:  Bw_b += k·Bw_a ;  Bw_a −= k·Bw_a      (adds, never overwrites)
```

- Chromatic Blade: "elemental damage replaces the innate physical elements and will combine with any elemental
  damage modded on Exalted Blade"; "Physical damage mods will no longer affect Exalted Blade's damage" (`W:Chromatic_Blade`
  lines 38-39); the element follows "Excalibur's primary emission color" and "Customizing the secondary emission and
  the energy colors will have no effect" (lines 29-36). Because it replaces base damage, c is an innate element
  (innate group of E-1.8). The slam exclusion is listed under §Bugs ("Chromatic Blade's elemental change does not
  affect Exalted Blade's slam attacks", line 44); the engine models the current behaviour (Decision: slams keep their
  listed types until a patch changes it).
- **Ruvox's Incarnon form** uses the generic hook with k = 1, a = IMP, b = PUN: "100% of Impact damage is converted to
  Puncture damage" (`W:Ruvox`, Evolution I; AC-34). The strikes of Ruvox are pure Impact, so in the form they are pure
  Puncture: Puncture mods and Phoenix Talons then act on Puncture, Impact mods do nothing, and a Puncture mod can make
  Marrow (E-1.16). An attack without Impact is unchanged (its heavy slam is Blast in the data). TV-01-56.
- No PvE *mod* for the player's own weapons converts one physical type into another. The "X % of Damage converted into
  Impact/Puncture/Slash" mods (Comet Rounds, Ripper Rounds, Serrated Edges, Crash Shot …) are Conclave-exclusive
  (`W:Comet_Rounds` line 3; `Module:Mods/data` `Conclave = true`, internal path `/PvPMods/`). Three non-Conclave
  beast-claw mods do convert physical damage: Brute, Disabling and Precision Conditioning ("+385% Melee Damage / Convert
  all base Physical Damage to Impact / Puncture / Slash Damage", `Conclave = false`, `Type = "Claws"`, Introduced 37,
  `Module:Mods/data`). Beast claws are in scope (overview §1.2); ticket SPEC-22 writes their rules, and they are not
  computed until then. The generic hook exists for data-driven effects; its rule (the converted amount adds into the
  target type) is the decision of D-009 (UNVERIFIED; the beast-claw wording "convert all … to Impact" on bases that
  already hold Impact is weak evidence for adding).
- Reactive Storm converts after physical mods and is therefore specified in E-1.9, not here.

### 4.5 Progenitor (valence) bonus

```text
E-1.2  V_t   = v · Σ_u B0_u   if t = e_v,  else 0        (per attack, per pellet)
       V_tot = Σ_t V_t                                    e_v ∈ {IMP, HEA, COL, ELE, TOX, MAG, RAD}, v ∈ [0.25, 0.60]
```

- Value: "25 %-60 % of the weapon's base damage", "applies as weapon base damage, meaning elemental mods and status
  that scale from base / modified base damage will be affected" (`W:Kuva_Weapons`, `W:Tenet_Weapons`,
  `W:Coda_Weapons` § Elemental Bonus via `F:core` §3.2). Numeric check of the multiplier on the listed total: Kuva
  Drakgoon charged 460 → 736, Tenet Detron 260 → 416, Coda Hema 52 → 83.2 at 60 % (`F:core` §3.2).
- V_tot is computed per attack from that attack's listed total (the charged shot of Kuva Drakgoon above). It applies to
  AoE child attacks and slams too: Decision, UNVERIFIED for slams and AoE children (OQ-111).
- V_tot is part of B' (quantization scale, E-1.10), of the base that elemental mods multiply (overview OQ-027), of B_ref
  (CO base, `04`; "included … since U31.1.7-U31.5", `F:addmul` §1.7) and of the base that Phoenix Talons uses.
- Combine position: a primary e_v is an innate element (innate group, HCET, E-1.8); MAG and RAD are innate
  secondaries; IMP is a physical type (physical mods and Phoenix Talons weights apply, TV-01-30). If e_v equals a type
  the attack already has, the two simply add (same type).
- Falloff: the progenitor part always falls off linearly 100 % → 0 % over the weapon's falloff range ("regardless of
  what the weapon's falloff damage scaling is", rendered `Tenet_Detron.parsed.html`). `06` owns Φ and uses
  `progenitor_total` from here.
- v itself (25-60 %, fusion rounding, 58 % → 60 % snap) is an input (`09`, `F:mods` §10).

### 4.6 Incarnon flat damage

A source that says "increase base damage by +x" adds a flat amount to the base. Two kinds exist: the Incarnon perks
"Increase Base Damage by +X" (`F:core` §3.1) and **Secondary Dauntless** (AC-30).

```text
E-1.3  k_s  = 1        BP-06 `incarnon_flat` = applies          (per pellet)
            = 1/N0     BP-06 = once                              (N0 = innate pellets of the shot, MS0; per shot)
            = 0        BP-06 = does_not_apply
       X    = Σ_s x_s·k_s    over the active flat sources with BP-08 `flat_stage` = base               (default)
       X_a  = Σ_s x_s·k_s    over the active flat sources with BP-08 `flat_stage` = after_damage_mods
       B_ref = Σ_t (Bw_t + V_t)
       X_t   = X · (Bw_t + V_t) / B_ref                    (Σ_t X_t = X exactly; X_t = 0 for every t when B_ref = 0)
```

**Per pellet.** x_s counts for every pellet: Bronco Prime Incarnon Form (34 per pellet × 7 pellets = 238) reads 448 with
the +30 perk (= 7 × 64, TV-01-34), Vasto Prime Incarnon (70 × 6 = 420) reads 564 (= 6 × 94)
(`W:Condition_Overload_(Mechanic)` catalogue; per-pellet bases from `Module:Weapons/data`).

**Which attacks receive it: field BP-06** (`incarnon_flat`: `applies`, `does_not_apply`, `once`), recorded per attack
and per flat line, because one attack can take one line of a perk and not another. The rule (AC-35, rulings R-F and
R-G):

- The default is `applies`: where no page names the attack, the perk text speaks for the whole weapon (`wiki_assumed`;
  R2-T11 checks two such attacks). The flat of the Furis also reaches its Incarnon Form attack (catalogue row 100 /
  128).
- `does_not_apply`, stated on the weapon's page: the spectral axes of Ack & Brunt and the spectral blades of Hate; the
  spectral daggers of Ceramic Dagger for the +100 and +120, but not for the +80 of Breacher's Opportunity, which they
  take; the melee strikes of Okina and Okina Prime, whose spectral daggers do take it.
- `does_not_apply` as a bug (`known_bug`; intended: `applies`): Obex and Prisma Obex ("Bonus base damage does not
  function"); Destreza and Destreza Prime, melee strikes and spectral rapiers ("Bonus base damage is not applied to the
  melee or the spectral rapiers", `W:Destreza_Incarnon_Genesis`). DE's note for 43.0.7 calls the number missing in the
  arsenal a UI-only issue; the page is newer and wins (R-F), and the WFCD list says the same (`WF` r377, r387). Check:
  IGT-44.
- `once`: Stug, whose +175 (Blazing Barrel) and +300 (Overcharge Blast) are each "only applied once to the embed DoT and
  explosion, regardless of the number of stacks" (`W:Stug_Incarnon_Genesis`): the stack count multiplies B_ref, not X.
  The **Lato line**: the catalogue gives Lato Vandal's form 152 without and 174 with the +22 perk, so the flat counts
  once per shot, 11 on each of the two pellets, not 22 (`measured`; TV-01-53). Lato and Lato Prime have no number and
  their page does not say "per pellet": `once` too, by the Vandal's example (`inferred`, UNVERIFIED, OQ-128, R2-T4).
  With modded multishot every further pellet carries the same share x_s/N0 (Decision, UNVERIFIED, OQ-128).

The evidence per weapon is the line "Flat damage of Evolution II reaches" of the round-two Incarnon catalogue
(`round2-2026-12-incarnon-catalogue.md` §2.4, §3); the detection rules are `10` §3.4.

**Values and conditions** are not in this document: each perk's value per variant (Furis 28, MK1-Furis 34), condition
("+30 with Overshields"; Lex "+80 for 8 s on Shield Break") and bucket stand in `04` §5.12, keyed by weapon line,
evolution and perk name because perk names repeat with other effects (AC-33). Its source is the catalogue above (456
perks of 53 lines); `09` §13 owns the choice of the tier. A perk that raises damage in another way ("+X % Damage",
damage on multishot pellets) is no flat and takes its bucket from there.

**Secondary Dauntless** "spends the Warframe's Overguard to increase the weapon's base damage by 200% of the consumed
Overguard" (`W:Secondary_Dauntless`): x = 6·(r + 1), +36 at rank 5, while the player has overguard to spend. That it is
a base addition is settled by this text (R-F). UNVERIFIED (OQ-128, IGT-47): that it counts per pellet, that it is split
like a perk's flat, that it stays out of the CO base, and that it reaches every attack of the weapon.

**Where it enters: field BP-08** (`flat_stage`, one row per source). `base`, the default, puts x into X, inside the base
that A multiplies. `after_damage_mods` puts it into X_a, which joins the base scalar after A (E-1.11): it is not
multiplied by 1 + A, but it takes the attack's own composition q_t and so the physical and elemental mods, then faction,
crit and body part. One effect has this place today: Miter's Plentiful Mayhem, "a flat +20 to both charged and uncharged
shots, not affected by base damage mods. The bonus is affected by physical mods, elemental mods, critical hits, etc."
(`W:Miter_Incarnon_Genesis`), on pellets made by multishot (gate: `04` §5.12). Other flats after the base mods
(Ballistic Battery and others) have no rule yet (OQ-120).

**What X does not touch.**

- The split over types is proportional to `Bw_t + V_t`: overview decision of D-005 (UNVERIFIED, OQ-030). Consequence
  used in E-1.10: `B'_t / B' = (Bw_t + V_t) / B_ref`, so the composition ratios do not depend on X (nor on X_a).
- **Melee multipliers.** The heavy-attack multiplier H_j does not multiply X (`W:Melee` §Heavy Attack Damage; `F:melee`
  §4), and neither does the light stance multiplier S_j: `B'_t,j = S_j·(Bw_t + V_t) + X_t`. This holds for every Genesis
  melee weapon (AC-94, R-G): the page of Ack & Brunt says that the +150 "is not affected by Stance multipliers"
  (`known_bug`), and the WFCD list says of Genesis melee weapons in general that the added damage "also ignores stance
  multipliers" (`WF` r369, `verdict`, without a number; IGT-40). The old form `S_j·(Bw_t + V_t + X_t)` is the
  alternative; the control is field BP-07 (`flat_takes_stance`), per weapon. The combo multiplier does multiply X.
  TV-01-54.
- Exported for other documents: X (`incarnon_flat_total`) and B_ref. `04` excludes X from the CO base on Adding attacks
  (`F:addmul` §1.7). `06` needs the parts Bw, V_tot, X because the flat ignores falloff (bug, `W:Damage_Falloff` § Bugs
  via `F:weapon` §10.2). `07` needs X for the melee rule above.

### 4.7 Base vector

```text
E-1.4  B'_t = Bw_t + V_t + X_t                 B' = Σ_t B'_t = B_ref + X          (X_a is not part of B')
```

This is overview E-1 with `B0_t·m_str` replaced by Bw_t (identical unless a base conversion of E-1.13 is active;
for model-1 weapons below rank 3, m_str carries the rank factor R_r, T-31).

Melee strikes (overview E-1, §3.3): the stance hit multiplier S_j of a light-type strike and the heavy-attack multiplier
H_j of a heavy strike are ST-1 base factors supplied by `07` (E-7.20, E-7.20b), not `G` members. For such a hit every
later step of this document reads `B'_t,j = S_j·(Bw_t + V_t) + X_t` (heavies the same with H_j; neither multiplies the
flat X, section 4.6; with BP-07 `yes` the light form is `S_j·B'_t`), `B'_j = Σ_t B'_t,j` and `B_ref,j = S_j·B_ref`
(heavies `H_j·B_ref`). Under the proportional split of E-1.3 the shares `(Bw_t + V_t)/B_ref` and `X_t/X` are equal, so
r_t and q_t are unchanged by S_j and H_j. Only Y0 and the quantization scale change (TV-01-26, TV-01-54).

### 4.8 Base-damage bucket A

```text
E-1.5  A = Σ (values of every active member below, for this attack)          additive; negative entries allowed
```

Membership rules, applied in this order:

- **R1.** A source with a row in Table 4.8-A is a member, under that row's gate ("Applies to").
- **R2.** A weapon mod stat line is classified **by its own text** (`04` §5.1, `docs/data/pipeline.md` §6.2). An
  unconditional line "+X % Damage" on a gun mod or "+X % Melee Damage" on a melee mod is a member, negative lines
  included (`F:core` §2: `W:Calculating_Bonuses` § Additive Stacking; § Opportunity Cost item 5), wherever it stands in
  the description: Serration, Hornet Strike, Rubedo-Lined Barrel, Pressure Point, Vile Acceleration ("−15% Damage"), and
  the second line of Crash Course, Full Contact and Pummel ("+60% Damage") and of Collision Force ("+60% Melee Damage").
  The `UpgradeTypes` field of `Module:Mods/data` is only a cross-check: `WEAPON_DAMAGE_AMOUNT` and `WEAPON_MELEE_DAMAGE`
  mean A, and a line whose text and tag disagree, or that has no tag, is written to the data-build report. The n-th tag
  does not reliably belong to the n-th line: the reworked physical mods have one tag for two lines, and on Focus Fire,
  Overkill and Crack Shot that tag belongs to the second (AC-112).
- **R3.** A line with a condition in its own text (the trigger wording of `04` §5.3 "Uncatalogued conditional lines":
  "On …", "When …", "While …", "If …", "for N s", "Stacks up to", "per <event>", "on first shot", "on final shot", …) is
  never taken as unconditional. It counts only through its `04` catalogue entry (§5.2-§5.4, §5.12) or an explicit row of
  Table 4.8-A, in the bucket named there, and only while `04` marks it active. Member of A this way: Deadly Efficiency
  ("On Reload From Empty"). Not members, although the text says "+X % Damage": Primed Chamber ("+100% Damage on first
  shot"), Lasting Purity ("+60% Damage when Aiming"), Condition Overload ("+80% Melee Damage per Status Type"). A
  conditional line that `04` does not catalogue is excluded from A and listed in the data-build report (`04` §5.3
  exclusion rule; EC-01-63). Exceptions with a narrower gate or another bucket: Power Throw (`A_w` only, `04` §3.4:
  "multiplicative with Pressure Point, additive with universal weapon damage"); Killing Blow and riven "Melee Damage on
  Heavy Attack" (heavy gate); Master's Edge (Tennokai gate); Sacrificial Pressure and Kinbound Hornet Strike (set
  scaling, `04` §9). Necramech and arch-melee mods are in scope (overview §1.2), but ticket SPEC-17 writes their rules;
  they are not computed until then.
- **R4.** Whatever has no such stat line (every riven stat, arcane, perk, buff and other non-mod source) and every mod
  whose bucket `04` states by hand (Vigorous Swap, Spectral Serration, Range Advantage, Holster Amp, Shotgun Amp,
  Dreadful Killshot …) takes the bucket of its `04` catalogue entry (riven traits: `04` §8.1). `04`'s default rule
  applies to an entry without a stated bucket: a source described as "+X % (weapon / melee / primary / secondary)
  damage" with no multiplicative statement is in A; a source described as a multiplier is in `G` (`04` §3.2 "Default
  rule"; overview §3.4). Table 4.8-A lists the members whose bucket a source states.

"Per mod class" below means the class the mod fits. It is read from the folder in the mod's `InternalName` (or WFCD
`compatName`), not from the module's `Type` field, which says "Rifle" for Crack Shot (`/Mods/Pistol/`) and Overkill
(`/Mods/Shotgun/`) (AC-120; rule `09` §3.1).

Table 4.8-A. Members of A.

| Member | Applies to | Source | Status |
|---|---|---|---|
| R2 mod lines: Serration, Amalgam Serration, Heavy Caliber, Magnum Force, Vicious Spread, Hornet Strike, Augur Pact, Point Blank, Primed Point Blank, Pressure Point, Primed Pressure Point, Spoiled Strike, Rubedo-Lined Barrel and Primed, Deadly Efficiency and Primed (on reload from empty), Syndicate melee mods (Blade of Truth, Bright Purity, Justice Blades …), Sacrificial Pressure (damage part), Kinbound Hornet Strike (damage part), the +0.60 lines of Crash Course, Full Contact, Pummel and Collision Force, Flawed variants; negative entries Hollow Point, Frail Momentum, Vile Acceleration, Anemic Agility | per mod class | `Module:Mods/data` stat lines (R2); `F:core` §2 | sourced |
| Riven Damage / Melee Damage (positive or negative) | the riven's weapon | `04` §8.1; `F:addmul` §11; `F:mods` §8.4 note | sourced |
| Cannonade mods | per mod class | `W:Cannonade_Mods` ("large increase to base damage") | sourced |
| Range Advantage (Akjagara augment); Spectral Serration (while invisible) | per mod | `W:Range_Advantage` line 30 ("additive with other damage mods like Hornet Strike"); `W:Spectral_Serration` line 2 ("increases the base damage") | sourced (R4 hand tag) |
| Damage arcanes: Arcane Fury, Arcane Rage, Arcane Precision, Arcane Awakening, Arcane Rise, Arcane Primary Charger, Arcane Blade Charger, Primary/Secondary Merciless, Primary/Secondary Deadhead (damage stacks), Primary/Secondary Dexterity, Cascadia Flare, Primary Bulwark, Primary Plated Round (`15·sqrt(5·Mag)` % scaled by the fraction reloaded), Melee Retaliation | per arcane (values and conditions `04` §5.4, §5.5) | `F:addmul` §5; `F:buffs` §7; `F:core` §2; `W:Arcane_Rise` line 26 ("stacks additively with mods that increase base damage e.g. Serration"); `W:Cascadia_Flare` line 54 ("treated similarly to damage mods like Hornet Strike, and is additive with base damage mods"); `W:Primary_Bulwark` line 32; `W:Primary_Plated_Round` line 30 ("additive to base damage sources such as Serration"); `W:Melee_Retaliation` line 50 ("additive to mods like Pressure Point") | sourced |
| Universal weapon damage: Arcane Arachne, Vigorous Swap, Holster Amp | guns and melee projectiles (`04` §3.4), not normal melee | `W:Arcane_Arachne` line 39, `W:Vigorous_Swap` line 38, `W:Holster_Amp` line 29 ("stacks additively with mods like Serration and Hornet Strike"); `W:Universal_Weapon_Bonuses` lines 8, 15 (Arachne "does not work with normal melee attacks") | sourced |
| Damage auras: Steel Charge, Rifle Amp, Pistol Amp, Shotgun Amp, Dead Eye | per aura class | `F:buffs` §4; `W:Steel_Charge` line 30; `W:Rifle_Amp` lines 30-31; `W:Pistol_Amp` line 33; `W:Dead_Eye` line 29 | sourced |
| Provoked | weapons (`W` bucket on melee projectiles, `04` §3.4) | `W:Provoked` line 55 ("additive with Hornet Strike and similar buffs") | sourced |
| Ability buffs: Vex Armor, Elemental Ward (Toxin), Octavia Amp, Metronome Forte (melee), Deathbringer, Shooting Gallery, Metamorphosis (Day, ranged only), Rift Torrent, Kinetic Plating with Redline (melee +100 %), Absorb | per buff (values `04` §5.6) | `F:buffs` §1.6-§1.18; `F:addmul` §4; `W:Absorb` line 14 ("converted into an additive weapon damage bonus") | sourced (Absorb: `W:Universal_Weapon_Bonuses` §Damage, rev 2835622; OQ-117, closed) |
| Enraged (Valkyr augment, +3.50) | Valkyr Talons (Hysteria) only | `W:Enraged` line 31 ("stack additively with mods like Pressure Point"); `04` §5.6, D-413 | sourced |
| Passives: Valkyr Rage (melee), Excalibur Swordsmanship (+10 % swords) | per passive | `F:buffs` §1.20 | sourced |
| Focus: Void Strike (not archguns), Lethal Levitation | Warframe weapons | `F:buffs` §6; `W:Focus/Madurai` line 49 | sourced |
| Heavy-only melee damage: Killing Blow, Melee Assimilation, riven "Melee Damage on Heavy Attack" | heavy attacks and heavy slams only | `F:melee` §4; `W:Killing_Blow` line 29; `W:Melee_Assimilation` line 31 | sourced |
| Tennokai-only melee damage: Master's Edge (+0.60), Truth's Flame (+1.20, after the first Tennokai kill) | Tennokai heavy attacks and Tennokai heavy slams only (`07` E-7.17) | `W:Master's_Edge` line 28 ("additive to mods such as Pressure Point"); `W:Truth's_Flame` line 27 ("only active following the first kill, and is additive with mods like Pressure Point"), lines 74-75 (42.0.4: description changed from Melee damage to Tennokai damage); `F:melee` §4.2 | sourced; values and gate `04` §5.3, `07` |
| Arca Titron Slam Capacitor (+2.50 per charge, up to 5 charges, next slam) | slam attacks of Arca Titron | `W:Arca_Titron` lines 27, 30 ("additive to base damage (e.g. Pressure Point, Arcane Fury)"); `W:Melee` line 183 ("base damage instead of Slam Damage"); `07` slam section | sourced; condition `04` (section 9, note 4) |
| Primary Compression | attacks whose field BP-03 (`compression_mode`) is `additive`; the per-attack modes, the radius the arcane reads and the value are `04` §3.1's. `multiplicative` attacks take it as a `G_F` factor (`04`), `none` attacks not at all | `W:Primary_Compression` (table and notes); AC-07 | sourced; detection rules `10` §3.4 |
| Laetum Overwhelming Attrition (+4.00 per stack, 3 stacks, 10 s) | Laetum; a class (b) buff triggered by a hit that is neither critical nor applies a status, applying to later instances | `W:Laetum` lines 147-149 ("On Hit that is neither Critical nor applies a Status Effect: +400% damage for 10 seconds. Stacks up to 3 times"; "additive to base damage bonuses such as Hornet Strike") | sourced; trigger model `04` (section 9, note 4) |
| Exalted model 2 and 3 terms (E-1.1) | those weapons | section 4.3 | model 2 form stated for Neutralizer, inferred for Lizzie and Corecracker (BP-10, OQ-109) |
| Custom stat `base` (T-26) | the build | overview §6.3 | user input; negative values are accepted, as negative mod lines are |

Not members (common confusions): the CO family (`04`; Condition Overload by R3); Eclipse, Garuda passive, Parasitic
Link, Overdriver, Furious Javelin (melee only, factor `1 + 0.15·Str·N` for N enemies hit), Longbow Sharpshot, Primary
Compression on attacks with BP-03 `multiplicative`, Dragon Key (`G_F`, `04`); Duality and Hall of Mirrors, which change
the damage of a specter and of clones, not of the player's weapon (AC-130); Primed and Charged Chamber, Synth Charge,
Lasting Purity (`W:Lasting_Purity` line 26: "stacks multiplicatively with base damage mods"; `W:Calculating_Bonuses`
line 125 lists it among the multiplicative sources), Devouring Attrition (Laetum, Phenmor) and Devastating Attrition
(Felarx, both forms: 50 % chance of +2000 % on non-critical hits, "multiplicative to base damage bonuses such as Point
Blank", `W:Felarx`; AC-36), Vauban passive, Navigator, Mecha Empowered, Slam Damage mods, the combo multiplier, Braton
Incarnon "+Y damage on multishot pellets", Torid Plentiful Mayhem, Peacemaker ramp (`G`, `04`, `06`, `07`); flat base
damage (X and X_a, section 4.6); the stance hit multiplier S_j and the heavy-attack multiplier H_j (ST-1 base factors,
`07` E-7.20, E-7.20b; section 4.7); Power Throw (`A_w` only, `04` §3.4); faction sources (F); Phoenix Talons (E-1.7);
elemental and physical bonuses (E-1.6 to E-1.9). Decrees have no rule yet (section 1, SPEC-19); recorded for it:
Fearsome Bonanza, Dominus Temper and Inner Absorption (−0.50) are stated additive with Serration, Hornet Strike and
Pressure Point (`W:Decree` lines 237-239, 501-502, 531-533).

Melee projectiles (`mproj_mode` ≠ `standard`: glaive throws and explosions, Exodia Contagion and the other attacks of
`04` §3.4) split the active members of A into `A_m` (`mproj_melee_dmg`) and `A_w` (`mproj_weapon_dmg`) by `04`'s M
and W lists (a member of both lists enters both); E-1.11 gives the resulting factor. No flag on the members of A is
needed: `04`'s lists are the source of the split.

### 4.9 Physical bonuses, stance physical, Phoenix Talons

```text
E-1.6  P_t = Σ (active physical bonuses of type t)        t ∈ IPS; physical mods, riven IPS, Carnis/Jugulus/Saxum
                                                          mods, any catalogue entry of bucket "phys"
       phys_t = (B'_t / B') · (1 + P_t) · (1 + S^phys_t)   t ∈ IPS
```

- **Values** come from `Module:Mods/data` (maximum rank; AC-05), never from this document. Update 45 changed 40 of them,
  listed here to recognise stale numbers:

  | Mods | Value since Update 45 (before) |
  |---|---|
  | Rupture, Disruptor, Concussion Rounds, Heavy Trauma, Comet Blast, Meteor Crash; Piercing Hit, Flechette, No Return, Sundering Strike, Quasar Drill, Nebula Bore; Sawtooth Clip, Shredder, Razor Shot, Jagged Edge, Zodiac Shred, Astral Slash | +1.50 (+0.90) |
  | Primed Heavy Trauma | +2.75 (+1.65) |
  | Crash Course, Full Contact, Pummel, Collision Force (Impact) | +1.80 (+1.20), and a second line +0.60 in A (4.8 R2) |
  | Piercing Caliber, Breach Loader, Bore, Auger Strike (Puncture) | +1.80 (+1.20), and +1 maximum Puncture stack (`03`) |
  | Fanged Fusillade, Sweeping Serration, Maim, Buzz Kill (Slash) | +1.80 (+1.20), and +0.45 status duration (`03`) |
  | Saxum Spittle, Saxum Thorax, Jugulus Spines, Jugulus Barbs, Carnis Stinger, Carnis Mandible | +1.20 (+0.90); status chance unchanged |
  | Accelerated Blast; Rending Strike; Amar's Contempt | PUN +0.90 (+0.60); PUN +1.10 and SLA +0.90 (+0.80, +0.60); SLA +0.60 (+0.30) |

  Of the Flawed variants only Flawed Heavy Trauma and Flawed Jagged Edge changed (+0.60 to +1.00). Two traps in the
  sources: the patch note prints "Impact" for the four Puncture mods, the module and the mod pages say Puncture; and
  WFCD carries unreleased copies with +2.75 under the plain mod names (`...ModExpert`), of which only Primed Heavy
  Trauma exists in the game (`09` EC-09-24).
- Physical mods scale only their own type and are relative to the base share; a type the attack lacks stays 0
  (`F:core` §1, §4: "Physical damage cannot be added to a weapon that lacks that type"; Amprex + Fanged Fusillade).
- Stance physical bonuses multiply with physical mods: `Base Physical × (1 + Stance Physical Bonus) × (1 + Modded
  Physical Bonus)` (`F:melee` §2.1, `W:Stance` lines 87-88).

```text
E-1.7  Phoenix Talons (pt from 04; 0.30 at max rank):
       ω_t   = max(0, B'_t · (1 + P_t) · (1 + S^phys_t))   t ∈ IPS
       PT_t  = pt · ω_t / Σ_{u∈IPS} ω_u    if Σ ω > 0, else PT_t = 0          (added to r_t in E-1.9)
```

Source: "Physical Damage bonus is calculated by multiplying all of the weapon's base damage (including physical and
elemental damage types) by 0.3, and subsequently multiplying the result by the respective base physical damage type
weighting amongst all base physical damage types present … then added as a flat bonus after physical mods";
"Other physical damage increases (e.g., Jagged Edge) or decreases (e.g., Riven Mods) affect the weighting"; works on
Exalted Weapons and Necramechs, not on abilities (`W:Focus/Madurai` lines 28-36; `F:buffs` §6). In ratio form "all
of the weapon's base damage" is `B'` (Decision: includes V_tot and X), i.e. pt. A stance's per-hit physical bonus is a
physical damage increase of the kind line 34 names (`W:Stance` line 88 places it as a factor on Base Physical), so it
enters the weights (literal reading of line 34; TV-01-26). The `max(0, ·)` keeps a type whose modded value is
negative out of the weights (TV-01-36). Decisions (UNVERIFIED, OQ-108): PT_t is not multiplied by `(1 + S^phys_t)`
("added as a flat bonus after physical mods"); Unairu Impact (E-1.9) does not count as base physical; PT is scaled by
the base-damage bucket because it becomes part of r_t (overview D-007, OQ-020). An attack with no physical type gains
nothing (Void gets nothing, `F:buffs` §6).

Phoenix Talons and the combined types: it "has no interaction with Bind, Marrow nor Rend" (`W:Focus/Madurai` §Phoenix
Talons; AC-21). So PT_t is computed as if nothing had combined (ω_t includes the merged type p) and no part of it joins
the combined type. What becomes of the share PT_p of the merged type is stated nowhere: it stays a separate amount of
type p (Decision in step with overview E-2, UNVERIFIED, OQ-127, IGT-09; TV-01-51).

### 4.10 Element contributions

Every active effect that adds damage of an elemental type (or Impact "like an element") is one record of
`elem_contrib` with a class:

#### 4.10.1 Combining contributions (take part in the pairing)

Primary elements (HEA, COL, ELE, TOX) from: weapon mods in the 8 slots and the exilus slot (dual-stat elemental mods
included; conditional ones such as Proton Snap: amount only while active, place always), riven elemental stats, an innate
weapon passive (one today: Dual Toxocyst's Frenzy, +1.00 Toxin for 3 s after a headshot, "additive with elemental mods, and will combine
with any primary element modded onto the weapon", `W:Dual_Toxocyst` §Notes; value and condition `04` §5.12, AC-08),
primary-element effects of a weapon arcane (none today) or an Incarnon perk (one today: Dual Toxocyst's Neurotoxin,
evolution IV, "On Headshot: +70% Toxin for 3s", `W:Dual_Toxocyst_Incarnon_Genesis`; that it combines is stated nowhere:
Decision, UNVERIFIED, OQ-104, IGT-82), and warframe-arcane elements: Theorem Demulcent adds the element of the paired
Residual zone (Residual Boils → HEA, Residual Malodor → COL, Residual Shock → ELE, Residual Viremia → TOX:
`Module:Arcane/data` lines 2151, 2168, 2185, 2202), which "is additive with elemental mods with the element of the
paired Residual Arcane, and combines with modded elements"; "Different elemental Residual areas will result in separate
stacks" (`W:Theorem_Demulcent` lines 34-39; Battacor example: Cryo Rounds Cold combines with Residual Viremia's Toxin to
make Viral, TV-01-38; value +0.12 per second in the zone × 15 = +1.80 and condition from `04`). Value: the effect's
bonus fraction (`04`). Elemental bonuses are a fraction of the **total** base B', "always applied at 100 % value, even
if the element is completely new" (`F:core` §5.1, `W:Calculating_Bonuses`, `W:Damage` § Physical Damage). Tau is no
member of this list: a Tau mod also adds a fraction of the total base, but it never pairs with an element and takes no
place in the sequence (`W:Damage/Tau_Damage` §Damage Type Combinations; E-1.16).

Position key (combine order), ascending:

| Position | Content | Source |
|---|---|---|
| 0 … 7 | weapon mod slots in reading order: top row left → right (0-3), bottom row left → right (4-7) | `W:Damage` § Modding lines 191-195 ("closest to top left (first) … to the bottom right (last)"); `W:Calculating_Bonuses` line 230 ("the slots are ordered from left to right, top row then bottom row, with any inherent elemental damage … added last") |
| 8 | exilus slot | Decision (overview OQ-024: "exilus after slot 7 (position 8)"), UNVERIFIED; no current exilus weapon mod adds an element (scan of `Module:Mods/data`: only Truth's Flame matches, and only in its curse text), so the choice has no effect on today's data |
| 9 | weapon arcane slot (sub 0), then Incarnon evolution perks in tier order (sub = tier, 1 to 5), then an innate weapon passive (sub 6) | Decision, UNVERIFIED (OQ-104): no game source gives this order. That Frenzy combines is sourced, its position is not: the example on its page has one element mod (Heat + Frenzy → Gas) and fits every position |
| 10 | warframe-arcane elements (Theorem Demulcent), sub = HCET index of the element | Decision, UNVERIFIED (OQ-119): after every weapon-side position, before the innate group |
| 11 | innate group (section 4.10.2) | `W:Damage` § Modding line 191 ("Innate weapon elemental damages are considered the very last") |

Inside one position, a riven's elemental stats are taken **bottom-up**: the riven's primary-element rows in reverse
display order (`W:Riven_Mods` § Notes lines 1527-1530: "the elements listed are applied in bottom-up order. An
elemental damage mod installed before the Riven mod will interact with the last element listed … installed after …
will only interact with the Riven if it has 1 or 3 elements, and will combine with the first one listed. This
applies to the Valence bonus … as well"; `W:Damage` § Modding line 203 "priority will be given to the last elemental
stat listed").

**Inactive conditional elements keep their place.** The position of an element is the first position that holds a combining
contribution of that element, active or not. Its amount counts only while it is active, and an element without any active
amount (mod, passive or innate) takes no part in the pairing. Source: `W:Proton_Snap` §Notes (rev 2804218): alone, the
mod changes the elements when it switches on and off; beside another Toxin mod, or on a weapon with innate Toxin, it
"will not allow for changing of elements, and will instead work based on where the first Toxin mod is placed (including
Proton Snap)". So innate Toxin moves up to Proton Snap's slot, active or not. The rule is stated for this mod; that Frenzy,
Neurotoxin and Theorem Demulcent hold positions 9 and 10 in the same way is assumed (UNVERIFIED; EC-01-53, OQ-118,
TV-01-28, TV-01-70). In the EV evaluator "active" is a per-state property, never an expected value (E-1.14).

#### 4.10.2 Innate group

The innate group holds the primaries that are part of the attack's base or behave as such:

- every primary p with `B'_p > 0` (the weapon's innate element, a primary progenitor e_v, a Chromatic Blade element,
  the Incarnon flat's share of an innate element);
- ELE when Violet Archon Shard Electricity is active, with bonus value
  `Σ_{violet shards with this bonus} (base_s + step_s · N)`, N = number of Crimson + Azure + Violet shards (shard
  itself included), base/step 0.30/0.10 (Tauforged 0.45/0.15) (`F:buffs` §5; `W:Violet_Archon_Shard` lines 36-39:
  "2 electricity shards and 3 crimson shards would give 240%"). "The order of element combining works the same as if
  the electricity damage was innate to the weapon … the weapon's innate element, valence element (for adversary
  weapons), and violet shard's electricity element are all added/combined in HCET order" (`W:Violet_Archon_Shard`
  lines 40-43; `W:Archon_Shard` line 390 "Electricity will combine with Mods").

Members are appended in **HCET** order (Heat > Cold > Electricity > Toxin): "whichever of the two primary elements
comes first in this element order … will be placed second to last in the element combine order, while the other …
last" (`W:Damage` § Modding line 191); "Mod slot 1 → … → Mod slot 8 → Innate Heat → Innate Cold → Innate Electricity
→ Innate Toxin" (rendered `Tenet_Detron.parsed.html`, transcluded from `Adversary System/Progenitor`). Innate
secondaries (BLA, RAD, GAS, MAG, VIR, COR in B') never enter the sequence: they "will always have that damage type",
primaries "cannot combine with a weapon's already combined innate damage type" (`W:Damage` § Modding line 205).

#### 4.10.3 Non-combining contributions (added to their type after combination)

Table 4.10-B. Non-combining contributions. Value owner `04` unless the row gives the value. "Applies to" is the
applicability filter; `dot_scaling` feeds E-1.15 and is `03` §9.3's membership rule applied to the source (the rule's
owner is `03`, section 4.10.5): for sources `04` catalogues, `04`'s `dot_scaling` field is the same field and must
agree with this column; for the others this column records the application with its source. "n/a": the type has no
DoT.

| Source | Type | Applies to | `dot_scaling` | Source of the non-combining rule |
|---|---|---|---|---|
| Tau mods: Sensate Rounds, Shell, Shot, Strike (+0.90); Sensate Barrel (+1.20, arch-guns); Sensate Edge (+1.20, arch-melee, rules by SPEC-17); Sensate Claws (+0.90, beast claws, rules by SPEC-22) | TAU | the mod's weapon class | n/a | they sum into T (`sum_tau`), not into η_TAU, and go through E-1.16, which can merge them with one physical type. "Mods that add Tau to weapons will add an amount to the weapon's Base damage, just like other Elemental mods" (`W:Damage/Tau_Damage`); values `Module:Mods/data`; rivens cannot roll Tau (`W:Update_45:_Tau`) |
| Nourish | VIR | weapons (universal bonus, `W:Universal_Weapon_Bonuses` line 82) | n/a | "Think of it like adding a +75 % Viral mod"; already combined (`W:Nourish` line 20; `F:buffs` §1.5) |
| Valence Formation | chosen element (any, incl. primaries) | all of Lavos's weapons (universal bonus, `W:Valence_Formation` line 39) | true for HEA, ELE, TOX, GAS; false for BLA (lines 31-32) | "added parallel to the weapon's Elemental Damage, meaning it will NOT combine" (`W:Valence_Formation` line 29) |
| Fireball Frenzy (HEA), Shock Trooper (ELE), Freeze Force (COL) | primary | every weapon whose `Class` is not `Exalted Weapon`, so Garuda Talons too (EC-01-62); not abilities (`W:Fireball_Frenzy` line 31, `W:Shock_Trooper` line 35, `W:Freeze_Force` line 30) | HEA true ("does contribute to DoT", `W:Fireball_Frenzy` line 30; 38.5.1 fix), ELE true (38.5.1 fix), COL n/a | 38: "Elemental Damage from the Thermal Transfer and Valence Formation Augments will now be added parallel … This also applies to Mods that apply Elemental damage to Ally weapons, like Fireball Frenzy … changed for relevant Decrees and Saya's Visions Blessings with 37.0.7" (`W:Fireball_Frenzy` lines 44-47) |
| Arcane Thermodynamic: +0.24 per stack, up to 10 stacks each for Heat and Cold, independent 20 s timers | HEA and COL, two entries | all weapons, exalted ones included | HEA true ("increases the Heat status effect damage"), COL n/a | "Heat and Cold bonuses do not combine with any damage types already present on the weapon, nor do they combine with each other" (`W:Arcane_Thermodynamic` §Notes); condition `04` §5.5 (AC-27) |
| Thermal Transfer (HEA field, COL field; both → BLA = sum) | primary or BLA | as Fireball Frenzy (`W:Thermal_Transfer` line 29) | HEA true, BLA false (line 36) | `W:Thermal_Transfer` lines 26-28 |
| Venom Dose (COR), Smite Infusion (RAD) | secondary | as Fireball Frenzy (`W:Venom_Dose` line 33, `W:Smite_Infusion` line 32) | n/a | "Does not merge with Toxin or Electricity" / "Heat or Electricity" (`W:Venom_Dose` line 34, `W:Smite_Infusion` line 33) |
| Electric Shield (ELE +0.5 per shield passed, not Strength-scaled) | primary | shots through the field (`04` §5.6 filter) | false (`W:Electric_Shield` line 18) | "does not combine with other elemental types" (`W:Electric_Shield` line 18; `F:buffs` §1.12) |
| Energy Shell (HEA), Conductive Sphere (ELE) | primary | shots through the field | false (Decision: buffing-field rule of `03` §9.3; Conductive Sphere's status damage is `A_sd,ELE` instead, `04`; `03` OQ-316) | `W:Buffing_Fields` line 147; `F:buffs` §1.12 |
| Weapon-made fields: Mutalist Quanta orb (ELE), Simulor orb or singularity (ELE), Mandonel charged shot (RAD) | primary or RAD | shots through the field; user-entered field buffs (`04` §5.6, EC-04-94); the ×0.66 field penalty is `04`'s `G` | false | Quanta: "does not combine" (`W:Buffing_Fields` line 94); Simulor: "does not merge with other elements" (`W:Simulor` §Notes, rev 2814713; OQ-124, closed); Mandonel "(multiplicative)" Radiation read as a non-combining E[RAD] (`04`, UNVERIFIED) |
| Plunder (COR), Melee Exposure (COR), Crucible Overflow (the crucible's secondary, +1.0) | secondary | Plunder and Crucible all weapons; Melee Exposure melee | Crucible GAS: true (Decision: a literal Gas bonus, `03` §9.3); otherwise n/a | secondaries never pair (`F:buffs` §1.22, §8; `W:Alchemy` line 32); Plunder's combining behaviour UNVERIFIED in `04` (a secondary cannot pair either way) |
| Riven spliced elements (BLA, COR, GAS, MAG, RAD, VIR) and secondary-element mods (Magnetic Might, Accelerated Isotope, Atomic Fallout, Radiated Reload, Magnetic Capacity, Magnetic Strafe, Focus Radon, Leaded Gas, Biotic Rounds, Damzav-Vati, …) | secondary | the mod's weapon class | GAS true (Leaded Gas, `03` §9.3); otherwise n/a | secondaries never pair (`F:mods` §8.4; `Module:Mods/data`) |
| Custom stat `heatAdd` (T-26) | HEA | the build | true (`03` §9.3) | overview §6.3 |
| Sentient Incision (weakness element, section 4.10.4) | primary, secondary, or IMP against Sump Dazannah | Venato and Venato Prime, every attack except Slam Attack and Heavy Slam Attack ("Slam attacks are unaffected", `W:Sentient_Incision` line 40); value +1.20 at rank 5 (+0.20 per rank, lines 11-21), not Strength-scaled, unconditional | false ("does not scale status damage", bug, line 46) | `Module:Mods/data` description: "+120% additional damage matching the target's weakness. Does not combine with other damage types." |
| Reactive Storm (converted Impact, E-1.9; Impact merged into Bind is not converted) | primary or secondary | Desert Wind and Desert Wind Prime with the augment equipped, every attack with Impact (no value: a conversion) | false (Decision: converted base, like an innate element, not a bonus; UNVERIFIED, OQ-122) | "If damage becomes a primary element, it will not combine with other modded primary elements" (`W:Reactive_Storm` line 30); 38.5.5 "Fixed … combining base Elemental weaknesses with modded base Elements" (line 58) |
| Unairu Initiative | IMP, +1.0 per completed order | weapons (`W:Universal_Weapon_Bonuses` lines 87-90) | n/a | "calculated like an Elemental mod bonus … scales with the weapon's total base damage … allows it to affect weapons with no innate Impact" (`W:The_Perita_Rebellion` lines 128-130; `W:Universal_Weapon_Bonuses` lines 87-90) |
| Decree elements (in scope, rules by SPEC-19; not computed until then): Smoldering Strike HEA, Sythel's Outburst ELE, Storm Caller ELE (a flat addition after base-damage bonuses, OQ-120) | primary | — | — | "does not combine with modded elements" (`W:Decree` lines 159, 479-480, 487) |

#### 4.10.4 Weakness-element map (Reactive Storm, Sentient Incision)

Table 4.10-A, from `W:Reactive_Storm` lines 34-45 and `W:Sentient_Incision` lines 29-38 (identical except the overguard
row and the two factions of Update 45, which only the Sentient Incision page lists). Both pages list the weakness by
health type: Sentient Incision "Faction/Health type weaknesses uses the following" (line 29); Reactive Storm uses "the
first element a given faction is vulnerable to based on the in-game UI" (line 34), falls back for "an enemy without any
health type" (line 45), and since U36 reads "the new Vulnerabilities system rather than the Health Type system" (lines
68-70). The table is therefore keyed on `05`'s `damage_faction` (`FactionDamageOverride` if present, else the
affiliation), not on the affiliation `faction` that F uses: Thrax and Void Angels (affiliation Neutral, `damage_faction`
Zariman, `05` §4.2) get COR; the Corrupted Jackal (affiliation Orokin, `damage_faction` Corpus, `05` §5.2) gets MAG. The
list is hand-authored, not derived from φ (`05` gives Zariman only VOI ×1.5, yet both pages say Corrosive).

| `damage_faction` of the target | Element |
|---|---|
| Infested | HEA |
| Anarchs | ELE |
| Fornax Drowners | ELE (`W:Sentient_Incision`). Reactive Storm: the same, UNVERIFIED (its page has no entry for this faction, OQ-125) |
| Sump Dazannah | Sentient Incision: IMP. Reactive Storm: stays IMP, UNVERIFIED (no entry on its page either; its rule "never choosing a Physical Damage type" could also mean Tau, OQ-125) |
| Narmer | TOX |
| Grineer, Kuva Grineer, Zariman, Scaldra | COR |
| Corpus, Corpus Amalgam, Techrot | MAG |
| Orokin | VIR |
| Sentient, Murmur | RAD |
| Infested Deimos | GAS |
| Overguard layer present | Sentient Incision: COR ("adapts to Overguard health", line 38); Reactive Storm: stays IMP (line 45) |
| Not listed (Stalker, Tenno, Neutral: no health type) | Reactive Storm: stays IMP; Sentient Incision: no element (Decision, UNVERIFIED, D-102, OQ-110) |

- Against Sump Dazannah Sentient Incision adds +1.20 as Impact: η_IMP of E-1.9, a fraction of the total base like
  Unairu's Impact. It is not scaled by Impact mods and does not count as a physical mod in E-1.16 (Decision, UNVERIFIED,
  OQ-125).
- Reactive Storm acts after the Tau step: "Impact combined with Tau into Bind will NOT be converted into any other
  damage types" (`W:Reactive_Storm` §Notes; AC-21). Desert Wind with an Impact mod and Sensate Strike therefore deals
  Bind against every faction (TV-01-47).

#### 4.10.5 Elemental DoT hand-off

Which elemental sources raise their element's DoT is `03`'s rule, not this document's: `03` §9.3 defines E^dot_s
(which bonuses count, the "whether or not it was combined" clause, literal-Gas-only for GAS, the exclusions) and owns
`dot_elem` (overview §2.4). E-1.15 only computes that sum from the composition's contribution list, with each
contribution's `dot_scaling` flag set by applying `03` §9.3 to its source. If a flag and `03` §9.3 disagree, the flag
is the bug.

```text
E-1.15 elem_dot_sum[t] = Σ_{c ∈ elem_contrib, c.type = t, c.dot_scaling} c.value        t ∈ {HEA, ELE, TOX, GAS}
         summed over every class (combining, innate_group, noncombining): a combining primary is summed for its own
         element whether or not E-1.8 combined it (`03` §9.3); base damage (innate elements, Chromatic Blade,
         Reactive Storm's converted Impact) is not a bonus (`03` §9.3) and is never summed: it adds no value to
         elem_contrib, and Reactive Storm's entry has `dot_scaling` false (Table 4.10-B)
```

`dot_scaling` per source, as `03` §9.3 applies: weapon-mod and riven primaries true ("mods, riven element stats …
whether or not it was combined"); Proton Snap true (a mod); Theorem Demulcent true (`03` §9.3 lists arcanes; its value
is "additive with elemental mods" of its element, UNVERIFIED); Dual Toxocyst's Frenzy and Neurotoxin true (`03` §9.3
counts every elemental bonus of the element; no page states it for these two, UNVERIFIED); Arcane Thermodynamic's Heat
true (its page says that it raises Heat status damage; Table 4.10-B); Violet shard Electricity true (`03` §9.3 lists
archon shards; UNVERIFIED, `03` OQ-316); non-combining sources per Table 4.10-B (`04`'s field where `04` catalogues the
source). Sentient Incision is false in Table 4.10-B (`W:Sentient_Incision` line 46, "Elemental damage from this augment
does not scale status damage of the corresponding element"), and `03` §9.3 lists it under "Excluded everywhere". `03`
§9.3 takes E^dot_s as `elem_dot_sum[s]`, and overview E-14 its E^dot_all,e as `elem_dot_sum[e]`, as consumers of the
computed value. T, Bind, Marrow and Rend have no DoT and never enter the sum. The aura Elemental Focus, new beside
Thermodynamic, gives status chance only (`02`, `04` §5.8) and is no element contribution (AC-27). TV-01-39, TV-01-59.

### 4.11 Element combination algorithm

```text
E-1.8  Element combination (per attack; positions from 4.10.1, innate group from 4.10.2)

  input : Cset = every combining contribution on the weapon, active or not (never TAU, BIN, MAR or REN: E-1.16), each
                 (pos, sub, element p ∈ PE, value; 0 while inactive), sorted by (pos, sub); sub = 0 except: riven
                 element rows at their slot, sub = k − 1 − i for display row i of
                 the riven's k primary-element rows (bottom-up); Incarnon perks at position 9, sub = tier, an
                 innate weapon passive there with sub = 6; warframe-arcane elements at position 10, sub = HCET index
                 of the element
          IG   = innate group members (set of PE); violet = Violet shard ELE bonus (0 if none)
  output: seq (ordered, ≤ 4 distinct PE), groups {final type t → Grp_t}, ê_p for p ∈ PE

  ê_p ← 0 for every p ∈ PE;  seq ← []
  for c in Cset (in order):
      ê_{c.element} ← ê_{c.element} + c.value
      if c.element ∉ seq: append c.element to seq          # first occurrence fixes the position;
                                                             # a later mod of the same element only adds value
  ê_ELE ← ê_ELE + violet
  for p in [HEA, COL, ELE, TOX]:                             # HCET
      if p ∈ IG and p ∉ seq: append p to seq                 # innate primaries last; an innate primary already
                                                             # in seq was pulled forward by a mod of its element
  remove from seq every p with ê_p = 0 and p ∉ IG            # only inactive contributions: no part in the pairing
  groups ← {}
  for k = 0, 2, 4, …  while k < len(seq):
      if k + 1 < len(seq): groups[COMBINE(seq[k], seq[k+1])] ← {seq[k], seq[k+1]}
      else:                groups[seq[k]] ← {seq[k]}         # odd leftover stays a primary

  COMBINE: {HEA,COL}→BLA  {HEA,ELE}→RAD  {HEA,TOX}→GAS  {COL,ELE}→MAG  {COL,TOX}→VIR  {ELE,TOX}→COR
```

Sources: pairing in sequence order, "each new primary combines with the next uncombined primary" (`F:core` §5.2
rules 1-2; `W:Damage` § Modding line 201: an Electricity weapon (Prova, Lecta) with Cold, Toxin and Heat in slots 1-3
gets Viral (Cold + Toxin) and Radiation (Heat + Electricity); the U11 developer note in § Patch History, lines
871-877, gives the same rule: Cold, Toxin, Fire, Electric → (Cold + Toxin) and (Electric + Fire)); first occurrence
(`W:Damage` line 193: "the first position that element is placed in establishes its hierarchy"; line 195: Thermite
Rounds before Hellfire; `W:Calculating_Bonuses` line 234); pulled forward ("putting Stormbringer on the top left slot
of an Amprex will change the position of its innate Electricity … to first", `W:Damage` line 195); innate last and
HCET (4.10.2); combined primaries "no longer deal their component damage or procs" (`F:core` §5.2 rule 8). The
algorithm reproduces all 48 cells of the wiki's HCET priority table (TV-01-23) and the wiki's worked combinations
(TV-01-03, TV-01-08, TV-01-09).

Notes:

- Tau and the combined physical types stand outside this algorithm. E-1.16 uses the same slot positions, but for the
  order of the physical mods, and neither step changes the result of the other.
- Four primaries give at most two combined elements; more elemental types only come from innate secondaries and
  non-combining sources (`W:Damage` § Possible Combinations lines 211-212).
- Two innate primaries with no mod element between them combine with each other (Tenet Glaxion Cold + Heat valence →
  Blast, TV-01-07); "both behave as innate elements and combine with each other" (rendered Kuva/Tenet pages).
- A mod-made secondary of the same type as an innate secondary (or as a non-combining secondary) is the same damage
  type and adds to it (E-1.9). This is how per-type damage vectors work and matches the wiki's quantization wording
  "90 % modded Radiation combined with 90 % of Smite Infusion … count … as a sum of their final element (180 %
  Radiation)" (`W:Damage/Calculation` line 118); the Tenet Detron case itself is not stated anywhere (`F:core` §5.2,
  UNVERIFIED, OQ-105; TV-01-05, TV-01-31).

### 4.12 Composition ratios

**Tau step.** It runs after the physical step and before everything in E-1.9.

```text
E-1.16 Tau step (per attack, on that attack's own base types; per stance hit and state like E-1.9)
  T      = Σ active Tau bonuses                                          (sum_tau, Table 4.10-B)
  O_phys = physical types named by an active physical mod or a riven physical row, in slot order (positions 0-8 of
           4.10.1); inside one mod, or one riven, the last listed line first; only the first occurrence of a type counts
  p      = the first type t in O_phys with B'_t > 0 and 1 + P_t > 0          (none: no combination)
  c      = BIN, MAR, REN for p = IMP, PUN, SLA                               (BP-25 `tau_combination`)

  T > 0 and p exists :  comb_c = phys_p + B'_TAU/B' + T ;   phys_p ← 0 ;   tau = 0
  otherwise          :  comb_c = 0 for every c ;            tau = B'_TAU/B' + T
```

- **The sum is plain.** "The resulting damage amount of a combined type is simply the sum of those 2 damage types": 20
  Impact and 190 Tau give 210 Bind (`W:Damage/Tau_Damage` §Damage Type Combinations). At most one combined type exists
  per attack; the other physical types stay separate. phys_p holds the physical mods and the stance bonus of E-1.6.
- **What makes a type eligible.** A physical type combines only "if an IPS damage type is present (non-zero), the amount
  was modified by mods, and it is in the correct position if multiple IPS types were modded for" (same section). An
  Impact valence alone "is NOT sufficient"; with an Impact mod beside it, it is. A physical bonus from a stance combo, a
  perk or a buff is no such mod and names no type (for perks and buffs a Decision, UNVERIFIED, OQ-126).
- **Negative bonuses.** A riven curse names its type too, but the type combines only while its total bonus stays above
  −100 % ("provided the curse's effect does not exceed 100%", `W:Damage/Bind_Damage` §Tips). The Update 45 curses of a
  3+1 riven go below that (EC-01-08), so they need an offsetting mod (TV-01-50).
- **Order inside one mod.** The last listed line counts first: with Rending Strike (Slash, then Puncture), Sensate
  Strike and Heavy Trauma from left to right, "Puncture will be combined into Marrow" (`W:Damage/Tau_Damage`; TV-01-48).
- **Per attack, never per weapon.** Each attack and each radial child decides on its own base types: with Sensate Strike
  and Rending Strike, Deconstructor "will inflict Impact + Tau, Marrow, and then Rend in sequence" (`W:Deconstructor`).
- **An absent first type is skipped.** The same Deconstructor example shows it: Rending Strike gives O_phys = [PUN, SLA],
  each shot has one physical type, and the Slash shot, which has no Puncture, still makes Rend. So a named type with
  `B'_t = 0` leaves its place to the next one (TV-01-49 (d)).
- **UNVERIFIED** (OQ-126, IGT-08): that two physical rows of a riven count bottom-up like its elements; that the next
  type also takes over when the first one is present but its total bonus is at or below −100 % (the alternative: nothing
  combines); that innate Tau joins the sum (no weapon has both today: only Haalvu has Tau, and no physical damage); that
  an exilus mod counts at position 8 (no exilus mod gives weapons a physical bonus today).
- **Side effects** (AC-21). A combined type is a damage type of its own, so whatever reads the plain type loses it: Bind
  does not trigger Shattering Impact (`W:Shattering_Impact` §Notes; `05` §9.4), the faction modifier of the physical
  part and of Tau is gone (`05` §5.1, IGT-05), and a build whose Slash merges into Rend rolls no Bleed. Forced physical
  procs do not combine and stay what they are (`W:Damage/Tau_Damage`; `02`). Melee Influence spreads none of Tau, Bind,
  Marrow and Rend (`04`).
- **Override.** The rule always answers, so BP-25 has no fixed default. A user's choice replaces p, not the sum; a type
  with `B'_t = 0` cannot be chosen (Decision).

```text
E-1.9  Composition r_t of attack a (one stance hit, one target layer, one state of the conditional contributions)

  for t ∈ IPS:                 r_t = phys_t + PT_t                          (E-1.6 after E-1.16; PT_t from E-1.7)
  for t ∈ {BIN, MAR, REN}:     r_t = comb_t                                 (E-1.16)
  Reactive Storm (Desert Wind, conversion target w_RS from Table 4.10-A; skipped when w_RS = IMP):
                               η_{w_RS} ← η_{w_RS} + r_IMP ;  r_IMP ← 0
  for every group Grp_t:       r_t ← r_t + Σ_{p∈Grp_t} ( B'_p / B' + ê_p )
  for t ∈ SE ∪ {VOI, TRU, CIN, FIN}:   r_t ← r_t + B'_t / B'                          (innate secondaries etc.)
  r_TAU = tau                                                                         (E-1.16)
  for every type t:            r_t ← r_t + η_t                                       (4.10.3 incl. Unairu on IMP)

  E_t = Σ_{p∈Grp_t} ê_p + η_t    for elemental t          (overview `sum_elem`)
```

- Every primary with `B'_p > 0` is in seq (4.10.2), so its innate base always joins the final type it ends in.
- Reactive Storm: "Only Desert Wind's Impact damage is altered … Melee Impact mods such as Primed Heavy Trauma,
  increase the amount of altered elemental damage, but do not retain an Impact damage type"; "Damage remains Impact
  … while Overguard is present" (`W:Reactive_Storm` lines 28-45); the weakness is fixed per health type, "never
  choosing a Physical Damage type" (line 56). The converted amount is the whole r_IMP that the
  physical and Tau steps leave (Phoenix Talons share included, Unairu Impact not): Decision, UNVERIFIED (OQ-116).
  Impact merged into Bind has left r_IMP and is not converted (4.10.4).
- A non-combining primary whose element was combined elsewhere stays a separate type (Venom Dose example: 100 Impact
  + Infected Clip + Venom Dose at 110 % → "100 Impact, 90 Toxin, and 110 Corrosive", `W:Venom_Dose` line 35;
  TV-01-19).
- Negative r_t (physical bonus below −100 %) are kept (EC-01-08).

### 4.13 Quantization

```text
E-1.10 Quantization (ST-3), once per final type t of the attack instance, f64:
         q_t = 0                                         if r_t = 0
         q_t = sign(r_t) · floor(|r_t| · 32 + 0.5) / 32  otherwise
       Σq = Σ_t q_t                                      (comp_sum_q)
       quantized damage of type t before the remaining multipliers:  q_t · Y0      (Y0 from E-1.11)
```

Source: `W:Damage/Calculation` § Quantization lines 12-40 ("round to the nearest multiple of 1/32nd of their
attack's base damage"; `Scale = Modded Base Damage / 32`; `x = Total Damage Type Value / Modded Base Damage`;
`Quantized(x) = sign(x) × floor(|x| × 32 + 0.5) / 32`; negative values: "the same operation is applied to the
absolute magnitude before restoring the sign"). Grid: 1/32 since U40, "(Undocumented) Damage Quantization changed
from 1/16 to 1/32" (`W:Damage` patch history line 603; `F:core` §14). Independent confirmation: the CO catalogue
row for Zhuge Prime's arrow (listed 50) gives the "real in-game value 48.4375 for both the base damage and aptitude
damage" (`W:Condition_Overload_(Mechanic)` line 371); 1/32 reproduces 48.4375 = 50 × 31/32 exactly, 1/16 and no
quantization both give 50 (TV-01-04).

What the scale is:

- The scale is the attack's modded base damage per pellet divided by 32: `B'·(1 + A)/32` in HP. In ratio space the
  grid is 1/32 with denominator B'. B' includes the Strength scaling, the progenitor bonus and the Incarnon flat
  (Decision of overview CD-02 and OQ-002, kept).
- A combined type of E-1.16 is one final type and is rounded once, on the sum (inferred from the page's sentence on
  summed elements, `W:Damage/Calculation` line 118). Tau bonuses do not change the scale either.
- Elemental and physical bonuses do not change the scale ("Elemental and Physical bonuses do not affect the scale",
  `W:Damage/Calculation` line 114); elements use the full base and are rounded on the same grid (line 117).
- The base-damage bucket A, the CO term, faction F, `G`, `G_F`, body part, crit and every enemy-side term are
  outside (overview CD-02). "Get Scale → Quantize Physical and Elemental Damage → Add quantized values → Apply all
  other multipliers" (`W:Damage/Calculation` § Summary lines 237-242). The page's UpdateMe conflict (multipliers
  "only multiply final quantized values" vs "multiply both numerator and scale") gives identical numbers for any
  multiplier that scales every type equally (`F:core` §14).
- The CO term is multiplied by the quantized composition (overview E-12: `W_t = q_t·Y`): the Zhuge Prime row
  above shows the aptitude part is quantized identically to the base part.

Does the Incarnon flat change it? Under E-1.3 `B'_t/B' = (Bw_t + V_t)/B_ref` for every t, every term of E-1.6 to E-1.9
is a ratio to B', and Phoenix Talons weights scale uniformly, so **every r_t and q_t is identical with and without X**
(and X_a, which enters after ST-3); X only enlarges B' and hence Y (TV-01-14: Furis Σq = 85/32 with X = 0 and X = 28;
TV-01-34). The choice "X inside the scale" is observable only if the real split is not proportional (OQ-030) or if
elemental bonuses apply to a base that excludes X (OQ-102).

Further rules:

- Each attack has its own scale; stance hits with different `S^phys_t` and target-dependent conversions are quantized
  separately (4.1). Merged beams (CD-10) are quantized per beam before merging.
- DoT seeds use the unquantized Y (E-13), extra hits use the quantized parent hit and are not quantized again
  (overview CD-02).
- Ties at exactly `k + 0.5` round away from zero (TV-01-17). The engine evaluates `floor(abs(r) * 32.0 + 0.5)` in f64
  with r_t computed in the order of E-1.9; whether the game rounds in f32 is open (OQ-107).
- Hitscan weapons do not quantize against Object health (Nullifier bubbles, Tornado), projectiles do
  (`W:Damage/Calculation` § Trivia line 245); Object targets are out of scope (EC-01-11).

### 4.14 Base scalar part handed to `04`

```text
E-1.11 Y0 = B' · max(0, 1 + A) + X_a                           mproj_mode = standard (every gun attack, normal melee)
       Y0 = B' · max(0, 1 + A_m) · max(0, 1 + A_w)             two_bucket
       Y0 = B' · max(0, 1 + A_m + A_w)                         single_bucket
       Y0 = B' · max(0, 1 + A_w)                               universal_only
```

X_a (E-1.3) is 0 except for a flat source with BP-08 `after_damage_mods`; no source of this kind exists for melee
projectiles. As part of Y0 it is multiplied by G_F and, on `multiplying` attacks, by the CO factor (Decision,
UNVERIFIED, OQ-128). The other values of BP-09 are `04` §3.4's; `no_base_mods` sets A = 0 (section 4.3).

`04` builds the overview's E-11 (overview §3.3) from Y0 (`04` E-4.3): `none`: `Y = Y0·G_F`; `multiplying`: `Y = Y0·(O +
ρ_co·C)·G_F` (ρ_co = 1 except catalogue rows: Tenet Agendus heavy waves 0.2); `adding`: `Y = Y0·G_F·O + B_co·C`, with
`B_co = ρ_co·B_ref` (B_ref excludes the flat X) or the catalogue's fixed `B_co^abs` on `co_ref = fixed` rows (`04`
§2.6), and O the product of the multipliers in the attack's `co_omit` set, 1 for an empty set; then `Y ← max(0, Y)`.
Pellets that multishot adds use the attack's own values unless field BP-19 names a donor record (Tenet Detron). Melee
stance and heavy hits evaluate the same forms with the stance-scaled `B'_j`, `B_ref,j` of `07` E-7.20 / E-7.20b, and the
adding term also carries r_in (overview §3.3, `04` E-4.6). On `two_bucket` attacks the adding CO term sits inside the
melee factor (`04` E-4.5), `Y = [B'·max(0, 1 + A_m)·G_F + B_co·C]·max(0, 1 + A_w)`, so it uses the two clamped factors
separately (`04` E-4.5 writes the same clamped factors); the partition of A into `A_m` and `A_w` is `04` §3.4's (section
4.8). The clamp at 0 is a Decision for builds whose base-damage bucket is below −100 % (EC-01-09, TV-01-29), UNVERIFIED
(OQ-106); it applies to every factor of the forms above. The overview's E-11 adopted it (2026-11-24, section 9 note 5),
together with the final `Y ← max(0, Y)` (Decision, UNVERIFIED, OQ-106).

### 4.15 Faction bucket F

```text
E-1.12 F(f) = Σ_{s ∈ active faction sources} value_s · [faction_group(f) ∈ applies_to(s) or s is universal]
       additive; negative riven values allowed; f = the target's affiliation (05 `faction`)
       faction_group = the enemy's `faction_mod_group` if its record has one, else Table 4.15-C
       weapon-side factor at ST-5: (1 + F(f))     (03 applies it again to DoT, 04 to extra hits)
```

Members (Table 4.15-A) and applicability (Tables 4.15-B, 4.15-C). Faction mods are a "total damage multiplier",
"x1.05 per rank, up to x1.30 for regular mods and x1.55 for Primed ones" (`W:Faction_Damage_Bonus` lines 1, 6): bonus
value 0.30 / 0.55 at max rank. Values per rank, and the Flawed variants (rank 3: Flawed Bane and Flawed Expel ×1.10,
Flawed Cleanse ×1.12, Flawed Smite ×1.20, `Module:Mods/data`), come from the data, not from this document. A riven
faction stat displayed as `×(1 + v)` has bonus v, which may be negative (`F:mods` §8.3: ×0.71-×0.76 on 2+1 rivens).

Table 4.15-A. Members of F.

| Source | Value | Source of membership |
|---|---|---|
| Bane (rifle), Cleanse (shotgun), Expel (secondary), Smite (melee) of Corpus, Grineer, Infested, Orokin, The Murmur, their Primed and Flawed variants | data per rank (0.30 / 0.55 at max rank) | `W:Faction_Damage_Bonus` lines 6, 10-139 |
| Sacrificial Steel and Sacrificial Pressure (Sentient part; set bonus scales it, values `04`) | per `04` §5.13 | `W:Faction_Damage_Bonus` lines 6, 99-100; `W:Sacrificial_Pressure` ("Similar to other Faction Damage Mods") |
| Kinbound Hornet Strike and Kinbound Gunslinger (secondaries, Sentient part) | +0.33 each at rank 10; with both equipped the set changes the values: `04` §9 owns the pair (AC-13) | `W:Faction_Damage_Bonus` §Mechanics; `W:Kinbound_Set`; `Module:Mods/data` ("x1.33 Damage to Sentients"). Set membership comes from WFCD `modSet`; the wiki module has no set field on them (AC-12) |
| Paracesis innate Sentient bonus (ranks 31-40, up to 0.60) | per `04` §5.13 | `W:Faction_Damage_Bonus` line 146; `W:Paracesis` line 15 ("stacks additively … with Roar and the Sacrificial Set") |
| Riven faction stats: Grineer, Corpus, Infested; spliced Orokin, Scaldra, Techrot | v (base 0.45 × formula) | `W:Faction_Damage_Bonus` lines 148-149; `F:mods` §8.4 |
| Roar (and subsumed Roar) | 0.50·Str (0.30·Str), value final per T-13; at most one Roar source: the strongest overwrites (`04` §5.6, EC-04-93) | `F:buffs` §1.1; `W:Universal_Weapon_Bonuses` § Faction Damage Bonus |
| Damage Blessing (True Master's Font) | 0.25 | `W:Faction_Damage_Bonus` line 147 |
| Summoner's Wrath (aura) | per `04` §5.13 | "additive to Faction Damage Bonuses" (`W:Summoner's_Wrath` line 29); companion and summon damage only, so in this engine only companion robotic weapons ("additively with ... Roar and Bane melee mods in the case of non-beast companions with melee weapons", §Notes, rev 2831455; OQ-114, closed) and, once SPEC-22 has written their rules, beast claws |

Table 4.15-B. Which source group applies to which target faction (overview §2.2 factions).

| Source group | Applies to | Does not apply to |
|---|---|---|
| Grineer mods, riven Grineer | Grineer, Kuva Grineer | Orokin (Corrupted), Narmer, Scaldra |
| Corpus mods, riven Corpus | Corpus, Corpus Amalgam | Orokin (Corrupted), Narmer |
| Infested mods, riven Infested | Infested, Infested Deimos | Techrot, Narmer |
| Orokin mods, riven Orokin (spliced) | Orokin (Corrupted) | Anarchs; Zariman (Decision) |
| Murmur mods | Murmur | — |
| Sacrificial set and Kinbound mods (Sentient part), Paracesis | Sentient, Fornax Drowners; by override Wolf of Saturn Six and Shadow Stalker | Corpus Amalgam, Narmer, the Profit-Taker Orb; Sump Dazannah |
| riven Scaldra (spliced) | Scaldra | — |
| riven Techrot (spliced) | Techrot | — |
| Roar, Damage Blessing, Summoner's Wrath (universal) | every faction | — |

Table 4.15-C. `faction_group(f)` for each of the 19 factions of overview §2.2.

| Target faction f | `faction_group(f)` | Sources that apply besides the universal ones |
|---|---|---|
| Grineer, Kuva Grineer | Grineer | Grineer mods, riven Grineer |
| Corpus, Corpus Amalgam | Corpus | Corpus mods, riven Corpus |
| Infested, Infested Deimos | Infested | Infested mods, riven Infested |
| Orokin (Corrupted) | Orokin | Orokin mods, riven Orokin |
| Sentient, Fornax Drowners | Sentient | Sacrificial set, Kinbound mods, Paracesis |
| Murmur | Murmur | Murmur mods |
| Scaldra | Scaldra | riven Scaldra |
| Techrot | Techrot | riven Techrot |
| Narmer, Anarchs, Zariman, Sump Dazannah, Stalker, Tenno, Neutral | none | — |

**Per-enemy override.** The group follows the affiliation except where the enemy's record carries the field
`faction_mod_group` (enemy data, `05`). Two enemies have it today, both with the value Sentient: **Wolf of Saturn Six**
(affiliation Neutral) and **Shadow Stalker** (affiliation Stalker). "Sentient Faction Mods do work against the Wolf of
Saturn Six and Shadow Stalker, who respectively belong to the Wild and Stalker factions" (`W:Faction_Damage_Bonus`
§Mechanics; AC-12). The other Stalkers keep "none". TV-01-58.

Sources: "Grineer, Corpus, and Infested Faction Mods have no effect on their Corrupted or Narmer counterparts … Infested
Faction Mods have no effect on Techrot. Grineer, Corpus, Infested, and Sentient Faction Mods do apply to Kuva Grineer,
Corpus Amalgam, Infested Deimos, and Fornax Drowners enemies, respectively" (`W:Faction_Damage_Bonus` §Mechanics;
`W:Fornax_Drowners` §Notes says the same of the Drowners; `F:addmul` §3); "Currently, Narmer, Scaldra, Techrot, Anarchs,
Sump Dazannah, Stalker, and Wild lack any faction mods" (same section), so no bane mod reaches Scaldra or Anarchs
(Scaldra and Techrot only through spliced riven stats); faction bonuses apply to "all enemy types of the corresponding
Faction, including Bosses" (line 1). Zariman is in neither list: Decision, no bane mod applies (UNVERIFIED, OQ-113). The
Zariman row is reachable only if `05`'s affiliation mapping produces Zariman: today `05` §4.2 maps `General.Faction`
"Unknown" (Thrax, Void Angels) to Neutral and only their `damage_faction` is Zariman, so Table 4.15-C gives "none" for
them either way. Stalker, Tenno and Neutral targets only receive the universal sources, except the two enemies with an
override.

Further rules:

- Riven faction and bane add in one sum (`W:Faction_Damage_Bonus` §Other Sources, rev 2838941; overview OQ-019, closed).
- F is weapon-side: it applies on every layer, overguard included, and to direct and radial instances alike.
  Decision, UNVERIFIED: no game source states it (`F:enemy` §5 only says that faction *type* modifiers φ do not apply to
  overguard). Settling test in OQ-113.
- The faction used here is the target's affiliation (`faction` in `05`'s data), not its `FactionDamageOverride`
  (which selects type modifiers and the weakness map of 4.10.4) and with the per-enemy `faction_mod_group` before it:
  Decision, UNVERIFIED (OQ-113).
- Not in F: Mecha Empowered and Vauban passive (they behave like faction on DoT but are `G`/`M_dot`, `04`), target
  vulnerabilities (`04`/`05`), riven "Weak Point Critical Chance" (relative crit chance, `02`; D-010).

### 4.16 Composition under conditional contributions (EV evaluator)

The composition is not linear in its conditional inputs: the presence of a combining primary decides the pairing
(E-1.8) and every value goes through the rounding of E-1.10. `08` E-8.15 applies state distributions to "effects that
feed a nonlinear stage"; ST-2 and ST-3 are such a stage for every conditional contribution that enters them.

```text
E-1.14 Composition under conditional contributions
  S     = the conditional contributions entering ST-2 (element contributions of 4.10, P_t and T entries, Phoenix Talons,
          Proton Snap and other conditional mods) whose state is not a point mass in the current T-02 mode
  state = for each member of S: inactive, or active with stack count m (value v·m); joint states independent
          across effects (08 assumption A-6); probabilities from 04 / 08: class (b) under simulated: E-8.15 state
          distribution; class (c) or (u) under simulated: active at v·m_e with probability u_e, inactive otherwise
          (Decision: the uptime is a time fraction of the full-value state); all_max and none: point masses
  comp(σ) = E-1.6 to E-1.10 and E-1.16 evaluated with the contributions active in joint state σ
  EV    : E[q_t] = Σ_σ P(σ)·q_t(σ); every consumer that is nonlinear in q (02 proc weights w_s = q_s/Σq, the
          enemy-side per-type floor of 05) uses Σ_σ P(σ)·f(q(σ)); quantities the same effects feed in other buckets
          (A, SC_rel, …) are taken from the same state σ
          exact when the joint state count is ≤ 64 (Decision); otherwise the combining primaries of S are enumerated
          as active / inactive with value E[v | active], every other member of S enters with its expected value
          (q(E[r]) for those types), and comp_approx = true
  MC    : the live state before the instance (CD-04 step 1); no averaging
  window mode: 08 evaluates E-1.14 with the state distribution at each evaluation time τ
```

The point value `u_e·v·m_e` that `08` uses for class (c) effects elsewhere MUST NOT be used for a combining primary: a
value of `u·v > 0` would make the element take part in the pairing at all times (4.10.1) and give the wrong pairs and
weights (TV-01-28: Proton Snap at u = 0.5 gives VIR 45/32 + HEA 29/32 by the point value, but VIR 30.5/32 +
HEA 14.5/32 + BLA 29/32 in expectation). `08` §5.10 adopted this rule (section 9 note 10); OQ-121 holds the
approximation threshold.

---

## 5. Worked example

Checked with `python3`. Tenet Glaxion "Normal Attack" (Cold 34 per tick, `Module:Weapons/data/primary`), Heat
valence 60 %, slot 0 Infected Clip (Toxin +0.90), slot 1 Serration (A = 1.65), one Tauforged Violet shard alone
(ELE 0.45 + 0.15 × 1 = 0.60), target Corpus with Primed Bane of Corpus (F = 0.55). Slots are numbered 0-7 as in
section 4.10.1.

1. E-1.1 to E-1.4: Bw_COL = 34; V_HEA = 0.60 × 34 = 20.4; X = 0; B' = B_ref = 54.4.
2. E-1.8: combining contributions: TOX (slot 0). Innate group: HEA (valence), COL (innate), ELE (Violet); HCET order
   HEA, COL, ELE. seq = [TOX, HEA, COL, ELE] → groups GAS = {TOX, HEA}, MAG = {COL, ELE}; ê_TOX = 0.90, ê_ELE =
   0.60. This is the example of `W:Violet_Archon_Shard` line 43 ("Toxin combines with Heat first to give Gas. Then
   Cold … and finally Electric, which combine to make Magnetic").
3. E-1.9: r_GAS = 20.4/54.4 + 0.90 = 1.275; r_MAG = 34/54.4 + 0.60 = 1.225.
4. E-1.10: q_GAS = floor(40.8 + 0.5)/32 = 41/32 = 1.28125; q_MAG = floor(39.2 + 0.5)/32 = 39/32 = 1.21875; Σq = 80/32
   = 2.5 (here equal to Σr).
5. E-1.11: Y0 = 54.4 × 2.65 = 144.16. Per type before faction: GAS 184.705, MAG 175.695 (Σ 360.4).
6. E-1.12: F = 0.55 (Corpus mods apply to Corpus) → GAS 286.29275, MAG 272.32725, Σ 558.62 per tick (non-crit, no
   CO, `G = G_F = 1`, body hit).
7. E-1.15: `elem_dot_sum` TOX 0.90, ELE 0.60 (Violet, `dot_scaling` Decision), HEA 0 (the valence is base damage).

---

## 6. Edge cases

Every exception and quirk found in the research files that touches this document's scope. "Out of scope" items name
their owner.

| ID | Rule | Source |
|---|---|---|
| EC-01-01 | Quantization grid is 1/32 (since U40, undocumented change); 1/16 values in older research are obsolete. | `W:Damage` line 603; `F:core` §14; TV-01-04 |
| EC-01-02 | Tiny types round to 0 and vanish (Nagantaka Prime Impact r = 0.01 → q = 0); `02` must not give them proc weight (D-024). | `W:Damage/Calculation` lines 120-131; TV-01-03 |
| EC-01-03 | Galatine Impact (2.5 %) quantizes to 1/32 on the 1/32 grid, not to 0: the wiki trivia "quantization of the Impact damage value to 0 … cannot trigger Shattering Impact" predates U40 (0 only on the 1/16 grid). Engine: 1/32 rule. | `W:Damage/Calculation` line 246; TV-01-16; OQ-112 |
| EC-01-04 | Quantization gains or loses damage per type; Σq ≠ Σr (Braton Prime +0.45 %, Zhuge Prime −3.1 %). The engine never renormalizes Σq. | `W:Damage/Calculation` line 47; TV-01-01, TV-01-04 |
| EC-01-05 | A final type fed by several sources (two primaries, mod + non-combining, innate + mod-made) is summed first and quantized once. | `W:Damage/Calculation` line 118 |
| EC-01-06 | Elemental and physical bonuses do not move the scale; A, CO, F, G, G_F, crit, body part and enemy side are outside. | CD-02; section 4.13 |
| EC-01-07 | The CO part of an Adding attack is multiplied by the quantized composition (both parts 48.4375 on Zhuge Prime). | `W:Condition_Overload_(Mechanic)` line 371; TV-01-04 |
| EC-01-08 | A physical bonus below −100 % is an ordinary riven outcome since Update 45: the coefficient of Impact, Puncture and Slash is 0.02 on every weapon class (`04` §8.3, AC-06), so a physical curse is −145.8 % to −178.2 % on a 3+1 riven and −96.2 % to −117.6 % on a 2+1 riven. It makes r_t negative unless a mod offsets it, and q_t keeps the sign (wiki rule). The type gets no proc weight (`02` E-2.13: q⁺ = max(0, q)) and cannot make a combined type (E-1.16). Whether it lowers the hit total is stated nowhere: it subtracts (UNVERIFIED, OQ-106, IGT-33); the alternative, count as 0, is entry `negative_types` of T-44. | `W:Riven_Mods`; `W:Damage/Calculation` lines 26-40; D-103; TV-01-18, TV-01-36, TV-01-50 |
| EC-01-09 | `1 + A ≤ 0` (large negative riven Damage without damage mods): Y0 = 0 (Decision, UNVERIFIED); on melee projectiles each factor of E-1.11 is clamped. | E-1.11; OQ-106; TV-01-29 |
| EC-01-10 | Exact ties `k + 0.5` round away from zero. | E-1.10; TV-01-17 |
| EC-01-11 | Hitscan does not quantize against Object health; Object targets are out of scope (single enemy target). | `W:Damage/Calculation` line 245; overview §1.2 |
| EC-01-12 | DoT ticks are not quantized (`03`); extra hits are not re-quantized (`04`). | CD-02; `W:Damage/Calculation` line 617 |
| EC-01-13 | Zero-sum attacks in `Module:Weapons/data`: Simulor and Synoid Simulor "Orb Launch" (`{ Impact = 0 }`) have no composition and are excluded; the 21 kitgun placeholder attacks of `Module:Weapons/data/modular` are never read (`06` assembles kitguns). Any other zero-sum attack is a data error. Haalvu is not empty (Tau 33 and 34). | section 4.2; `python3` scan of the cached modules |
| EC-01-14 | Progenitor: % of the attack's listed total; base damage for A, elements, quantization scale, CO base and Phoenix Talons; primary e_v in the innate group (HCET); MAG/RAD valence are innate secondaries; IMP valence is physical (Impact mods and Phoenix Talons weights apply, even on an elemental-only attack); same type as an innate type adds. | section 4.5; `F:mods` §10 ("Impact valence … scales like a base-damage addition"); TV-01-30 |
| EC-01-15 | Progenitor falls off linearly 100 % → 0 % over the weapon's falloff range (`06`, using `progenitor_total`). | rendered Kuva/Tenet pages; `F:weapon` §10.2 |
| EC-01-16 | Progenitor on AoE children and slams: applied (Decision, UNVERIFIED). | OQ-111 |
| EC-01-17 | Valence fusion rounding (down to 0.1 %, ≥ 58 % → 60 %) and the U42 uniform distribution: input only (`09`). | `F:core` §3.2; `F:mods` §10 |
| EC-01-18 | Valence weapons deal half finisher damage (bug): out of scope here, owner `04`/`07`. | `F:addmul` §9; `F:melee` §8 |
| EC-01-19 | Two innate primaries (weapon + valence, or + Violet, or Chromatic Blade + valence) go after all mods in HCET order and combine with each other when no mod element intervenes. | `W:Damage` line 191; TV-01-07, TV-01-23 |
| EC-01-20 | A mod of the same element as an innate primary pulls the innate element to the mod's position (Amprex + Stormbringer). | `W:Damage` line 195; TV-01-09 |
| EC-01-21 | A repeated element keeps the position of its first occurrence; all its values add (Thermite Rounds before Hellfire). | `W:Damage` lines 193, 195; TV-01-11 |
| EC-01-22 | Riven elements bottom-up: a mod before the riven combines with its last-listed element; a mod after combines with the first-listed one only if the riven has 1 or 3 elements (with nothing unpaired before it); the valence element behaves like a mod after the riven. | `W:Riven_Mods` lines 1527-1530; TV-01-08 |
| EC-01-23 | Innate secondaries (Ogris/Penta Blast, Stug Corrosive, Nukor/Detron Radiation, MAG/RAD valence) never break up and never absorb a primary (Tenet Detron + Electricity valence keeps Electricity separate); a mod-made secondary of the same type adds to them (UNVERIFIED, OQ-105). | `W:Damage` line 205; TV-01-05, TV-01-06, TV-01-31 |
| EC-01-24 | Attacks with an innate primary and an innate secondary (Arquebex and Afentis Prime radial, Mandonel charge): the primary is in the innate group, the secondary stays. | `Module:Weapons/data` scan; E-1.8 |
| EC-01-25 | Combined primaries vanish as damage and as proc types; at most two combined elements come from four primaries. | `F:core` §5.2 rule 8; `W:Damage` line 212 |
| EC-01-26 | Exilus slot is position 8 (after slot 7): Decision; no current exilus weapon mod adds an element. | 4.10.1; overview OQ-024; TV-01-10 |
| EC-01-27 | Primary elements from an innate weapon passive (Dual Toxocyst's Frenzy, +1.00 Toxin for 3 s after a headshot; combines, `W:Dual_Toxocyst` §Notes), an Incarnon perk (Dual Toxocyst's Neurotoxin, +0.70 Toxin for 3 s after a headshot; that it combines is UNVERIFIED, IGT-82) or a weapon arcane (none today) sit at position 9, warframe-arcane elements (Theorem Demulcent) at position 10, both after the exilus and before the innate group: Decision. | 4.10.1; OQ-104, OQ-119; TV-01-38 |
| EC-01-28 | Violet shard Electricity combines, from the innate group (HCET), merges with an innate Electricity, is pulled forward by an Electricity mod, is additive with Stormbringer, and its per-shard step counts the shard itself; mixed normal and Tauforged shards sum per shard. | `W:Violet_Archon_Shard` lines 36-43; `F:buffs` §5; TV-01-07, TV-01-32 |
| EC-01-29 | Non-combining sources (augments since U38, decrees and Saya's Visions since 37.0.7, buffing-field elements, Nourish, Valence Formation, Venom Dose, Smite Infusion, Plunder, Melee Exposure, Crucible Overflow, Unairu Impact, Sentient Incision, Reactive Storm, Arcane Thermodynamic, riven spliced and secondary-element mods, `heatAdd`) are added to their own type after combination; a non-combining primary stays separate even when the same element from mods was combined. | 4.10.3; TV-01-19 |
| EC-01-30 | Thermal Transfer: one field gives its own primary; both fields give one Blast equal to the sum; never combines with weapon elements; not on exalted weapons. | `W:Thermal_Transfer` lines 26-29; D-107; TV-01-33 |
| EC-01-31 | Electric Shield ELE stacks +0.5 per shield passed (crit part does not stack, `02`), not Strength-scaled, and does not raise Electricity DoT; Conductive Sphere adds ELE and ELE status damage; Sentient Incision does not scale status damage (`dot_scaling` false). | `W:Electric_Shield` lines 16-18; `F:buffs` §1.12; `W:Sentient_Incision` line 46 |
| EC-01-32 | Unairu Initiative Impact is added like an element (total base), also on weapons with no Impact; the in-game UI shows 25 % per order, the real value is +1.0 per order on weapons; Impact mods do not scale it (Decision, OQ-108). | `W:The_Perita_Rebellion` lines 128-131; TV-01-20 |
| EC-01-33 | Physical mods do nothing for a type the attack lacks (Amprex + Fanged Fusillade); Unairu is the only way to add Impact to such an attack. | `F:core` §1 |
| EC-01-34 | Stance physical bonuses multiply with physical mods and differ per stance hit: composition and quantization per hit. | `F:melee` §2.1; E-1.6; TV-01-26 |
| EC-01-35 | Phoenix Talons: 0.3·B' (elements included) added to the physical types, weighted by modded physical values including the stance bonus of the hit (negative values weigh 0), after physical mods; nothing for attacks without physical damage and for Void; applies to exalted weapons and Necramechs, not abilities. | `W:Focus/Madurai` lines 28-36; TV-01-12, TV-01-13, TV-01-26, TV-01-36 |
| EC-01-36 | Exalted weapons: three Strength models per Table 4.3-A; rank scaling below rank 3 (model 1 by `s_r/s_3`, models 2 and 3 by m_r, p_r); Garuda Talons are not Strength-scaled; Strength is the summoning ability's at the caster. | section 4.3; TV-01-13, TV-01-24, TV-01-25, TV-01-37 |
| EC-01-37 | Chromatic Blade: Exalted Blade's physical base becomes one primary (Excalibur's primary emission colour; secondary emission and energy colours have no effect), which combines with modded elements as an innate element; physical mods and Phoenix Talons then do nothing; slams unaffected (listed as a bug). | `W:Chromatic_Blade` lines 29-44; TV-01-13 |
| EC-01-38 | Reactive Storm: only Desert Wind's Impact (after Impact mods) converts to the target's fixed weakness element (keyed on `damage_faction`: Thrax → COR), non-combining; stays Impact while overguard is present or against enemies without a health type; does not follow Sentient adaptation; Impact merged into Bind is not converted. | `W:Reactive_Storm` lines 28-46, 56; TV-01-21; D-101 |
| EC-01-39 | Sentient Incision (Venato): +1.2 of the weakness element (Table 4.10-A, keyed on `damage_faction`: Thrax → COR, Corrupted Jackal → MAG); Corrosive while overguard is present ("adapts to Overguard health"); not on Slam and Heavy Slam attacks; never combines (mod description); no element vs unlisted health types (Decision). | `W:Sentient_Incision` lines 29-46; `Module:Mods/data`; D-102; TV-01-27 |
| EC-01-40 | No physical-to-physical conversion mod is computed: the Conclave mods are out of scope (overview §1.3); the beast-claw Conditioning mods are in scope, rules by SPEC-22, not computed until then. The generic conversion hook adds into the target type (D-009). | `W:Comet_Rounds` lines 3, 26; `Module:Mods/data` |
| EC-01-41 | Incarnon flat: per pellet unless BP-06 says otherwise (Okina strikes, Obex, Destreza and most spectral projectiles get none; Stug and the Lato line get it once); condition and variant value `04` §5.12; proportional split (D-005); excluded from the Adding-CO base (`04`); ignores falloff (`06`); ×combo, but neither ×heavy type multiplier nor ×light stance multiplier (BP-07, `07`). | section 4.6; TV-01-14, TV-01-34, TV-01-53, TV-01-54 |
| EC-01-42 | Incarnon "+Y damage on multishot pellets" (Braton Evo II) and Torid Plentiful Mayhem are not base damage (`G`, `04`). | `F:core` §3.1; `F:mods` §9 |
| EC-01-43 | Negative members of A are legal (Anemic Agility, Vile Acceleration, riven curse, the decree Inner Absorption once SPEC-19 has its rule). | `F:core` §2 |
| EC-01-44 | Melee projectiles: `04` §3.4 partitions the active members of A into `A_m` and `A_w` by its M and W lists; E-1.11 clamps each factor. | `F:addmul` §12; `04` §3.4 |
| EC-01-45 | Primary Compression is in A on attacks with BP-03 `additive`, a `G_F` factor on `multiplicative` ones, and nothing on `none`; the mode is per attack, from the imported page table and, for unlisted attacks, the rules of `10` §3.4. Attacks the page calls "Bugged" get no damage bonus. | `W:Primary_Compression`; `04` §3.1; AC-07 |
| EC-01-46 | Heavy-only melee damage (Killing Blow, Melee Assimilation, riven) enters A only on heavy attacks and heavy slams; Tennokai-only damage (Master's Edge; Truth's Flame after a Tennokai kill) only on Tennokai heavies and heavy slams; Arca Titron's Slam Capacitor only on its slams. | `F:melee` §4, §4.2; `W:Master's_Edge` line 28; `W:Arca_Titron` line 30 |
| EC-01-47 | Faction applicability per Tables 4.15-B and 4.15-C (Kuva Grineer, Corpus Amalgam, Infested Deimos, Fornax Drowners yes; Corrupted, Narmer, Sump Dazannah no; Infested not Techrot; Murmur mods work; bosses included); Wolf of Saturn Six and Shadow Stalker take Sentient sources by a per-enemy override. | `W:Faction_Damage_Bonus` §Mechanics; TV-01-22, TV-01-58 |
| EC-01-48 | Riven faction stats are entered as a multiplier (×1.5) and stored as bonus v = 0.5; they can be negative. | `F:mods` §8.3 |
| EC-01-49 | Riven faction and bane are additive. | `W:Faction_Damage_Bonus` §Other Sources (rev 2838941); overview OQ-019 |
| EC-01-50 | F applies on every layer, overguard included (Decision, UNVERIFIED), and uses the target's affiliation, not its type-modifier override (Decision). | 4.15; OQ-113 |
| EC-01-51 | Faction applies twice on DoT and three times on extra-hit DoT: owners `03`, `04` (membership here). | `F:core` §6; `F:addmul` §3 |
| EC-01-52 | Summoner's Wrath is in F for companion damage only, robotic weapons included. | `W:Summoner's_Wrath` §Notes (rev 2831455) |
| EC-01-53 | A conditional combining primary (Proton Snap, Frenzy, Theorem Demulcent) holds its combine position also while inactive, but adds its amount only while active (T-02). It shows only when the weapon has the same element from another mod or innately; without one, the element takes no part while inactive. Conditional non-combining and secondary contributions (Leaded Gas, Biotic Rounds, Melee Exposure, Valence Formation) only change values. MC recomputes the composition when a state changes; EV evaluates it per state (E-1.14), never from a point value. | 4.10.1; 4.16; `W:Proton_Snap` §Notes; TV-01-28, TV-01-70 |
| EC-01-54 | Kitgun grip damage is a per-type vector per chamber; zaw base from `07`; their innate elements (Catchmoon Heat, Plague Keewar Viral) are ordinary innate types. | `F:weapon` §11; `DS:wiki` §3 |
| EC-01-55 | Each attack (AoE child, alt-fire, Incarnon Form) has its own innate elements, base and scale; the same mods produce different final elements per attack. | `F:weapon` §10.1; TV-01-35 |
| EC-01-56 | In scope since 2026-12-29 (overview §1.2), but without a rule here; not computed until the named ticket has written it: flat additions after the base mods (Ballistic Battery, Volt passive, Energy Channel, `F:core` §3.3; decrees Fragile Vanity and Storm Caller; OQ-120, SPEC-15), other decrees and unscheduled attacks (SPEC-19), beast-claw physical conversions (Brute, Disabling, Precision Conditioning; SPEC-22), arch-melee and Necramech weapons, their exalted ones included (SPEC-17). Out of scope (overview §1.3): Railjack turret faction mods. Owned elsewhere: finisher conversion and its "half of elemental and physical" rule (`04`/`07`). Gale Kick (jump kick) is not computed and has no ticket (`W:Gale_Kick`). | overview §1.2, §1.3; `F:core` §3.3; `W:Gale_Kick`; `F:addmul` §9; `W:Decree` lines 477-480, 508-514 |
| EC-01-58 | A progenitor and an Incarnon flat on the same attack: no current weapon, but E-1.3 defines the split (TV-01-15). | D-005 |
| EC-01-59 | A "+X % Damage" line with a condition in its text (Lasting Purity when aiming, Primed Chamber on the first shot) is not in A by its text; Lasting Purity is a `G` factor (Serration + Lasting Purity = 2.65 × 1.6 = 4.24, not 3.25). | R3 of 4.8; `W:Lasting_Purity` line 26; `W:Calculating_Bonuses` line 125 |
| EC-01-60 | Laetum Overwhelming Attrition is an on-hit buff (+4.00 × 3 stacks, 10 s) triggered by a hit that neither crits nor applies a status; the triggering hit does not benefit from its own new stack (CD-04); later hits get it whatever their own rolls (`W:Extra_Hit` line 159: Xata hits keep it up when every weapon hit crits). | `W:Laetum` lines 147-149 |
| EC-01-61 | Theorem Demulcent adds a combining primary per Residual element (separate stacks per element), additive with elemental mods of that element. | `W:Theorem_Demulcent` lines 34-39; TV-01-38 |
| EC-01-62 | The six ally element augments (Fireball Frenzy, Shock Trooper, Freeze Force, Thermal Transfer, Venom Dose, Smite Infusion) apply to every weapon whose `Class` is not `Exalted Weapon`. Garuda Talons have the class `Claws` and receive them ("Fixed Garuda's Talons not benefitting from Elemental Augment mod buffs", `W:Update_45:_Tau`). | Table 4.10-B; AC-136; TV-01-59 |
| EC-01-63 | A base-damage mod line whose text carries a trigger or condition but has no `04` catalogue entry is excluded from A, not applied as unconditional, and appears in the data-build report; a golden test asserts that every such `Module:Mods/data` line is either catalogued in `04` or listed as excluded. | R3 of 4.8; `04` §5.3 "Uncatalogued conditional lines" |
| EC-01-64 | Tau mods add to the total base and never pair with an element. With an eligible modded physical type they make exactly one combined type per attack, equal to the plain sum; the other physical types stay. The rule runs per attack: slams, radial children and Incarnon forms can end in another combined type than the normal attack, or in plain Tau (an attack without physical damage). | E-1.16; `W:Damage/Tau_Damage`; TV-01-45 to TV-01-49 |
| EC-01-65 | An Impact valence alone does not make Bind; with an Impact mod it does, also on a weapon without innate Impact. | `W:Damage/Tau_Damage`; TV-01-49 |
| EC-01-66 | A Tau mod can lower the damage and change the procs of a physical build: the combined type loses the faction modifier, the Bleeds or the Shattering Impact of its physical part. The UI should say so when the merged type is the build's largest physical type. | section 4.12; AC-21 |
| EC-01-67 | Secondary Dauntless adds +36 base damage at rank 5 (6·(r + 1)) while the player has overguard, inside the base that Hornet Strike and the elements multiply. | section 4.6; AC-30; TV-01-52 |
| EC-01-68 | Miter's Plentiful Mayhem adds +20 after the base-damage bucket: Serration does not multiply it, physical and elemental mods do. | section 4.6 (BP-08); `W:Miter_Incarnon_Genesis` |
| EC-01-69 | Glory's alternate fire: A = 0 whatever the build holds; Strength still scales its base. | section 4.3; `W:Glory`; AC-92 |
| EC-01-70 | Ruvox's Incarnon form turns the Impact of its strikes into Puncture before physical mods act. | section 4.4; `W:Ruvox`; TV-01-56 |

---

## 7. Inspiration differences

Owned rows of the overview register, restated, then rows `D-1xx` (numbered per overview §0.3). Columns as in overview
§5.2. A row records a decision about the game and its game source; the column on the inspiration is history and decides
nothing (overview §1.4). Checked against Hotfix 45.0.5.1 on 2026-12-30.

| ID | Topic (owner) | Inspiration behaviour | Game behaviour (source) | Decision | Toggle |
|---|---|---|---|---|---|
| D-001 | Quantization grid (01) | Grid 1/16 of the modded base, `Math.round(value/(unit/16))·(unit/16)` (`setQuantize`, JS L9787-9791) | 1/32 since U40 (`W:Damage` line 603; Zhuge Prime 48.4375, TV-01-04) | E-1.10 on the 1/32 grid | — |
| D-002 | What is inside quantization (01) | Inside the rounding: CO (additive or multiplicative), Longbow Sharpshot, physical mods, finisher, Mirage/Eclipse, `multiple`, frozen, Broadhead, `dbl_mult`, Madurai ×1.3, Cyte factor (JS L9389-9416, L9488-9520; `I:stat` §7, Q5) | only the per-type composition is quantized; every uniform multiplier is outside (`W:Damage/Calculation` § Summary) | CD-02, E-1.10 | — |
| D-004 | Two innate primary elements (01) | Innate primaries in the attack JSON's key order, progenitor appended last (JS L12912-12917, L12885-12901; `I:stat` Q6) | HCET order after all mods (`W:Damage` line 191; rendered HCET table) | HCET (E-1.8; all 48 cells of the wiki table, TV-01-23) | — |
| D-005 | Incarnon flat split (01) | Flat split proportionally to every existing type incl. progenitor, with factor `(T0 + X)/T0` from the listed total T0 without progenitor, so the progenitor is inflated too: B' = (T0 + V)(1 + X/T0) (`addDmgToBase`, JS L13193-13205) | split undocumented (`F:core` §3.1, open question 1) | E-1.3: proportional to `Bw_t + V_t`, Σ = X exactly (TV-01-15); UNVERIFIED (OQ-030) | — |
| D-006 | Violet shard Electricity position (01) | Violet Electricity listed at shard slots 23-27, i.e. after every mod but before the innate elements (JS L8549-8605, L8606-8629, data L5385-5401) | innate group, HCET with innate and valence elements (`W:Violet_Archon_Shard` lines 40-43) | 4.10.2 (TV-01-07: GAS + MAG) | — |
| D-007 | Phoenix Talons (01, 04) | "Madurai" ×1.3 on physical types inside the per-type maps; off for `POWER_WEAPON` (exalted) (JS L9254-9256, L9495-9498) | +0.3·B' (elements included) added to physical types by modded physical weights after physical mods; applies to exalted weapons (`W:Focus/Madurai` lines 28-36) | E-1.7 (TV-01-12: Dual Ichor 158.6 unquantized) | User (T-19) |
| D-008 | Faction mods vs Murmur, Corpus Amalgam (01) | Faction keys lack Murmur (Bane of the Murmur gives NaN → ×1) and Corpus Amalgam (Corpus mods and rivens do not hit Amalgam); riven faction rows lack spliced Orokin (JS L8480-8502, L9104-9109, L14717-14721; `I:model` Q2, Q3) | Murmur mods work; Corpus, Grineer, Infested and Sentient sources apply to Corpus Amalgam, Kuva Grineer, Infested Deimos and Fornax Drowners (`W:Faction_Damage_Bonus` §Mechanics) | Tables 4.15-B, 4.15-C with the per-enemy override (TV-01-22, TV-01-58) | — |
| D-009 | Physical-type conversion (01) | `swapDmgType` renames Impact to Puncture and overwrites an existing Puncture value (JS L7342-7350) | Ruvox's Incarnon form converts 100 % of Impact into Puncture (`W:Ruvox`, Evolution I; AC-34); its strikes have no Puncture to add to. No PvE mod for the player's own weapons converts (Conclave mods, `W:Comet_Rounds` line 3; the beast-claw Conditioning mods do); the wording "Convert all base Physical Damage to Impact" on bases that already hold Impact is weak evidence that converted damage sums into the target type (`Module:Mods/data`) | generic hook, used by Ruvox's form; a type that already has a value is added to, not overwritten (E-1.13, TV-01-56); UNVERIFIED | — |
| D-101 | Reactive Storm (01) | converts the whole base of attack 0 into a user-chosen type (physical types allowed), which then acts as an innate element and combines with mod elements (JS L7374-7396, L14655-14684; `I:feat` §4) | only Desert Wind's Impact, after Impact mods, converts; target is the fixed weakness of the health type (never physical); a converted primary does not combine; stays Impact while overguard is up or vs no health type (`W:Reactive_Storm` lines 28-46, 56) | E-1.9 after the Tau step, so Bind stays Bind (TV-01-21, TV-01-42, TV-01-47). The type follows from the target; there is no user-chosen type | — |
| D-102 | Sentient Incision (01) | the weakness element always comes from the enemy's faction field; unknown factions fall back to Grineer's (Corrosive); overguard ignored (`addWeaknessDmgType`, JS L7469-7497) | weakness by health type; Corrosive while overguard is present; not on slams; no rule for unlisted health types (`W:Sentient_Incision` lines 29-40) | Table 4.10-A keyed on `damage_faction`, Fornax Drowners and Sump Dazannah included; overguard → COR; unlisted → no element (UNVERIFIED); slams excluded | — |
| D-103 | Negative per-type values (01) | Each per-type value is clamped at 0 before quantization (`0 > n && (n = 0)`, JS L9415) | negative values keep their sign (`W:Damage/Calculation` lines 26-40) | sign kept (E-1.10); no proc weight (`02` E-2.13); subtracts from the hit total (UNVERIFIED, OQ-106) | User (T-44 `negative_types`) |
| D-104 | Neutralizer Strength factor (01) | Neutralizer (`strengthType == "cyte"`): separate factor `1.25·Str` on every type, inside the rounding (JS L9356-9358, L9513) | multiplier `m(rank)·Str`, additive with base-damage mods (`W:Neutralize` line 19); Lizzie the same (`W:Exalted_Solo` line 17), Corecracker too (`W:Corecracker`) | model 2 of E-1.1: `A += m·Str − 1` (`W:Neutralizer` §Notes, rev 2838795; OQ-109, closed) | User (BP-10) |
| D-107 | Thermal Transfer (01) | stored as one Blast bonus `0.75·Str` (data near JS L4951) | Heat field and Cold field 0.75·Str each; both active → Blast equal to the sum (1.50·Str); never combines with weapon elements; not on exalted weapons (`W:Thermal_Transfer` lines 26-29) | 4.10.3 (values `04`; TV-01-33) | — |

---

## 8. Test vectors

Every vector was computed with the reference implementation and `python3` (f64). Mod values are max rank from
`Module:Mods/data` (snapshot of 2026-12-28): Serration 1.65, Hornet Strike 2.2, Hellfire HEA 0.9 and Heated Charge HEA
0.9, Cryo Rounds COL 0.9, Infected Clip TOX 0.9, Stormbringer ELE 0.9 and Convulsion ELE 0.9 (rifle and pistol mods),
Fever Strike TOX 0.9, Malignant Force TOX 0.6, Thermite Rounds HEA 0.6, Primed Heated Charge HEA 1.65, North Wind COL
0.9, Molten Impact HEA 0.9, Proton Snap TOX 1.0, Sentient Incision 1.2, Primed Bane 0.55; physical mods as in the table
of 4.9 (Piercing Caliber PUN 1.8, Primed Heavy Trauma IMP 2.75, Heavy Trauma, Rupture and Concussion Rounds IMP 1.5,
Jagged Edge and Sawtooth Clip SLA 1.5, Rending Strike SLA 0.9 and PUN 1.1); Sensate mods TAU 0.9. Every mod is on a
weapon class that accepts it.

**Formula vectors and data vectors.** TV-01-03, TV-01-12, TV-01-13, TV-01-20, TV-01-21, TV-01-26 and TV-01-30 were
written with physical mod values from before Update 45. They stay as formula vectors: their physical bonus is a literal
input ("SLA +0.9"), not the value of a mod. TV-01-40 to TV-01-44 are the same builds with the mods of today and test the
data as well. TV-01-13 (b) and TV-01-20 need no second version: with today's Jagged Edge and Rupture (+1.5) their
results are the same.

Base damage is per pellet from `Module:Weapons/data`. "q" is given as k/32; "HP" values are `q_t·Y0` (and
`× (1 + F)` where F is given, `× G` where a `G` factor is given), with `G = G_F = 1` otherwise, no CO, non-crit body
hit. "Total" is Σq·Y0. Expected outputs must match to 1e-9 relative.

| ID | Inputs | Expected outputs | Checks |
|---|---|---|---|
| TV-01-01 | Braton Prime Normal Attack IMP 1.75, PUN 12.25, SLA 21; Infected Clip slot 4 (5th), Stormbringer slot 5 (6th); A = 1.65; F = 0.55 (Primed Bane of Grineer vs Grineer) | seq [TOX, ELE] → COR; r: IMP 0.05, PUN 0.35, SLA 0.60, COR 1.80; q: 2/32, 11/32, 19/32, 58/32, Σq = 90/32; Y0 = 92.75; HP × (1 + F): 8.985156, 49.418359, 85.358984, 260.569531, Σ 404.332031 | overview §3.8 step 3-4 |
| TV-01-02 | IMP 30, PUN 30, SLA 40 (B' = 100); Hellfire; A = 1.65; F = 0.30 | q: 10, 10, 13, HEA 29 (/32), Σq = 62/32; per 100 base 31.25 + 31.25 + 40.625 + 90.625 = 193.75; × 2.65 = 513.4375; × 1.3 = 667.46875 (unquantized 654.55) | `W:Damage/Calculation` lines 43-118; `F:core` §14 |
| TV-01-03 | Nagantaka Prime IMP 1.73, PUN 15.57, SLA 155.7 (wiki values; module values 1.7/15.6/155.7 give the same q); slots: Cryo Rounds, Malignant Force, Hellfire; a literal PUN +1.2; Valence Formation Gas 2.0 (non-combining); A = 0 | seq [COL, TOX, HEA] → VIR + HEA; q: IMP 0, PUN 6/32, SLA 29/32, HEA 29/32, VIR 48/32, GAS 64/32; HP: 0, 32.4375, 156.78125, 156.78125, 259.5, 346; Σ 951.5 | `W:Damage/Calculation` § Quantization example, in its version before Update 45 |
| TV-01-04 | Zhuge Prime Arrow Impact IMP 10, PUN 22.5, SLA 17.5 (B' = 50); no mods; then CO adding with C = 0.8, ρ_co = 1 | q: 6/32, 14/32, 11/32; Σq = 31/32; total 48.4375 (1/16 grid: 50.0); CO part Σq·B_ref·C = 38.75 = 48.4375 × 0.8 | `W:Condition_Overload_(Mechanic)` line 371 |
| TV-01-05 | Kuva Nukor RAD 21; valence HEA v = 0.60; Convulsion slot 0; A = 1.65 | V_HEA = 12.6, B' = 33.6; seq [ELE, HEA] → RAD (mod-made) + innate RAD; r_RAD = 1.9 (unquantized 63.84 per pellet before A); q_RAD = 61/32; HP 169.7325. Without mods: q HEA 12/32, RAD 20/32 (12.6 and 21) | E-1.2, E-1.8, E-1.9; OQ-105 |
| TV-01-06 | Tenet Detron RAD 26 per pellet; valence ELE v = 0.60; (a) no mods, (b) Heated Charge | V_ELE = 15.6, B' = 41.6. (a) seq [ELE]: ELE 12/32, RAD 20/32 (15.6 and 26, separate). (b) seq [HEA, ELE] → RAD: r 1.9, q 61/32, 79.3 (unquantized 79.04) | `W:Damage` line 205; `F:core` §5.2 |
| TV-01-07 | Tenet Glaxion COL 34; valence HEA 0.60; Infected Clip slot 0; Tauforged Violet alone (ELE 0.60) | V_HEA = 20.4, B' = 54.4; seq [TOX, HEA, COL, ELE] → GAS {TOX, HEA}, MAG {COL, ELE}; q GAS 41/32, MAG 39/32; HP 69.7, 66.3. Without Violet: seq [TOX, HEA, COL] → GAS 41/32, COL 20/32. No mods, no Violet: BLA 32/32 = 54.4 | `W:Violet_Archon_Shard` line 43 |
| TV-01-08 | Braton Prime; riven stats displayed ELE +1.00 then COL +0.80. (a) Hellfire slot 0, riven slot 1; (b) riven slot 0, Hellfire slot 1; (c) riven alone | (a) seq [HEA, COL, ELE] → BLA r 1.7 q 54/32, ELE q 32/32; Σq 118/32. (b) seq [COL, ELE, HEA] → MAG r 1.8 q 58/32, HEA q 29/32; Σq 119/32. (c) MAG 58/32. Also: Tenet Detron (RAD 26, ELE valence 0.60) with a 1-element riven [TOX] in slot 0 → seq [TOX, ELE] → COR + innate RAD; 3-element riven [HEA, COL, TOX] slot 0 + Convulsion slot 1 → seq [TOX, COL, HEA, ELE] → VIR + RAD | `W:Riven_Mods` lines 1527-1530 example |
| TV-01-09 | Amprex ELE 22. (a) Stormbringer s0, Hellfire s1, Cryo Rounds s2; (b) Hellfire s0, Cryo s1; (c) Hellfire s0; (d) innate ELE with Cold s0, Toxin s1, Heat s2 | (a) seq [ELE, HEA, COL] → RAD r 2.8 q 90/32, COL q 29/32, total 81.8125. (b) seq [HEA, COL, ELE] → BLA 58/32, ELE 32/32, total 61.875. (c) RAD 61/32 = 41.9375. (d) seq [COL, TOX, HEA, ELE] → VIR + RAD | `W:Damage` lines 195, 201; `W:Calculating_Bonuses` lines 232-234 |
| TV-01-10 | Braton Prime; Hellfire slot 0, Infected Clip slot 7, a synthetic Cold 0.9 contribution in the exilus slot (position 8) | seq [HEA, TOX, COL] → GAS r 1.8 q 58/32, COL q 29/32, Σq 119/32 (the "exilus first" reading would give BLA + TOX) | Decision 4.10.1 |
| TV-01-11 | Braton Prime; Infected Clip s0, Thermite Rounds s1, Cryo Rounds s2, Hellfire s3 | seq [TOX, HEA, COL]; GAS = 0.9 + 0.6 + 0.9: r 2.4, q 77/32; COL q 29/32; Σq 138/32; total 150.9375 | `W:Damage` line 195 |
| TV-01-12 | Dual Ichor IMP 19, PUN 11, SLA 45, TOX 47 (B' = 122); Phoenix Talons pt = 0.30. (b) plus a literal SLA +0.9 | (a) PT: IMP 0.3×19/75, PUN 0.3×11/75, SLA 0.3×45/75; unquantized 28.272, 16.368, 66.96, 47, Σ 158.6; q 7, 4, 18, 12 (/32); total 156.3125. (b) weights 19, 11, 85.5: r 0.205088, 0.118735, 0.922898, 0.385246; q 7, 4, 30, 12; total 202.0625 | `W:Focus/Madurai` lines 28-34 |
| TV-01-13 | Exalted Blade IMP 37.5, PUN 37.5, SLA 175; rank 3, Str 1.5 (model 1). (a) Phoenix Talons 0.30; (b) Chromatic Blade HEA + Fever Strike (TOX 0.9) + a literal SLA +0.9 + Phoenix Talons | (a) B' = 375; r 0.195, 0.195, 0.91; q 6, 6, 29 (/32); total 480.46875. (b) innate HEA 375; seq [TOX, HEA] → GAS r 1.9, q 61/32, total 714.84375; the Slash bonus and Phoenix Talons add nothing | sections 4.3, 4.4 |
| TV-01-14 | Furis Normal Attack IMP 3, PUN 14, SLA 3; Primed Heated Charge (HEA 1.65); Hornet Strike A = 2.2; (a) X = 0, (b) X = 28 | (a) B' = 20; q 5, 22, 5, HEA 53 (/32), Σq 85/32; Y0 = 64; total 170.0. (b) X_t 4.2, 19.6, 4.2; B' = 48, B_ref = 20; same q; Y0 = 153.6; HP 24, 105.6, 24, 254.4; total 408.0 | E-1.3, E-1.10 |
| TV-01-15 | Synthetic: B0 IMP 10, PUN 30; valence TOX v = 0.5; X = 12 | V_TOX = 20, B_ref = 60; X_t: IMP 2, PUN 6, TOX 4; B'_t 12, 36, 24; B' = 72 | D-005 |
| TV-01-16 | Galatine IMP 4.55, PUN 4.55, SLA 172.9 (B' = 182) | r 0.025, 0.025, 0.95; q 1/32, 1/32, 30/32; Σq = 1; HP 5.6875, 5.6875, 170.625 (1/16 grid: IMP and PUN 0, total 170.625) | EC-01-03 |
| TV-01-17 | Synthetic tie: IMP 1, SLA 63 (B' = 64) | r_IMP = 1/64 → abs(r)·32 = 0.5 exactly → q 1/32; r_SLA = 63/64 → 31.5 → q 32/32; Σq = 33/32; total 66 | E-1.10 |
| TV-01-18 | Braton Prime Incarnon Form IMP 28, PUN 2.8, SLA 39.2 (B' = 70); riven Impact −1.15 | r_IMP = 0.4 × (−0.15) = −0.06 → q −2/32 (HP −4.375); PUN 0.04 → 1/32; SLA 0.56 → 18/32; Σq 17/32, total 37.1875 | EC-01-08, D-103 |
| TV-01-19 | 100 Impact base (B' = 100). (a) Infected Clip + Venom Dose COR 1.1; (b) Hellfire + Smite Infusion RAD 1.1; (c) Infected Clip + Nourish VIR 0.975 (0.75 × Str 1.3), A = 1.65; (d) Infected Clip + Electric Shield ELE 0.5 | (a) IMP 32, TOX 29, COR 35 (/32): 100, 90.625, 109.375 (wiki: 100 / 90 / 110 unquantized). (b) IMP 32, HEA 29, RAD 35. (c) IMP 32, TOX 29, VIR 31 (/32); × 265: 265, 240.15625, 256.71875; Σ 761.875 (`F:buffs` §1.5: 761.9). (d) IMP 32, ELE 16, TOX 29 (/32): no Corrosive | `W:Venom_Dose` line 35; `W:Smite_Infusion` line 34 |
| TV-01-20 | Amprex ELE 22; Unairu Initiative 1 order (IMP +1.0); a literal IMP +0.9 | r: IMP 1.0, ELE 1.0; q 32/32 each; total 44 (the Impact bonus adds nothing) | EC-01-32 |
| TV-01-21 | Desert Wind Normal Attack IMP 250; rank 3, Str = 1.0 (model 1); Reactive Storm; a literal IMP +1.65; Fever Strike (TOX 0.9). (a) target `damage_faction` Infested; (b) Corpus; (c) overguard present; (d) Thrax (`damage_faction` Zariman) | (a) HEA r 2.65 q 85/32 (664.0625), TOX 29/32 (226.5625), total 890.625. (b) MAG 85/32 + TOX 29/32. (c) IMP 85/32 + TOX 29/32. (d) COR 85/32 + TOX 29/32, total 890.625. | D-101 |
| TV-01-22 | Faction F (values): Primed Bane of Corpus vs Corpus Amalgam → 0.55; vs Narmer → 0; Primed Bane of Grineer vs Orokin → 0; Primed Smite Infested vs Techrot → 0; Primed Bane of the Murmur vs Murmur → 0.55; Primed Bane of Grineer + riven Grineer ×1.5 + Roar 0.3 vs Kuva Grineer → 1.35; riven Corpus ×0.73 vs Corpus → −0.27. Roar example: 100 Impact, Serration, Bane of Grineer 0.30, Roar 0.50 × Str 1.3, Grineer target | F values as listed; Roar example 100 × 2.65 × (1 + 0.65 + 0.30) = 516.75 | `W:Faction_Damage_Bonus` line 8; `F:buffs` §1.1 |
| TV-01-23 | HCET table: for every (bonus element X, modded element Y ≠ X, innate element W) with one mod Y in slot 0 and innate group {X, W} | the final type set of E-1.8 equals the wiki cell in all 48 cases. Rows (bonus + modded → innate Heat / Cold / Electricity / Toxin): H+C → BLA / BLA / BLA+ELE / BLA+TOX; H+E → RAD / RAD+COL / RAD / RAD+TOX; H+T → GAS / GAS+COL / GAS+ELE / GAS; C+H → BLA / BLA / BLA+ELE / BLA+TOX; C+E → RAD+COL / MAG / MAG / MAG+TOX; C+T → GAS+COL / VIR / VIR+ELE / VIR; E+H → RAD / BLA+ELE / RAD / RAD+TOX; E+C → BLA+ELE / MAG / MAG / MAG+TOX; E+T → GAS+ELE / VIR+ELE / COR / COR; T+H → GAS / BLA+TOX / RAD+TOX / GAS; T+C → BLA+TOX / VIR / MAG+TOX / VIR; T+E → RAD+TOX / MAG+TOX / COR / COR | rendered `Tenet_Detron.parsed.html` "HCET Priority Results" |
| TV-01-24 | Neutralizer Normal Attack IMP 12.75, PUN 216.75, SLA 25.5 (B' = 255); model 2. (a) rank 3 (m 1.25), Str 1.5, Serration; (b) rank 3, Str 1.0, no mods; (c) rank 0 (m 1), Str 1.0; (d) Lizzie-style m 1.15 (rank 2), Str 1.3, Serration on the same base; (e) rank 3, Str 0.12, Vile Acceleration (−0.15) | q 2, 27, 3 (/32), Σq = 1 in every case. (a) A = 1.65 + 1.875 − 1 = 2.525; Y0 = total = 898.875 (the refuted form `A += m·Str`: 1153.875). (b) A = 0.25; 318.75. (c) A = 0; 255. (d) A = 2.145; 801.975. (e) A = −0.85 − 0.15 = −1; 0, as the page says | E-1.1 model 2; `W:Neutralizer` §Notes |
| TV-01-25 | Regulators (Peacemaker) IMP 25, PUN 12.5, SLA 12.5; rank 3 (p 1.50), Str 1.3; Hornet Strike; Convulsion slot 0; 8th burst: Peacemaker ramp `G = 1 + 1.5·8/20 = 1.6` (`04` §3.2) | A = 2.2 + 1.95 = 4.15; q IMP 16, PUN 8, SLA 8, ELE 29 (/32), Σq 61/32; Y0 = 257.5; × G: 206, 103, 103, 373.375; total 785.375 (`W:Peacemaker` lines 38-39 example, unquantized: 50 × 1.6 × 5.15 × 1.9 = 782.8). Rank 0, 1, 2: A = 3.5, 3.695, 3.929 | E-1.1 model 3 |
| TV-01-26 | Stance strike on Nikana Prime IMP 9.9, PUN 9.9, SLA 178.2 (B' = 198): stance multiplier S = 2 (ST-1 base factor, `07` E-7.20: B'_j = 396), stance bonus S^phys_IMP = 1.0 (synthetic strike), a literal SLA +0.9, A = 1.65, Phoenix Talons 0.30 | ω (from B'_t,j): IMP 39.6, PUN 19.8, SLA 677.16; r: IMP 0.116129, PUN 0.058065, SLA 1.985806; q 4, 2, 64 (/32); Y0 = B'_j·(1 + A) = 1049.4; HP 131.175, 65.5875, 2098.8; total 2295.5625. Weights without the stance factor (old reading): q 3, 2, 64, total 2262.76875; without Phoenix Talons: q 3, 2, 55, total 1967.625. Check against `07` TV-07-08 (S = 3, S^phys_SLA = 1.0, no Phoenix Talons): q 2, 2, 109, Σ 5558.540625 | E-1.6, E-1.7; `W:Focus/Madurai` line 34 |
| TV-01-27 | Sentient Incision on Venato Normal Attack IMP 33, PUN 110, SLA 77 (B' = 220), no other mods. (a) Thrax (`damage_faction` Zariman), with or without overguard; (b) Corrupted Jackal (`damage_faction` Corpus); (c) neutral target; (d) Venato Slam Attack IMP 440 vs Grineer; (e) vs Infested with North Wind slot 0 | (a) q IMP 5, PUN 16, SLA 11, COR 38 (/32), Σq 70/32, total 481.25. (b) same with MAG 38/32. (c) q 5, 16, 11, total 220. (d) IMP 32/32, no element, total 440. (e) COL 29/32 and HEA 38/32 stay separate (no Blast); Σq 99/32, total 680.625 | Table 4.10-A; `W:Sentient_Incision` line 40; OQ-110 |
| TV-01-28 | Nikana Prime (B' = 198); Proton Snap (TOX 1.0, class (c)) slot 0, North Wind slot 1, Molten Impact slot 2; A = 0. (a) active; (b) inactive; (c) EV with u = 0.5 under `simulated` | (a) seq [TOX, COL, HEA] → VIR {TOX, COL} + HEA: q IMP 2, PUN 2, SLA 29, VIR 61, HEA 29 (/32), total 761.0625. (b) seq [COL, HEA] → BLA: q 2, 2, 29, BLA 58, total 563.0625. (c) E[q]: IMP 2, PUN 2, SLA 29, VIR 30.5, HEA 14.5, BLA 29 (/32), E[total] 662.0625. The point-value reading (TOX 0.5 holding slot 0) gives VIR 45/32 + HEA 29/32 and no Blast: rejected by E-1.14 | E-1.14; EC-01-53 |
| TV-01-29 | Synthetic IMP 100; A = −1.2, −1.0, −0.5 | Y0 = 0, 0, 50 | E-1.11 clamp; EC-01-09 |
| TV-01-30 | Kuva Nukor RAD 21 with IMP valence 0.60; (a) no mods; (b) a literal IMP +0.9 and Phoenix Talons 0.30 | V_IMP = 12.6, B' = 33.6. (a) IMP 12/32, RAD 20/32, total 33.6. (b) r_IMP = 0.375 × 1.9 + 0.30 = 1.0125 → 32/32; RAD 20/32; total 54.6 | EC-01-14 |
| TV-01-31 | Tenet Glaxion COL 34 with MAG valence 0.60; (a) no mods; (b) Stormbringer slot 0 | V_MAG = 20.4, B' = 54.4. (a) COL 20/32, MAG 12/32 (separate). (b) seq [ELE, COL] → mod-made MAG joins the valence MAG: r 0.625 + 0.9 + 0.375 = 1.9, q 61/32, total 103.7 | 4.11 note; OQ-105 |
| TV-01-32 | Braton Prime; Infected Clip slot 0; one Tauforged and one normal Violet shard with the Electricity bonus plus one Crimson shard (N = 3) | violet = (0.45 + 0.15 × 3) + (0.30 + 0.10 × 3) = 1.5; seq [TOX, ELE] → COR r 2.4, q 77/32; Σq 109/32; total 119.21875 | 4.10.2 |
| TV-01-33 | 100 Impact base; Infected Clip; Thermal Transfer at Str 1.0. (a) both fields; (b) Heat field only | (a) BLA 1.5 non-combining: q IMP 32, TOX 29, BLA 48 (/32), total 340.625. (b) HEA 0.75: q 32, 29, HEA 24, total 265.625 | D-107; `W:Thermal_Transfer` lines 26-28 |
| TV-01-34 | Bronco Prime Incarnon Form IMP 27.2, PUN 3.4, SLA 3.4 per pellet (7 pellets); X = 30 per pellet | X_t 24, 3, 3; B' = 64; q 26, 3, 3 (/32) with and without X; per pellet 52, 6, 6 (Σ 64); per shot 448 (catalogue 448, `W:Condition_Overload_(Mechanic)` line 411) | E-1.3; EC-01-41 |
| TV-01-35 | Braton Prime with Stormbringer slot 0: (a) Normal Attack; (b) Incarnon Form AoE HEA 70 | (a) ELE stays primary: q 2, 11, 19, ELE 29 (/32), total 66.71875. (b) seq [ELE, HEA] → RAD r 1.9, q 61/32, total 133.4375 | EC-01-55 |
| TV-01-36 | TV-01-18 setup plus Phoenix Talons 0.30 | ω: IMP 0 (max(0, 28 × −0.15)), PUN 2.8, SLA 39.2; PT 0, 0.02, 0.28; r −0.06, 0.06, 0.84; q −2, 2, 27 (/32); Σq 27/32; total 59.0625 | E-1.7 |
| TV-01-37 | Exalted Blade at ability rank 2 (s = 200 / 250), Str 1.0, no mods | m_str = 0.8; Bw: IMP 30, PUN 30, SLA 140 (B' = 200); q 5, 5, 22 (/32); total 200 | E-1.1 model 1 |
| TV-01-38 | Battacor Normal Attack MAG 42, PUN 24 (B' = 66); Serration; (a) Cryo Rounds slot 0 + Theorem Demulcent Toxin 1.8 (Residual Viremia); (b) Hellfire slot 0, Cryo Rounds slot 1, Theorem Toxin 1.8 | (a) seq [COL, TOX] → VIR r 2.7; q PUN 12, MAG 20, VIR 86 (/32); Y0 = 174.9; total 644.94375 (`W:Theorem_Demulcent` line 38: 66 × 2.65 × 3.7 = 647.13 unquantized). (b) seq [HEA, COL, TOX] → BLA 58/32 + TOX 58/32; total 808.9125 (if arcane elements came first: GAS 86/32 + COL 29/32, 803.446875) | 4.10.1; OQ-119 |
| TV-01-39 | Braton Prime; Infected Clip slot 0, Stormbringer slot 1; Fireball Frenzy HEA 1.0; Electric Shield ELE 0.5 | COR 58/32, HEA 32/32, ELE 16/32 (separate); Σq 138/32; total 150.9375. `elem_dot_sum`: TOX 0.9, ELE 0.9 (Electric Shield excluded), HEA 1.0 | E-1.15 |
| TV-01-40 | TV-01-03 with Piercing Caliber (PUN 1.8) | seq [COL, TOX, HEA] → VIR + HEA; q: IMP 0, PUN 8, SLA 29, HEA 29, VIR 48, GAS 64 (/32), Σq 178/32; HP: 0, 43.25, 156.78125, 156.78125, 259.5, 346; total 962.3125 | `W:Damage/Calculation` § Quantization prints the same numbers and total |
| TV-01-41 | TV-01-12 (b) with Jagged Edge (SLA 1.5) | weights 19, 11, 112.5; r 0.195738, 0.113322, 1.158973, 0.385246; q 6, 4, 37, 12 (/32), Σq 59/32; total 224.9375 | AC-05; E-1.7 |
| TV-01-42 | TV-01-21 with Primed Heavy Trauma (IMP 2.75) | (a) HEA r 3.75 q 120/32 (937.5), TOX 29/32 (226.5625), total 1164.0625; (b) MAG, (c) IMP and (d) COR 120/32 instead of HEA, same total | AC-05; D-101 |
| TV-01-43 | TV-01-26 with Jagged Edge (SLA 1.5) | ω: IMP 39.6, PUN 19.8, SLA 891; r 0.1125, 0.05625, 2.53125; q 4, 2, 81 (/32), Σq 87/32; Y0 = 1049.4; total 2853.05625 | AC-05; E-1.6, E-1.7 |
| TV-01-44 | TV-01-30 (b) with Concussion Rounds (IMP 1.5) | r_IMP = 0.375 × 2.5 + 0.30 = 1.2375; q IMP 40, RAD 20 (/32), Σq 60/32; total 63.0 | AC-05 |
| TV-01-45 | **Plain Tau.** Braton Prime with (a) Sensate Rounds; (b) Sensate Rounds slot 0, Infected Clip slot 1, Stormbringer slot 2 | (a) no physical mod, so no combination: q IMP 2, PUN 11, SLA 19, TAU 29 (/32), Σq 61/32; total 66.71875. (b) seq [TOX, ELE] → COR 58/32, TAU 29/32 stays separate; Σq 119/32; total 130.15625 | E-1.16 |
| TV-01-46 | **Rend.** Braton Prime; Sawtooth Clip (SLA 1.5), Sensate Rounds | O_phys [SLA]; r_REN = 0.6 × 2.5 + 0.9 = 2.4; q IMP 2, PUN 11, REN 77 (/32), SLA and TAU 0; Σq 90/32; total 98.4375 | E-1.16; overview §3.2 |
| TV-01-47 | **Bind.** (a) 100 Impact base; Heavy Trauma (IMP 1.5), Sensate Strike. (b) Desert Wind Normal Attack IMP 250, Str 1.0; Reactive Storm; Primed Heavy Trauma, Sensate Strike, Fever Strike; target Infested. (c) as (b) without Primed Heavy Trauma | (a) r_BIN = 2.5 + 0.9 = 3.4, q 109/32, total 340.625. (b) r_BIN = 3.75 + 0.9 = 4.65, q 149/32, TOX 29/32; nothing is converted to Heat; total 1390.625. (c) no Impact mod: HEA 32/32 (converted), TOX 29/32, TAU 29/32, total 703.125 | E-1.16 before E-1.9; `W:Reactive_Storm` §Notes |
| TV-01-48 | **Marrow.** Nikana Prime; (a) Rending Strike slot 0, Sensate Strike slot 1, Heavy Trauma slot 2; (b) Heavy Trauma slot 0, Rending Strike slot 1, Sensate Strike slot 2 | (a) O_phys [PUN, SLA, IMP]; r_MAR = 0.05 × 2.1 + 0.9 = 1.005; q IMP 4, SLA 55, MAR 32 (/32), Σq 91/32; total 563.0625. (b) O_phys [IMP, PUN, SLA]; r_BIN = 0.05 × 2.5 + 0.9 = 1.025; q PUN 3, SLA 55, BIN 33 (/32), Σq 91/32; total 563.0625 | example on `W:Damage/Tau_Damage` |
| TV-01-49 | **Physical type not eligible.** (a) Amprex ELE 22; Fanged Fusillade (SLA 1.8), Sensate Rounds. (b) Kuva Nukor RAD 21, IMP valence 0.60; Sensate Shot. (c) as (b) with Concussion Rounds in slot 0. (d) synthetic PUN 30, SLA 70 with an IMP +1.5 mod slot 0, a SLA +1.5 mod slot 1 and Tau +0.9 | (a) B'_SLA = 0: ELE 32, TAU 29 (/32), total 41.9375. (b) valence alone: IMP 12, RAD 20, TAU 29 (/32), total 64.05. (c) r_BIN = 0.375 × 2.5 + 0.9 = 1.8375: BIN 59, RAD 20 (/32), total 82.95. (d) O_phys [IMP, SLA], the attack has no Impact, so SLA takes over (as on `W:Deconstructor`): PUN 10, REN 85 (/32), total 296.875 | E-1.16; `W:Damage/Tau_Damage`; `W:Deconstructor` |
| TV-01-50 | Braton Prime Incarnon Form (B' = 70); riven Impact −1.782 in slot 0. (a) alone; (b) with Sensate Rounds; (c) with Rupture (IMP 1.5) and Sensate Rounds | (a) r_IMP = 0.4 × (−0.782) = −0.3128; q IMP −10, PUN 1, SLA 18 (/32), Σq 9/32; total 19.6875 (alternative `negative_types` = count as 0: 41.5625). (b) 1 + P_IMP = −0.782: not eligible; plain TAU 29/32; Σq 38/32; total 83.125. (c) 1 + P_IMP = 0.718: r_BIN = 0.2872 + 0.9 = 1.1872, q BIN 38, PUN 1, SLA 18 (/32); total 124.6875 | EC-01-08; `W:Damage/Bind_Damage` §Tips; IGT-08, IGT-33 |
| TV-01-51 | Fragor Prime IMP 189, PUN 40.5, SLA 40.5 (B' = 270); Heavy Trauma, Sensate Strike, Phoenix Talons 0.30 | r_BIN = 1.75 + 0.9 = 2.65; PT 0.256098, 0.021951, 0.021951; q BIN 85, IMP 8, PUN 6, SLA 6 (/32), Σq 105/32; total 885.9375 (default, UNVERIFIED). If only the Impact share is lost: 85, 0, 6, 6, total 818.4375; if Phoenix Talons is lost: 85, 0, 5, 5, total 801.5625 | E-1.7, E-1.16; OQ-127; IGT-09 |
| TV-01-52 | Furis Normal Attack IMP 3, PUN 14, SLA 3 (B0 = 20); Secondary Dauntless rank 5 (+36). (a) no mods; (b) Hornet Strike; (c) Primed Heated Charge; (d) as (b) with BP-08 `after_damage_mods` | X = 36, B' = 56; q 5, 22, 5 (/32), Σq = 1. (a) 56. (b) Y0 = 56 × 3.2 = 179.2, total 179.2. (c) HEA 53/32, Σq 85/32, total 148.75. (d) X = 0, X_a = 36: Y0 = 20 × 3.2 + 36 = 100, total 100 | E-1.3, E-1.11; OQ-128; IGT-47 |
| TV-01-53 | Lato Vandal Incarnon Form IMP 19, PUN 19, SLA 38 per pellet (2 pellets); Haven Foray +22 | BP-06 `once`: k = 1/2, X = 11; X_t 2.75, 2.75, 5.5; B' = 87; q 8, 8, 16 (/32); per shot 174 (catalogue 174). Alternative `applies`: B' = 98, per shot 196 | E-1.3; AC-175; R2-T4 |
| TV-01-54 | Ack & Brunt Normal Attack IMP 14.9, PUN 14.9, SLA 119.2 (B0 = 149); Evolution II +150; light strike with S = 2. (a) A = 0; (b) A = 1.65 | B'_j = 2 × 149 + 150 = 448; q 3, 3, 26 (/32), Σq = 1. (a) 448 (BP-07 `yes`: 598). (b) 1187.2 | section 4.7; AC-94; IGT-40 |
| TV-01-55 | Corecracker Normal Attack IMP 400, PUN 75, SLA 75 (B0 = 550); model 2, rank 3 (m 1.25). (a) Str 1.0; (b) Str 1.0, Hornet Strike; (c) Str 1.5, Hornet Strike | q 23, 4, 4 (/32), Σq 31/32. (a) A = 0.25, Y0 = 687.5, total 666.015625. (b) A = 2.45, Y0 = 1897.5, total 1838.203125. (c) A = 2.2 + 1.875 − 1 = 3.075, Y0 = 2241.25, total 2171.2109375 (refuted form `m·Str`: A = 4.075, 2704.0234375) | E-1.1; AC-55; OQ-109 |
| TV-01-56 | Ruvox IMP 170 with (a) Auger Strike (PUN 1.8), Incarnon form; (b) Auger Strike, normal form; (c) Heavy Trauma, Incarnon form | (a) base converted to PUN 170: q PUN 90/32, total 478.125. (b) IMP 32/32, total 170. (c) PUN 32/32, total 170 | E-1.13; AC-34 |
| TV-01-57 | Synthetic rifle IMP 80, PUN 20; Serration, Crash Course (IMP 1.8 and +0.60 Damage) | A = 1.65 + 0.60 = 2.25; q IMP 72, PUN 6 (/32), Σq 78/32; Y0 = 325; total 792.1875 (with the second line dropped: 645.9375) | 4.8 R2; AC-112 |
| TV-01-58 | Faction F (values): Kinbound Hornet Strike alone vs Sentient, vs Fornax Drowners, vs Wolf of Saturn Six (affiliation Neutral), vs Shadow Stalker (affiliation Stalker) → 0.33 each; vs Sump Dazannah, vs Stalker, vs Corpus Amalgam, vs Narmer → 0; Kinbound Hornet Strike + Roar 0.3 vs Fornax Drowners → 0.63; Roar 0.3 vs Sump Dazannah → 0.30 | F values as listed | E-1.12; AC-12 |
| TV-01-59 | (a) Garuda Talons Normal Attack IMP 19.84, PUN 54.56, SLA 173.6 (B' = 248); Fireball Frenzy HEA 1.0. (b) 100 Impact base; Infected Clip slot 0, Cryo Rounds slot 1; Arcane Thermodynamic, 10 stacks of each | (a) q IMP 3, PUN 7, SLA 22, HEA 32 (/32), total 496. (b) seq [TOX, COL] → VIR 58/32; HEA 77/32 and COL 77/32 stay separate (no Blast); IMP 32/32; Σq 244/32, total 762.5; `elem_dot_sum[HEA]` 2.4 | EC-01-62; Table 4.10-B; AC-27 |
| TV-01-70 | **Place of an inactive element.** (1) TV-01-28 with Fever Strike (TOX 0.9) in slot 3: (a) Proton Snap active; (b) inactive. (2) 100 TOX base, Proton Snap slot 0 (inactive), North Wind slot 1, Molten Impact slot 2; A = 0 | (1a) seq [TOX, COL, HEA] → VIR + HEA: q IMP 2, PUN 2, SLA 29, VIR 90, HEA 29 (/32), total 940.5. (1b) the same seq: VIR 58, HEA 29, total 742.5 (if the place were lost: BLA 58 + TOX 29, the same total). (2) seq [TOX, COL, HEA] → VIR 61, HEA 29 (/32), total 281.25; active: VIR 93, HEA 29, total 381.25 | 4.10.1; E-1.8; EC-01-53 |

---

## 9. Open questions

| ID | Question | Current decision | Evidence that would settle it |
|---|---|---|---|
| OQ-101 | (Checked 2026-12-30: testable, IGT-201 (b). No page says how a flat splits; `W:Vectis_Incarnon_Genesis` §Known Bugs (rev 2820319) says only that each type is "correctly calculated") How is the Incarnon flat split across types (restates OQ-030)? | proportional to `Bw_t + V_t` | Braton Prime or Furis with the "+X base damage" perk on a Simulacrum target with a known type modifier (e.g. Grineer, Impact ×1.5): per-type damage numbers before and after selecting the perk |
| OQ-102 | (Checked 2026-12-30: testable, IGT-201 (a), high priority. The pages support B' without a number: "Elemental bonuses calculate using the full base damage" (`W:Damage/Calculation` §Quantization, rev 2839192), and the flat of Miter's Plentiful Mayhem "is affected by physical mods, elemental mods" (`W:Miter_Incarnon_Genesis` §Evolutions, rev 2814448)) Do elemental bonuses use the base including the Incarnon flat (B') or the original base? | B' (UNVERIFIED) | IGT-201 (a): Furis with Primed Heated Charge and the +28 perk, 127.5 against 81 |
| OQ-103 | (Checked 2026-12-30: changes no result: no exilus weapon mod adds an element (scan of 157 exilus mods, 2026-12-28)) Position of the exilus slot in the combine order (overview OQ-024) | after slot 7 (position 8) | only testable once an exilus weapon mod with a primary element exists; recheck `Module:Mods/data` after each update |
| OQ-104 | (Checked 2026-12-30: testable. Neurotoxin: IGT-82; `W:Dual_Toxocyst_Incarnon_Genesis` (rev 2839231) does not say whether it combines. The position of Frenzy: on the list of HUMAN-1 (#108, no. 2), which SPEC-98a words) Primary elements from innate weapon passives, Incarnon perks and weapon arcanes: does Dual Toxocyst's Neurotoxin (Toxin) combine at all? At which position do Neurotoxin and the passive Frenzy stand? (That Frenzy combines is settled: `W:Dual_Toxocyst` §Notes.) | Neurotoxin combines; both stand after the exilus slot and before warframe arcanes and innate elements (UNVERIFIED) | A headshot starts Frenzy and Neurotoxin together, for 3 s each, so every test shot in that window has Frenzy's Toxin. (1) Neurotoxin, IGT-82: one Cold mod (+0.9), body shot within 3 s of a headshot, with and without the perk. Without it: Viral 61/32. With it: Viral 83/32 (it combines), or Viral 61/32 and a separate Toxin 22/32. (2) Position, without the perk: Cold in slot 0, Heat in slot 1, same shot: Blast 58/32 + Toxin 32/32 (ours), or Viral 61/32 + Heat 29/32 (Toxin first). The weapon has no innate element, so it cannot tell position 9 from the innate group |
| OQ-105 | (Checked 2026-12-30: changes no result beyond the rounding: the default is the page's own rule, elements "count separately as a sum of their final element" (`W:Damage/Calculation` §Quantization, rev 2839192); two separate Radiation shares would differ by at most 1/32 of the base, 3.1 % on an unmodded Tenet Detron) Does a mod-made secondary add to an innate secondary of the same type (Tenet Detron + Heated Charge → one Radiation of 79.04 per pellet before quantization; Tenet Glaxion MAG valence + Stormbringer, TV-01-31)? | yes | Tenet Detron with Electricity valence and Heated Charge on a neutral target: one Radiation number per pellet (79.3 after quantization) vs two |
| OQ-106 | (Checked 2026-12-30: testable, IGT-33; the wiki is silent on the hit total.) **High priority since Update 45** (every 3+1 physical riven curse is below −100 %, EC-01-08). Negative per-type values: does a negative type lower the hit total, or count as 0? How do enemy-side terms treat it? What happens when `1 + A ≤ 0`? | keep the sign; the type subtracts from the total (UNVERIFIED; alternative: entry `negative_types` of T-44); no proc weight (`02` E-2.13); Y0 = 0 for `1 + A ≤ 0` (each factor on melee projectiles). Proposed for `05`: negative types are summed without the per-type minimum of 1 and the instance total is floored at 0 | IGT-33: Braton Prime Incarnon Form with a −178.2 % Impact curse and no other mods: 19.7 (subtracts) vs 41.6 (counts as 0) (TV-01-50) |
| OQ-107 | (Checked 2026-12-30: changes no result: the rounding rule is on the page (`W:Damage/Calculation` §Quantization, rev 2839192), and f32 against f64 matters only where a share lies within 1e-6 of a half step) Is quantization evaluated in f32, and how are near-ties resolved? | f64, `floor(abs(r)·32 + 0.5)` | a composition whose `abs(r)·32` lies within 1e-6 of `k + 0.5` in f64 but on the other side in f32; damage numbers on Simulacrum |
| OQ-108 | (Checked 2026-12-30: testable for the base-damage bucket, IGT-203. The weights are answered: other physical bonuses "affect the weighting", and the talons have "no interaction with Bind, Marrow nor Rend" (`W:Focus/Madurai` §Phoenix Talons, rev 2834858). Whether Impact mods multiply Unairu's Impact is unanswerable from the pages: with Primed Heavy Trauma and no other mod a hit of Lecta (no innate Impact) would be 138 % higher) Phoenix Talons with stance physical bonuses, with Unairu Impact, and with the base-damage bucket (overview OQ-020); Unairu Impact scaled by Impact mods? | weights `(1 + P_t)(1 + S^phys_t)` (literal reading of `W:Focus/Madurai` line 34); PT not × stance; Unairu not in weights and not × Impact mods; PT × (1 + A) | IGT-203; a weapon without Impact with Unairu and an Impact mod |
| OQ-109 | (Closed 2026-12-30: answered, `m·Str − 1`: Neutralize's multiplier "is subtracted by 1 before being added to the weapon's Weapon Damage bonus, thus giving a real Damage Multiplier of -0.85 at 12% Strength", with 0 damage beside Vile Acceleration (`W:Neutralizer` §Notes, rev 2838795). Lizzie (`W:Exalted_Solo`, rev 2816202) and Corecracker (`W:Corecracker`, rev 2839423) are described with the same word, "additive"; the same form is inferred for them) Exalted model 2 form (Neutralizer, Lizzie, Corecracker; field BP-10): `A += m·Str − 1` or `A += m·Str`? | `m·Str − 1` (level `stated` for Neutralizer, `inferred` for the other two) | none needed; TV-01-24 |
| OQ-110 | (Checked 2026-12-30: testable, IGT-213 (c). The page names no fallback; the sister mod keeps Impact "as when adapting to an enemy without any health type" (`W:Reactive_Storm`, rev 2834872), which supports "nothing") Sentient Incision against targets whose health type is not on the page's list (Stalker, Tenno, Neutral): no element, or a fallback? (Non-combining is settled by the mod description.) | nothing | IGT-213 (c) |
| OQ-111 | (Checked 2026-12-30: explosions are answered, yes: 26.0.7 fixed "the Elemental bonus only being applied to the 'on impact' of the projectile itself and not the explosion" (`W:Kuva_Ogris` §Patch History, rev 2813923). Slams are unanswerable from the pages: `W:Kuva_Weapons` §Elemental Bonus (rev 2805841) says only "applies as weapon base damage". Without the bonus the heavy slam of a Kuva Shildeg with a 60 % valence would deal 37.5 % less) Does the progenitor bonus apply to AoE child attacks and to slams? | yes | a Kuva melee slam, with the valence on and off (compare with an unvalenced copy) |
| OQ-112 | (Closed 2026-12-30: answered, yes, by the rounding rule of `W:Damage/Calculation` §Quantization (rev 2839192): 4.55 / 182 × 32 = 0.8, which rounds to 1. §Trivia of the same page and `W:Shattering_Impact` still give the result of the old grid of sixteenths; the formula is the maintained statement) Galatine Impact after U40 (1/32 of the base instead of 0): does Shattering Impact now trigger? Re-checked on 2026-12-30: Update 45 does not touch the grid, and `W:Shattering_Impact` still names Galatine as rounding to 0 | 1/32 rule | – |
| OQ-113 | (Checked 2026-12-30: testable for the overguard layer: on the list of HUMAN-1 (#108, no. 3), which SPEC-98a words. The Zariman row changes no result, because no target reaches it) Bane applicability where no page states it (Orokin sources vs Zariman, unreachable with today's `05` mapping) and for enemies whose type-modifier override differs from their affiliation (Corrupted Jackal, Thrax, Void Angels); F on the overguard layer. Settled: Wolf of Saturn Six and Shadow Stalker take Sentient sources (AC-12) | no; affiliation; F applies on overguard | one hit with and without the bane mod against each such enemy; an Eximus with overguard hit with and without a matching bane |
| OQ-114 | (Closed 2026-12-30: answered, yes: it stacks "additively with other faction multiplier bonuses like Roar and Bane melee mods in the case of non-beast companions with melee weapons", and "applies a second time to Damage over Time" (`W:Summoner's_Wrath` §Notes, rev 2831455)) Does Summoner's Wrath apply to companion robotic weapons? | yes (companion damage) | – |
| OQ-115 | (Closed 2026-12-30: answered, additive, `W:Faction_Damage_Bonus` §Other Sources, rev 2838941 (overview OQ-019)) Riven faction plus bane: additive (overview OQ-019)? | additive | – |
| OQ-116 | (Checked 2026-12-30: unanswerable from the pages: `W:Reactive_Storm` §Notes (rev 2834872) says "Only Desert Wind's Impact damage is altered" and that Impact mods raise the altered amount, not a word on the talons or Unairu. The default stays, UNVERIFIED. For Desert Wind against Infested (Heat ×1.5) the hit moves by −7.9 % if the talons' share stays Impact, and by +16.8 % if Unairu's Impact converts too) Reactive Storm: does the Phoenix Talons share of Impact convert, and does Unairu Impact? | PT share converts, Unairu does not | Desert Wind with Reactive Storm, Phoenix Talons and an Unairu order: per-type numbers vs Infested |
| OQ-117 | (Closed 2026-12-30: answered, A: `W:Universal_Weapon_Bonuses` §Damage (rev 2835622) lists Absorb beside Vex Armor, Provoked and Vigorous Swap, which add to Serration, and `W:Absorb` (rev 2832209) calls it additive) Absorb: `W:Absorb` line 14 calls it an "additive weapon damage bonus" without naming the partner bucket (Arcane Rise, Provoked and Primary Plated Round are settled by their pages) | A | – |
| OQ-118 | (Closed 2026-12-30: answered, yes: beside another Toxin mod or innate Toxin, Proton Snap "will not allow for changing of elements, and will instead work based on where the first Toxin mod is placed (including Proton Snap)" (`W:Proton_Snap` §Notes, rev 2804218). Without another source of the element nothing changes: the element takes part only while it is active) Does an inactive conditional element hold its combine position? | the slot is held, active or not; the amount counts only while active (section 4.10.1). Stated for Proton Snap, assumed for every other conditional element | – (TV-01-28, TV-01-70) |
| OQ-119 | (Checked 2026-12-30: unanswerable from the page: it "combines with modded elements" (`W:Theorem_Demulcent` §Notes, rev 2651493), but its example has a single mod. The default stays, UNVERIFIED. On the Battacor of TV-01-38 (b) the damage moves by −0.7 % and the types change from Blast and Toxin to Gas and Cold) Position of warframe-arcane elements (Theorem Demulcent) relative to mods and innate elements | position 10: after every weapon-side position, before the innate group | (1) Battacor, Hellfire slot 0, Cryo Rounds slot 1, Theorem Toxin: Blast + Toxin (ours) vs Gas + Cold (arcane first), TV-01-38; (2) Amprex (innate Electricity), Cryo Rounds slot 0, Theorem Toxin: Viral + Electricity (ours) vs Magnetic + Toxin (arcane after innate) |
| OQ-120 | (Checked 2026-12-30: decided by SPEC-15) Flat damage additions after the base mods. **Closed by definition for sources with a BP-08 row** (section 4.6): Secondary Dauntless is `base`, Miter's Plentiful Mayhem `after_damage_mods`. Open for the others: Ballistic Battery (after base-damage bonuses), Volt passive (after base and elemental bonuses), Energy Channel (after the crit multiplier, `F:core` §3.3, `W:Calculating_Bonuses` lines 106-108), decrees Fragile Vanity "base damage equal to 5% of your remaining armor" and Storm Caller "Electricity damage is added after base damage increases" (`W:Decree` lines 477-480, 511-514) | in scope since 2026-12-29 (overview §1.2); no rule yet, ticket SPEC-15 writes it; until then they are not computed | one hit with and without Ballistic Battery on a mixed-type weapon to see whether the flat is quantized |
| OQ-121 | (Checked 2026-12-30: changes no result of the game: a question about our evaluator, which `08` settles by comparing EV with MC) EV composition: is the 64-state enumeration limit of E-1.14 and its approximation accurate enough? | exact ≤ 64 joint states; beyond, combining primaries enumerated, the rest by expectation | `08`'s EV-versus-MC comparison on builds with many independent conditional elements (Proton Snap, Theorem Demulcent, Valence Formation, Melee Exposure, conditional physical bonuses) |
| OQ-122 | (Checked 2026-12-30: testable, IGT-213 (d). `W:Reactive_Storm` (rev 2834872) is silent; the element of the sister mod "does not scale status damage" (`W:Sentient_Incision` §Bugs, rev 2831797)) Does Reactive Storm's converted element scale its DoT (Heat, Electricity, Toxin, Gas vs Infested, Anarchs, Narmer, Infested Deimos)? | no (`dot_scaling` false: converted base, not a bonus) | IGT-213 (d) |
| OQ-123 | (Checked 2026-12-30: mostly answered. Landslide: "Ability Strength is multiplicative to base damage modifiers" (`W:Landslide`, rev 2828461, changed on 2026-12-10), model 1. Concentrated Arrow's explosion carries the Strength icon at 500 (`W:Concentrated_Arrow` §Notes, rev 2821676), so it scales. Exalted Shadow rank 1: 125, the newer text of `W:Exalted_Shadow` (rev 2816185). Left: Shattered Lash, unanswerable while `W:Shattered_Lash` (rev 2821431) keeps the wording that Landslide has dropped; with Pressure Point at 200 % Strength a purely additive reading would deal 27 % less) Exalted Strength details: Strength scaling of attacks whose page gives no Strength value (Artemis Bow Concentrated Arrow explosion); "Ability Strength is additive and multiplicative to base damage" (Shattered Lash, formerly Landslide); Exalted Shadow rank values (100 / 125 vs 100 / 150 at rank 1) | m_str on every attack; model 1; 125 | Shattered Lash at two Strength values, with and without Pressure Point |
| OQ-124 | (Closed 2026-12-30: answered, no: "The electricity damage gained from shooting through an orb does not merge with other elements" (`W:Simulor` §Notes, rev 2814713). `W:Buffing_Fields` (rev 2829888) still says "needs testing"; the weapon's page beats it) Does the Simulor field Electricity combine with weapon elements? | no (as Electric Shield and Mutalist Quanta) | – |
| OQ-125 | (Checked 2026-12-30: testable, IGT-213 (a), (b). `W:Reactive_Storm` (rev 2834872) still has no entry for the two factions; `W:Sentient_Incision` (rev 2831797) has both) The two factions of Update 45 in Table 4.10-A: which type does Reactive Storm pick against Fornax Drowners and Sump Dazannah (its page lists neither)? Does Sentient Incision's Impact against Sump Dazannah scale with Impact mods or join Tau? | Reactive Storm as Sentient Incision: ELE, and IMP (stays); Incision's Impact is a fraction of the total base, not scaled, not merged | IGT-213 (a): Desert Wind with Reactive Storm against a Drowner and a Sump Bushi; (b): Venato with Sentient Incision and an Impact mod against a Sump Bushi |
| OQ-126 | (Checked 2026-12-30: testable, IGT-08 (a) and (c); the other parts wait for a weapon or a mod that does not exist yet.) Tau step: order of two physical rows of one riven; does the next type take over when the first named one is present but at or below −100 % (settled for an absent first type: `W:Deconstructor`, section 4.12); does innate Tau join the sum; does an exilus mod count at position 8; does a physical bonus from a perk or buff name a type? | last displayed row first; yes; yes; yes; no | IGT-08 (a) for the riven, (c) for a first type below −100 %. Innate Tau and the exilus slot: testable only when a weapon has both Tau and physical base damage, or an exilus mod gives physical damage. Perk: Destreza's Incarnon Puncture bonus with a Sensate mod and no physical mod |
| OQ-127 | (Checked 2026-12-30: testable, IGT-09.) Phoenix Talons when the largest physical type is merged: what happens to its share? | it stays a separate amount of the plain type (as overview E-2) | IGT-09: Fragor Prime with Heavy Trauma and Sensate Strike, Phoenix Talons on and off (TV-01-51) |
| OQ-128 | (Checked 2026-12-30: testable: IGT-47 for (a), IGT-214 for (b) and (c), R2-T11 for (d).) Flat base damage: (a) Secondary Dauntless: per pellet, proportional split, outside the CO base, on every attack? (b) once per shot on Lato and Lato Prime too? How do extra multishot pellets share a `once` flat? (c) is X_a multiplied by G_F and by a multiplying CO factor? (d) does the flat reach the blast of a projectile form no page names? | (a) yes to all; (b) yes, each extra pellet carries x/N0; (c) yes; (d) yes | (a) IGT-47; (b) IGT-214 (a), after R2-T4; (c) IGT-214 (b); (d) R2-T11 |

Notes for the manager (proposed changes to other documents, not applied here; kept as history, the notes of the Update
45 round are in the closing comment of ticket SPEC-01). Status 2026-11-24: the overview adopted notes 1-3, 5-8, the
overview half of note 9 (§7.2 row) and note 11 (§1.3 excludes flat additions); `03` §9.3 adopted the `03` half of note 9
and `08` §5.10 adopted note 10; the others remain proposals for `04` and `05`. Status 2026-12-30: note 11 is overtaken
by OQ-120.

1. Overview OQ-002: the Zhuge Prime catalogue row ("real in-game value is 48.4375 for both the base damage and
   aptitude damage", `W:Condition_Overload_(Mechanic)` line 371) is direct evidence that the CO part is multiplied by
   the quantized composition and that the grid is 1/32; the second half of OQ-002 (Incarnon flat in the scale) is
   unobservable under D-005's proportional split (section 4.13) and reduces to OQ-030 and OQ-102.
2. Overview E-2: for combined elements `B'_t` must be read as the summed innate base of the group (E-1.9); suggest a
   one-line note.
3. Overview OQ-024: the U38 rule (augment, decree and blessing elements are non-combining) settles the position
   question for Nourish, Valence Formation, field elements and augments (they have no position); the exilus slot,
   hypothetical weapon-arcane or Incarnon primaries and warframe-arcane elements remain open (OQ-103, OQ-104,
   OQ-119).
4. `04` catalogue rows to align with this document (01 now uses `04` §3.2's default rule "+X % damage → A", replacing
   its former "otherwise G"): Arcane Rise, Cascadia Flare, Primary Bulwark are sourced A (`W:Arcane_Rise` line 26,
   `W:Cascadia_Flare` line 54, `W:Primary_Bulwark` line 32) and Absorb is stated additive (`W:Absorb` line 14), so
   their "UNVERIFIED" tags can go; Theorem Demulcent is a combining element of the Residual zone's type
   (`W:Theorem_Demulcent` lines 34-39), not weapon damage; Laetum Overwhelming Attrition is a class (b) buff, +4.00 per
   stack × 3 for 10 s, triggered by a hit that neither crits nor applies a status (`W:Laetum` lines 147-149), not a
   per-instance gate; Fireball Frenzy, Shock Trooper, Freeze Force, Thermal Transfer, Venom Dose and Smite Infusion
   need the filter "not exalted weapons" (Table 4.10-B); Arca Titron Slam Capacitor needs a row (+2.50 per charge,
   5 charges, on kill, consumed by the next slam; `W:Arca_Titron` lines 27-35).
5. Overview E-11: use `max(0, 1 + A)` (E-1.11) and state that on melee projectiles the factor is replaced per `04`
   §3.4 with each factor clamped; `04` OQ-428 proposes other E-11 amendments in the same place.
6. Overview T-25: change "Reactive Storm weakness" to "Reactive Storm equipped (weakness derived per `01` Table 4.10-A
   from `damage_faction`)"; no type is chosen by the user (D-101; `W:Reactive_Storm` §Patch History, 38.5.5: "consistent
   regardless of Mods … never choosing a Physical Damage type").
7. New toggle: exalted ability rank (0-3, default 3) per exalted weapon (section 4.3; `W:Exalted_Weapon` §Notes).
8. Overview §2.4 `str_base_mult`: read "Str·R_r for model-1 exalted weapons (R_r = 1 at ability rank 3), else 1".
9. `03` §9.3 stays the owner of the elemental DoT membership rule (`dot_elem`, overview §2.4); `01` E-1.15 only sums
   the contributions flagged by it. Proposed for `03` §9.3: (a) add Sentient Incision to "Excluded everywhere"
   (`W:Sentient_Incision` line 46: "Elemental damage from this augment does not scale status damage of the
   corresponding element"; `01` Table 4.10-B); (b) say that sources `04` does not catalogue (ordinary elemental and
   riven element stats, spliced and secondary-element mods, Sentient Incision, Reactive Storm) take their
   `dot_scaling` flag from `01` section 4.10.5 and Table 4.10-B, and that E^dot_t may be read as `elem_dot_sum[t]`
   (E-1.15). Overview §7.2 could add the row "Elemental DoT membership (`dot_elem`): owner `03` (rule); per-source
   `dot_scaling` data `04` (catalogue) and `01` (section 4.10.5, Table 4.10-B); sum `elem_dot_sum` `01`".
10. `08` §5.10: list ST-2/ST-3 (composition and quantization) as a nonlinear stage; class (c) element contributions
    under `simulated` enter E-1.14 as active-with-probability-u_e states, never as the point value `u_e·v·m_e`.
11. Overview §1.2/§1.3: decide on flat damage additions (OQ-120): exclude them spec-wide, or define a flat slot (an
    X-like base flat, and a post-A per-type flat whose quantization is UNVERIFIED).
12. `05` §4.2: if a data string ever maps to the Zariman affiliation, Table 4.15-B's Zariman row becomes reachable;
    today it is not (Thrax and Void Angels are Neutral by affiliation).

---

## Review notes

Two verifier reviews were checked against the sources; every issue whose evidence held was applied. Rejected in
whole or in part:

- Instance-outcome-conditional members of A (Laetum Overwhelming Attrition): rejected; `W:Laetum` line 147 makes it an on-hit buff for later hits, so it is an ordinary class (b) member (Table 4.8-A, EC-01-60) and `04`'s row is flagged (note 4).
- Renumbering E-1.1b to E-1.2 and shifting the rest: used E-1.13 instead, because `07` and `docs/architecture/` cite E-1.1, E-1.3 and E-1.9.
- OQ-117 reduced to "Absorb only" vs "Arcane Rise only": the reviews disagreed; all four pages state the bucket (Absorb line 14 says "additive" without naming the partner), so only Absorb's partner stays open.
- "`04` does not catalogue Fireball Frenzy … Summoner's Wrath": outdated for the reviewed `04` (§5.6, §5.13); values are added here only for Sentient Incision, Reactive Storm and Chromatic Blade, plus the missing filters.
- Adding the Dominus Temper and Inner Absorption decrees to Table 4.8-A: not done; decree scope follows `04` §5.11 (out of scope), their stated buckets are recorded for a later mode.
- Enraged "bucket UNVERIFIED": the bucket is sourced (`W:Enraged` line 31).

Follow-up round (2026-11-24), applying the requests other documents made of this one after their revisions:

- E-11 wording (overview): §4.14 now states E-11 as revised: ρ_co on `multiplying` rows (Tenet Agendus heavy waves
  0.2), κ on `adding` pellets j ≥ 1 (Tenet Detron 0.65), `B_co = ρ_co·B_ref` or the fixed `B_co^abs`, the final
  `Y ← max(0, Y)`, and the stance-scaled bases with r_in (`04` E-4.3, E-4.6). The sentence "the overview's E-11 has
  no clamp" is replaced (adopted). `04` E-4.5 still writes the two-bucket factors without the clamp; §4.14 keeps
  the clamped form, which overview E-11 ("per-factor clamped two-bucket form") also states.
- Exclusion rule (`04` §5.3): R2 now admits a conditional base-damage line only through its `04` catalogue entry and
  excludes uncatalogued conditional lines (new EC-01-63).
- Stale toggle pointers: the exalted rank is T-31 (§2, E-1.1) and the Reactive Storm input is T-25 / D-101 (§2);
  section 9's notes record which proposals the overview adopted.
- S_j and H_j as ST-1 base factors (overview E-1, §3.1a, §3.3): §1's stage table, §4.7 (new paragraph on the
  stance-scaled base) and the "Not members" list of §4.8 no longer put the stance or heavy multiplier in `G`. TV-01-26
  relabelled (S as a base factor; ω read from B'_t,j, so 39.6, 19.8, 677.16); r, q, Y0 = 1049.4 and the totals are
  unchanged (rechecked with python3).
- Stale cross-references (2026-11-24, later): `04` E-4.5 now clamps each factor, so §4.14 no longer says it lacks the
  clamp (the note above on E-4.5 is superseded); `03` §9.3 now lists Sentient Incision under "Excluded everywhere" and
  reads E^dot_s as `elem_dot_sum[s]` (§4.10.5 updated); section 9's status line records that `03` adopted the `03`
  half of note 9 and `08` §5.10 adopted note 10; the closing paragraph of §4.10 (after E-1.14) now says so too.

Update 45 round (2026-12-30), ticket SPEC-01, one line per cluster; the evidence is in the register and in the findings
it names:

- AC-02: new step E-1.16 (§4.1, §4.12) with T, O_phys and field BP-25; Tau stays out of the element pairing (§4.10.1,
  §4.11); Sensate mods in Table 4.10-B; E-1.9 reads the combined type; OQ-126, EC-01-64, EC-01-65, TV-01-45 to TV-01-50.
- AC-21: §4.9 (Phoenix Talons takes no part; its share stays, OQ-127), §4.10.4 and E-1.9 (Reactive Storm does not
  convert Bind), side effects listed in §4.12; EC-01-66, TV-01-47, TV-01-51.
- AC-118: §4.10.1 quotes OQ-024 as "after slot 7 (position 8)". E-1.7 now hands PT_t to E-1.9, which has the form of
  overview E-2; no value changes.
- AC-05: values of the 40 mods in §4.9; the seven old vectors are formula vectors with literal inputs; TV-01-40 to
  TV-01-44 carry today's values. TV-01-13 and TV-01-20 change only in the wording of their inputs.
- AC-12: Tables 4.15-A to 4.15-C, the per-enemy override `faction_mod_group`, OQ-113, TV-01-58. The value of the
  Kinbound pair is `04` §9's (AC-13).
- AC-04: Table 4.10-A has Fornax Drowners and Sump Dazannah; what Reactive Storm picks is UNVERIFIED (OQ-125).
- AC-30: §4.6 sums the flat sources, Secondary Dauntless among them; X_a and BP-08; E-1.11; OQ-120, OQ-128, TV-01-52.
- AC-35: §4.6, which attacks receive the flat (BP-06); Destreza and Obex off as known bugs.
- AC-175: §4.6, Lato Vandal is no evidence for "per pellet"; the Lato line counts once per shot; TV-01-53.
- AC-94: §4.6 and §4.7, the light stance multiplier leaves out the flat (BP-07); TV-01-54.
- AC-33: §4.6 points to the perk catalogue of `04` §5.12 and its key.
- AC-55: Corecracker in Table 4.3-A (36 exalted entries), BP-10, OQ-109, TV-01-55.
- AC-92: §4.3, Glory's alternate fire has A = 0; EC-01-69.
- AC-09: §4.2, Tombfinger and Sporelacer are a direct attack and a radial child.
- AC-34: §4.4 and D-009 name Ruvox, §4.10.1, EC-01-27 and OQ-104 name Neurotoxin; EC-01-70, TV-01-56. The same
  sections name Dual Toxocyst's passive Frenzy, which combines (AC-08; its row in `04` §5.12 is SPEC-04g's).
- AC-112: §4.8, R2 to R4 classify a line by its text; TV-01-57.
- AC-07: Table 4.8-A and EC-01-45 point to BP-03 and `04` §3.1; the hand list of attacks is gone.
- AC-36: Devastating Attrition among the non-members of A.
- AC-120: §4.8, the class of a mod comes from its folder. The part on the 1×-headshot list concerns `02`; this document
  does not use the list.
- AC-130: §4.8, Duality and Hall of Mirrors out of the G_F list, Furious Javelin with its factor.
- AC-27: Table 4.10-B and §4.10.5, Arcane Thermodynamic. Elemental Focus gives status chance only and gets a sentence,
  no row; TV-01-59.
- AC-06: EC-01-08, new curse ranges. AC-56: EC-01-08 and OQ-106, clamp for the proc weights, `negative_types` of T-44
  for the hit total.
- AC-136: EC-01-62 and Table 4.10-B, scope by `Class`; TV-01-59.
- AC-64: §4.14 quotes overview E-11 without κ, with the factor O.
- AC-01 (this document's part): every row of §7 and every question of §9 that cites a patch number was checked against
  Hotfix 45.0.5.1: D-001 (U40), D-101 (38.5.5) and OQ-112 (U40). Update 45 changes none of them; D-101 gains the
  exception for Bind.
- Inspiration parity removed (owner decision of 2026-12-28): the switches for it, the values computed in its style, the
  paragraph of agreements in §7, the user-chosen type of D-101. Removed ids, not to be reused: EC-01-57, D-105 (its rule
  stands in §4.10.1 and EC-01-53) and D-106 (its rule stands in Table 4.8-A).
- Scope (owner decision of 2026-12-29): §1, §4.3, §4.4, §4.8, Table 4.10-B, Table 4.15-A, EC-01-40, EC-01-43 and
  EC-01-56 follow overview §1.2; what another ticket has yet to write is named with that ticket.
- Not applied in that ticket: the answers of research round three to questions of §9 (ticket SPEC-11a, below) and the
  rules for flat damage after the base mods beyond the two sources of §4.6 (ticket SPEC-15).

Open questions checked (2026-12-30), ticket SPEC-11a, from research round three
(`research/findings/round3-open-questions-00-03.md`); every cited page was opened again on that day:

- 28 questions: 7 answered and closed, 12 testable (the row names the test), 4 change no result (OQ-103, OQ-105, OQ-107,
  OQ-121), 4 unanswerable from the pages, each with the size of the uncertainty (OQ-111, OQ-116, OQ-119, OQ-123), 1 decided
  by SPEC-15 (OQ-120). A question with several parts is counted once, by the part that is still open. OQ-125 to OQ-128 are
  newer than the research; their pages say today what the rows say.
- Rules changed: an inactive conditional element keeps its place in the combine order (R3-QA-05: §4.10.1, E-1.8, EC-01-53,
  TV-01-70; OQ-118).
- Marks removed: model 2 of E-1.1, D-104 (R3-QA-16), Landslide, Exalted Shadow and Concentrated Arrow in §4.3, Summoner's
  Wrath, riven faction, Simulor, Absorb (R3-QA-15). TV-01-24 has a case (e), the page's own example.
- Decisions without a question that the research looked at and that stay: the hook of D-009 adds converted damage to the
  target type (Ruvox is a case today, but its base has no Puncture to add to).
