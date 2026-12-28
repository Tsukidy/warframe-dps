Status: cross-checked (2026-12-28, one verifier pass)

# Audit 2026-12-28: Melee weapon edge cases and detection patterns

## 1. Scope and method

Read: spec `07-melee.md` §4 to §9, §11 to §13 in full; `04` §3.4 (melee projectile buckets), §5.12 (weapon passives), the melee
rows of the §2.14 catalogue; `00` §1.4 and §6.1. Every "the spec does not mention X" below is a grep over all of
`docs/mechanics/`. Wiki markup is stripped from quotes, and a quote may join a bullet with its sub-bullet.

Sources, with the keys used below:

- `D:<weapon>` = `Module_Weapons_data_melee.lua`, `D:Stances` = `Module_Stances_data.lua`, both in
  `research/external/cache/wiki-modules/raw/`. Evaluated in a Lua runtime (lupa), so `addSharedCombos` ran.
- `W:<Page>` = raw wikitext in `research/external/cache/wiki/<Page>.wiki`, fetched 2026-12-28. I fetched the page of every
  melee weapon (all 253 records), printed every "Characteristics" section, and read "Notes", "Bugs" and "Tips" of the flagged ones.
- `R:<page>@<revid>` = an old revision, `https://wiki.warframe.com/index.php?oldid=<revid>&action=raw`.
- `JS(v5.07)` = `research/external/inspiration/min.pretty.js`.

Method: (1) a script counted fields and listed rare fields and outliers in both modules; (2) slam, throw, heavy and stance ratios
were computed against the Normal Attack total; (3) the modules and the `Melee` page were diffed against the revisions the spec was
written from (`R:Module:Weapons/data/melee@2820919`, `R:Module:Stances/data@2815256`, `R:Melee@2824621`).

**Not covered.** Condition Overload ratio math (another auditor). Zaw parts beyond checking that no `WindUp` field exists.
The Public Export is not in this container, so PE numbers quoted by the spec were not re-checked. Finisher multipliers were checked only
for the two rows that changed. Drifter and Conclave behaviour was ignored. Nothing here was tested in the game.

**Verification pass (2026-12-28).** A second agent opened the sources of all 31 findings and of the rows of sections 3 and 4, and reran the calculations
on the modules; each finding ends with its verdict. AUD-ML-32 to 34 were added then. In section 6 only the expected numbers of tests 1, 3 to 5, 8, 9 and 11 were
recomputed. Section 7 was only partly re-checked (module counts, stance data diff, slam ratios, table 9-C ratios), and section 5 follows from the findings.

## 2. Findings

### AUD-ML-01 Pseudo-exalted weapons are evaluated at combo 1x, ignoring Initial Combo and the plan's own recasts
- Severity: critical (all 8 `POWER_WEAPON_LITE` records: Shadow Clones, Landslide Fists, Shattered Lash, Whipclaw and Primes)
- Kind: flaw
- Spec location: 07 §6.10 E-7.44 (lines 720-728), §8.1 `cycle_loop` (line 935), T-11 in 00 §6.1 (line 1032)
- Spec says: "c_ab: +20 per recast within 5 s of the previous cast"; "Recasting is an external event: without T-11 the engine uses
  M_ab = 1 (Decision)". There is no Initial Combo, combo-chance or combo-duration term.
- Evidence:
  - `W:Landslide_Fists` §Characteristics: "Initial Combo is affected by mods (e.g., Corrupt Charge, Galvanized Reflex). Even if the
    combo UI is not shown, Initial Combo does provide the corresponding damage multiplier." The same text is on `W:Shadow_Clones`,
    `W:Shattered_Lash`, `W:Whipclaw_(Weapon)`.
  - Same section: combo duration "is affected by mods (e.g., Body Count)" and starts from 5 s; combo gain "is affected by
    Additional Combo Count Chance mods … each proc of the effect only awards one additional hit alongside the initial 20".
  - The spec contradicts itself: `cycle_loop` recasts every T_cyc = 1/AS = 1 s, inside the 5 s window, so its own E-7.44 would ramp.
  - Calculation (one cast per second, 21 casts in a 20 s window, `M = min(12, floor((IC + 20n)/20) + 1)`):

    | Initial Combo | first cast | mean M over 20 s | spec default |
    |---|---|---|---|
    | 0 | 1 | 8.86 | 1 |
    | 30 (Corrupt Charge) | 2 | 9.38 | 1 |
    | 111.84 (Corrupt Charge + 4 stacks Galvanized Reflex) | 6 | 11.0 | 1 |
- Proposed correction: give these weapons an ordinary combo state: `c_ab(0) = IC`; every cast adds `g_ab + x_cb` after its damage;
  timer `D_cb` from E-7.12 with D0 = 5 s (Ability Duration scaling stays UNVERIFIED, see below); `M_ab = clamp(floor(c_ab/20) + 1, 1, 12)`;
  steady state 12x when `T_cyc < D_cb`. T-11 becomes an override, default `simulated`. `g_ab = 20` per cast.
- Open conflict to keep: Shadow Clones. `W:Shadow_Clones`: "Each enemy hit will increase combo count by 3 hits". `W:Blade_Storm` and
  U38.5 patch text (`W:Exalted_Weapon`): 20 per recast. Precedence (patch note) gives 20; the weapon page is the more specific one. Test 6.7.
- Confidence: high for the Initial Combo part and the self-contradiction; medium for the numbers a real player reaches (cast rate is a player choice).
- Verification: confirmed (2026-12-28): all four weapon pages say it (Shattered Lash in other words: "benefits from … Initial Combo"); 07 §6.10 names Body Count and Power Spike in prose but E-7.44 has no term for them or for Initial Combo; the default M_ab = 1 is a declared Decision. Reran the table: 8.857, 9.381, 11.0. The ability cast adds 20 when it hits at least one enemy, also on the first cast. `W:Shadow_Clones` also says Melee Crescendo raises the initial ability combo permanently.

### AUD-ML-02 The light stance multiplier does not multiply the Incarnon flat damage on Ack & Brunt, and possibly on every Genesis melee weapon
- Severity: major (sourced for Ack & Brunt only; if general, all 24 Incarnon Genesis melee records with a flat Evolution II perk, on every light strike above 100 %)
- Kind: flaw (an UNVERIFIED Decision that a wiki page now contradicts for one weapon)
- Spec location: 07 §7.2 E-7.20 (line 776) and line 807, OQ-725; 00 §3.3
- Spec says: `B'_{j,t} = S_j · (Bw_t + V_t + X_t)`; "No game source covers it".
- Evidence: `W:Ack_&_Brunt_Incarnon_Genesis` §Known Bugs: "The '''+150''' damage of both Evolution II perks is '''not''' affected by
  Stance multipliers." This agrees with the sourced heavy rule (`W:Melee` §Heavy Attack Damage: the increase "is not multiplied by the
  Heavy Attack Multiplier, but is multiplied by the combo multiplier").
- Calculation, Ack & Brunt (B = 149, X = 150), one strike, no mods:

  | S | spec `S(B+X)` | corrected `S·B + X` | spec too high by |
  |---|---|---|---|
  | 1 | 299 | 299 | 0 % |
  | 2 | 598 | 448 | 33 % |
  | 3 | 897 | 597 | 50 % |

  Over the Final Harbinger Neutral loop (Σ S = 21 over 11 strikes) the spec is 31 % too high.
- Proposed correction: use `B'_{j,t} = S_j · (Bw_t + V_t) + X_t`, the same form as E-7.20b, as the default for every Genesis melee weapon, still marked
  `UNVERIFIED` except for Ack & Brunt, with OQ-725 kept open and the global toggle of §5 for the old form; update 00 §3.3, `01` line ~309 and TV-07-04 (1,669.5 instead of 1,828.5).
- Confidence: medium. The page lists it as a bug of one weapon. Test 6.1 on a second Genesis weapon would settle whether it is general.
- Verification: corrected (2026-12-28): the quote is real, but it stands under "Known Bugs" of one weapon and no other Genesis melee page mentions stance multipliers and the flat. Severity lowered from critical to major and the scope stated. The new form is still the better default (two wiki statements point to it, only the inspiration to the old one). Reran the numbers: 21 / 11 loop 1.314, TV-07-04 1,669.5 against 1,828.5.

### AUD-ML-03 Sarpa fires one bullet per shot instead of five
- Severity: major (Sarpa ranged damage, combo gain and status rolls are 5x too low)
- Kind: flaw
- Spec location: 07 §9.5 E-7.45 (line 1253)
- Spec says: "pellets = floor(MS) + Bernoulli(frac(MS)) (… MS from the attack's Multishot)".
- Evidence: `D:Sarpa` `Ranged Attack` has no `Multishot`; it has `BurstCount = 5, BurstDelay = 0.05` and damage 35 (10.5 + 3.5 + 21).
  `W:Sarpa` §Characteristics: "firing out 5 bullets in quick succession … Each bullet in a burst affects the Melee Combo Counter".
  §Bugs: "a 4x multiplier from the 175 Shot damage": 175 = 5 x 35. `BurstCount` occurs in `06` but not in `07`.
- Proposed correction: in E-7.45, one Ranged strike fires `BurstCount` (default 1) sequential bullets at `t + i·BurstDelay`, each with its
  own multishot roll: `instances = BurstCount × pellets`. The combo gain is per bullet. A Tennokai event stays one per shot.
- Confidence: high.
- Verification: confirmed (2026-12-28): `BurstCount = 5`, no `Multishot`, 35 per bullet in the module; the page text and `4 x 175` agree; no line of `docs/` handles it (only `06` has BurstCount, for guns). See also AUD-ML-34.

### AUD-ML-04 Seven melee projectile attacks get melee damage mods that do not apply to them
- Severity: major
- Kind: flaw
- Spec location: 04 §3.4 table (line 880) and rules M3, M4 (lines 893-894)
- Spec says: Tenet Agendus, Ceramic Dagger, Ack & Brunt and Hate Incarnon projectiles are `single_bucket` = `1 + A_m + A_w`, so Pressure
  Point counts. Caustacyst, Tatsu and Okina projectiles are not named, so M4 makes them `standard`, and Pressure Point counts there too.
- Evidence:

  | Attack | Quote |
  |---|---|
  | Tenet Agendus `Energy Disk` | `W:Tenet_Agendus` §Tips: "Unaffected by Melee Damage Mods like Primed Pressure Point"; also `W:Condition_Overload_(Mechanic)` §Melees |
  | Ack & Brunt `Spectral Axe` (+ explosion) | `W:Ack_&_Brunt_Incarnon_Genesis`: "not affected by the stance mod, combo multiplier, … or melee damage bonuses like … Pressure Point" |
  | Ceramic Dagger `Spectral Dagger` (+ explosion) | `W:Ceramic_Dagger_Incarnon_Genesis`: "Damage is not affected by … melee damage bonuses like Pressure Point" |
  | Hate `Spectral Blade` (+ explosion) | `W:Hate_Incarnon_Genesis`: same sentence |
  | Okina, Okina Prime `Spectral Dagger` (+ explosion) | `W:Okina_Incarnon_Genesis`: "not affected by melee damage bonuses" |
  | Caustacyst, Coda Caustacyst `Corrosive Wave` | `W:Caustacyst` §Notes: "Wave damage is not affected by melee damage increases such as Pressure Point" |
  | Tatsu, Tatsu Prime `Soul Swarm Projectile` | `W:Tatsu` §Notes: "not affected by melee damage bonuses like Pressure Point or Arcane Fury" |

  All of these pages state that universal bonuses (Arcane Arachne, Vigorous Swap, Vex Armor) do apply; for Tatsu the statement is on the
  `W:Tatsu_Prime` page only ("Souls' damage is affected by universal base damage sources like Arcane Arachne, Vigorous Swap, …"). The spec's basis for `single_bucket` is that
  `W:Arcane_Arachne` lists these attacks as "Additively". That list also contains Tenet Grigori, which the spec already treats as
  `universal_only`, so "additively" does not show that Pressure Point applies.
- Size: with Primed Pressure Point (+165 %) the spec is 2.65x too high.
- Proposed correction: set these attacks to `universal_only` (`1 + A_w`). Keep Wolf Sledge and Exodia Epidemic as `single_bucket`: I found no
  such statement for them. `Corrosive Pool` is the opposite case: "affected by melee damage increases such as Pressure Point, but not Condition
  Overload", "not affected by universal base damage increases", "Status Chance is not affected by mods" → bucket `1 + A_m`, `sc_locked`.
- Confidence: high.
- Verification: corrected (2026-12-28): every quote is on its page. Fixed: the Tatsu Prime page does state the universal bucket, so Tatsu is `universal_only` with high confidence; it also says Condition Overload is multiplicative on the souls. 04 line 880 and M3 confirm the spec side, and `W:Arcane_Arachne` does list Tenet Grigori as "Additively". Coda Caustacyst's page has the same sentences.

### AUD-ML-05 Verdilac's energy waves ignore the stance multiplier
- Severity: major
- Kind: flaw
- Spec location: 07 §9.7 table 9-C (line 1315)
- Spec says: "Verdilac | Block Ranged | `Energy Wave` | Hits, as_data" (each wave = 213).
- Evidence: `W:Verdilac` §Characteristics: "The combo consists of a 400% strike, a 200% damage strike, and a 500% damage strike. Projectile
  damage is affected by these multipliers." Data: Energy Wave 213 = Normal Attack total 213.0.
- Calculation per Block loop: strikes 213 x 17 = 3,621; waves 639 (`as_data`) or 2,343 (`scaled`). Correct total / spec total = 5,964 / 4,260 = 1.40.
- Proposed correction: mark the row `scaled` (852 / 426 / 1,065). The detection rule P-05 finds this automatically.
- Confidence: high.
- Verification: confirmed (2026-12-28): page quote and data (213 = 213) seen; reran 5,964 / 4,260 = 1.40.

### AUD-ML-06 Argo & Vel's heavy glaive is missing its 3x multiplier
- Severity: major
- Kind: flaw
- Spec location: 07 §9.7 table 9-C (line 1307); `04` TV-04-30 uses B' = 200
- Spec says: `Heavy Attack Glaive` (+ AoE), "1, as_data" (200 and 100).
- Evidence: `W:Argo_&_Vel` §Characteristics: "The glaive and its AoE have a 3x damage multiplier." `D:Stances` "Argo & Vel" Heavy: one Ranged
  entry `Dmg = { 300 }`. `W:Condition_Overload_(Mechanic)` §Melees lists the thrown glaive at 600. `JS(v5.07) L9682-9777`
  `uniqueMeleeCombos["Argo & Vel"]`: `{ profile: "Heavy Attack Glaive", mult: 3 }, { profile: "Heavy Attack Glaive AoE", mult: 3 }`.
- Proposed correction: mark the row `scaled` with s = 3 for both the glaive and its AoE child (600 and 300 before the combo multiplier). Check that
  the `04` ratio 200/600 is then applied to the 600 base, giving a CO bonus of 200.
- Confidence: high.
- Verification: confirmed (2026-12-28): page, stance data (300), CO table (600 / 200) and the inspiration agree. With s = 3, B_ref,j = 600 and ρ_co = 1/3 give the CO base 200; TV-04-30 must change from B' = 200 to 600.

### AUD-ML-07 The wiki changed the Machete first heavy from 6x to 5x
- Severity: major (first heavy of all 10 machetes, plus zaws built as machetes, is 20 % too high)
- Kind: outdated
- Spec location: 07 §9.1 table 9-A (line 1117), lines 1133-1135, EC-07-32, TV-07-10
- Spec says: Machete heavy 1 "6× (150 % Bleed + 3 × 150 %)", σ_1 = 1.2.
- Evidence: `W:Melee` §Heavy Attack Damage now reads "5x (2 × 125% + 125% Bleed + 125%) || 5x Knockdown". The old text is in
  `R:Melee@2827218`, the new text first appears in `R:Melee@2827639` (2026-12-07). `D:Stances` has always had 4 x 125 % = 500 %.
  `JS(v5.07) L8981` `MACHETES_STANCE` also has 1.25 x 4.
- Counter-evidence: `D:<machete>` `HeavyAttack` is 6.0x the Normal total on all 10 machetes (Prisma Machete 1158 = 6 x 193). The spec already
  found that this field is unreliable for multi-strike heavies.
- Proposed correction: table 9-A Machete heavy 1 = 5x, σ = 1. Update TV-07-10. The same revision added rows the spec lacks: Bayonet
  "10x (500 % + 500 %)" / "500 %" (equals the spec's stance data) and Gunblade "10x (2 × 400% + 2 × 100% Ragdoll)" / "5x (400% + 100%)".
- Confidence: medium. The edit comment only mentions icons, so the value may have been copied from the stance data. Test 6.4.
- Verification: confirmed (2026-12-28): fetched both revisions: 2827218 has "6x (150% + 3 x 150%)", 2827639 has "5x (2 x 125% + 125% Bleed + 125%)". The stance data and the inspiration have 4 x 125 %. Confidence stays medium: the edit gives no test.

### AUD-ML-08 Four heavy blades have combo "mini-slams" that scale with mods and with the combo multiplier
- Severity: major (Gram Prime, Masseter, Masseter Prime, Paracesis: up to 4x too low on some combos)
- Kind: gap
- Spec location: 07 §7.1 (`Slam`-typed entries excluded), EC-07-36, OQ-710
- Spec says: every `Slam`-typed stance entry deals no modelled damage.
- Evidence: `W:Gram_Prime`, `W:Masseter`, `W:Masseter_Prime`, `W:Paracesis` §Characteristics: "Melee Stance slams without the full slam visual, such
  as those from Cleaving Whirlwind's Sundered Tusk combo, have their damage multiplied by Melee Combo and have the ability to crit."
  `W:Paracesis` §Notes: this "is only shared by Gram Prime, Masseter and Masseter Prime. On other weapons, these hits only deal minimal damage as they
  are unaffected by mods other than Seismic Wave." Added 2026-07-02 (edit comment "combo counter multiplied minislams"), long after U35.5.
- Size at 12x, if every Slam entry of the combo is such a mini-slam: Cleaving Whirlwind Forward Block (direct Σ 15.0, Slam Σ 4.0): (15 + 12·4)/15 = 4.2x the
  spec's loop. Tempo Royale Neutral (19.0, 2.0): 2.26x. Rending Crane Neutral (9.0, 2.0): 3.67x.
- Proposed correction: weapon flag `combo_slam_scaled` on these four. Their `Slam` entries of light combos become radial instances with base S_j·B, × M(c),
  crit allowed. "With the full slam visual" entries can crit but are not × M(c). Which entry is which is not in the data, so add the toggle of §5.
  For all other weapons the quote confirms that the hit lands but is small; keep it excluded.
- Confidence: medium. The pages do not say whether the target of the direct strike is also hit, or whether melee damage mods apply. Test 6.3.
- Verification: confirmed (2026-12-28): quotes on all four pages, added 2026-07-02 with that comment (revision list seen); reran 4.2, 2.26 and 3.67. These are upper bounds: which entries count as mini-slams is not in any source, so confidence stays medium.

### AUD-ML-09 Weapon-unique combo shockwaves with known damage are dropped on a single target
- Severity: major for Korumm, minor for Azothane and Jat Kusar
- Kind: flaw
- Spec location: 07 §8.1 (Korumm under `data_attack_loop`), EC-07-69 ("multi-target shockwaves"), §7.1 (Azothane Block 1)
- Evidence:
  - Korumm: `W:Korumm`: "pulls it out to release a 10 meter shockwave"; §Notes: "The Slam hit on the special combo has a 10m radius and no radial falloff.
    However, it is only affected by … Slam damage bonuses such as Seismic Wave, Faction Damage Bonuses". `D:Korumm` `Tactical Combo Slam Attack`: 1040
    Electricity, SC 0.5, CC 0. 1040 = 4 x 260 = the 400 % Slam entry of its Block combo. `JS(v5.07)` `uniqueMeleeCombos.Korumm` counts it on the
    target (`slamDamageOnly`, `noIncrStatus`, `comboPoints: 0`). The unmodded Block loop is 1,300 in the spec and 2,340 with the shockwave (1.8x).
  - Azothane: `W:Azothane`: Block combo shockwave deals "85 Heat damage with a guaranteed Impact proc"; "For each enemy hit, the shockwave will add 4 hits to
    the Melee Combo"; "only affected [by] sources of slam damage". 85 = 0.5 x 170 (the 50 % Slam entry of its
    Block combo). The same page also says "Shockwave damage is 50% of the Slam Radial Damage" of the arsenal, and `D:Azothane` `Slam Attack` is 340, which would give 170: conflict. The spec gives the combo no damage and no combo gain.
  - Jat Kusar: `W:Jat_Kusar`: heavy attacks "cause an explosion dealing 218 Blast damage … its damage can only be increased with Seismic Wave".
    Absent from `D:Jat Kusar`; one `docs/mechanics` line mentions the weapon, without the explosion.
- Proposed correction: table 9-C rows with a new kind `flat_slam`: G = M_slam only, G_F = faction only, no A, no elements, `sc_locked`, no CO,
  hits the target at point blank. Korumm Block 1 → 1040 ELE, forced Impact, SC 0.5; Azothane Block 1 → 85 Heat (170 is the alternative, UNVERIFIED), forced Impact, g = 4; Jat Kusar each heavy → 218 Blast.
- Confidence: high for Korumm's damage value and scaling, medium that it also hits the struck target (no page says so; 07 §7.1 quotes the module comment that a
  radial combo slam is not applied on a direct hit; the inspiration counts it); medium for the other two (page text only).
- Verification: corrected (2026-12-28): Korumm, Azothane and Jat Kusar quotes seen; 07 EC-07-69 already lets Korumm's attack be selected alone, so the gap is its absence from the Block loop. Added the Azothane 85 / 170 conflict and lowered the confidence for the target being hit. Jat Kusar's explosion is "centered on the player", so it needs the target in range.

### AUD-ML-10 Heavy projectile flags: one default does not fit the pages
- Severity: major
- Kind: contradiction
- Spec location: 07 §9.7 (line 1298: "`heavy_combo` yes, `heavy_bonus` no"), EC-07-33, OQ-717
- Spec says: `heavy_bonus` = heavy-only A members **and** crit doubling, off for every table 9-C heavy projectile.
- Evidence:

  | Weapon | Killing Blow type | True Steel x2 | Quote |
  |---|---|---|---|
  | Arum Spinosa | yes | probably yes | "Spines are considered a heavy attack. Their damage will scale from the combo counter and mods such as Killing Blow" (`W:Arum_Spinosa`) |
  | Quassus (Prime) | yes | probably yes | same sentence for daggers (`W:Quassus`) |
  | Argo & Vel | yes | probably yes | "Glaive is considered a heavy attack and benefits from heavy attack related mods" |
  | Syam | only in wind-up | **yes** | "Other bonuses …, like the combo multiplier and 2x value of True Steel type mods seem to be working normally" (`W:Syam` §Notes, 2026-10-08) |
  | Edun throw | only while in a heavy animation, "often … at close range" | same condition | `W:Edun` §Heavy Attack; the explosion never gets them; Tennokai damage bonuses do not apply |
  | Destreza rapiers | only in wind-up | only in wind-up | `W:Destreza_Incarnon_Genesis`; the combo multiplier is also excluded |
  | Corufell (Prime) | yes | probably yes | patch note: "Fixed Killing Blow not applying to Corufell's heavy attack projectile when guided by Ivara's Navigator" (`W:Corufell`), which implies that it applies otherwise (added by verifier) |
  | Tenet Agendus | no (A_m excluded, AUD-ML-04) | "Affected normally by … Critical Hits" | `W:Tenet_Agendus` §Tips |

- Proposed correction: split `heavy_bonus` into `heavy_A` and `heavy_crit2`, both per row, plus `tennokai_bonus`. Set Arum Spinosa, Quassus, Argo & Vel and Corufell to yes/yes,
  Syam to no/yes, Destreza to no/no with `heavy_combo` = no. Edun and all unlisted rows: no/no with the per-weapon toggle of §5.
- Confidence: high that one default is wrong; medium for "probably yes" cells (the pages say "heavy attack related mods" without naming True Steel).
- Verification: corrected (2026-12-28): all rows seen on their pages. Added Corufell. `W:Quassus_Prime` adds that daggers "may behave as a regular (not heavy) attack" when the attack speed is too high, so Quassus also needs the toggle. No page names True Steel for the "probably yes" cells.

### AUD-ML-11 Most damage-relevant melee weapon passives are in no document
- Severity: major
- Kind: gap
- Spec location: 04 §5.12 (line 1654) lists Arca Titron as the only melee weapon passive; 04 also states that a conditional effect without a catalogue entry is excluded
- Evidence: a grep of `docs/mechanics/` finds zero mentions of Lesion, Sibear, Ekhein, Dual Viciss, Galariak, Slaytra, Tekko, Sancti Magistar, Coda Motovore, Pride, and no
  description of the passives of Wrath, Dorrclave, Venato, Cobra & Crane, Amanata (only its mod is listed) or War. `07` lines 711-713 give Tonkkatt's
  values and Pennant's buff duration and refer to `04` for the catalogue entry; `04` has none, and Pennant's +50 % is nowhere.
  The values are in §3, table A.
- Proposed correction: add §3 table A to `04` §5.12 as catalogue entries.
- Confidence: high that they are missing; per row see the source column.
- Verification: corrected (2026-12-28): grep repeated: the listed weapons have no passive in `docs/mechanics/` (Venato appears only for its augment, Volnus and Dorrclave only for follow-through). Fixed the sentence on Tonkkatt and Pennant. Table A checked row by row.

### AUD-ML-12 Melee Incarnon forms and evolution perks are not modelled
- Severity: major
- Kind: gap
- Spec location: 07 §9.10 (lines 1446-1454), OQ-720; 04 §5.12 (contains gun perks only)
- Spec says: native Void weapons "typically +3 range and '+40 Attack Speed'", unit unverified; the bucket of "+100 % Melee Damage" is unverified; "conditional Incarnon perks per `04`".
- Evidence:
  - Unit settled: `W:Praedos`, `W:Innodem`, `W:Thalys`: "+40% Attack Speed".
  - Bucket settled: `W:Skana_Incarnon_Genesis`: "+100% damage is ''additive'' with other bonus damage sources like Pressure Point."
  - Ruvox is an exception: `W:Ruvox`: "-35% Max Melee Attack Speed", "+100% of Impact Damage converted to Puncture Damage", "Melee Attack Speed curse is multiplicative to all
    other attack speed buffs". Under the spec Ruvox would gain 40 % speed instead of losing 35 %.
  - Thalys: shards deal 75 % of base damage on **other** embedded enemies; "Embedding a shard deals no damage to the main target" (correct single-target value: 0).
  - Obex and Prisma Obex: 90 s (`W:Obex_Incarnon_Genesis`), while `D:Obex` `IncarnonDuration` = 180.
  - Thalys, Obex and Destreza can also transform with slams, "as they do not reduce your Melee Combo".
  - Perk names Kill Joy, Edge of Justice, Guardian's Promise, Overhand, Flashing Bleed, Swift Break, Kinetic Killer, Absolute Valor, Resolute Force, Adept Reflexes: zero hits in `docs/mechanics/`.
  - Broken base damage perks: Obex Evolution II "Bonus base damage does not function"; Destreza "not applied to the melee or the spectral rapiers"; Okina's Evolution II
    bonus does "not affect Okina but do[es] affect the spectral daggers".
- Proposed correction: add a hand-kept perk table for 14 Genesis weapons and 4 native ones (effect, bucket, condition class), with a form row per weapon.
  E-7.2 needs the multiplicative term of AUD-ML-13. Set X = 0 on melee strikes for Obex, Destreza and Okina.
- Confidence: high.
- Verification: confirmed (2026-12-28): all quotes seen; perk names have zero hits. A few combo perks (Furax +90 %, Skana +80 % heavy efficiency) are already in EC-07-17, and OQ-720 is the place to close the unit and bucket questions.

### AUD-ML-13 Attack speed has multiplicative sources
- Severity: major (Lesion, Ruvox)
- Kind: flaw
- Spec location: 07 §5.2 E-7.2 (line 357): "ΣAS additive over every source"
- Evidence: `W:Lesion` §Notes: "Attack speed buff is multiplicative to attack speed buffs" (+15 %). `W:Ruvox`: as quoted in AUD-ML-12.
- Proposed correction: `AS = max(0.05, FR_w · (1 + ΣAS) · Π_k (1 + as_k))`, `as_k` = Lesion +0.15, Ruvox Incarnon −0.35.
- Size: Lesion with Primed Fury (+55 %): 1.55 x 1.15 = 1.7825 against 1.70 additive.
- Confidence: high.
- Verification: confirmed (2026-12-28): both pages say "multiplicative". `W:Attack_Speed` sums Lesion's 15 % additively, but only inside a commented-out old section, so it is not counter-evidence.

### AUD-ML-14 Attack speed does not affect Landslide Fists, Shattered Lash and Whipclaw
- Severity: major
- Kind: flaw
- Spec location: 07 §8.1 (line 935): "T_cyc = 1 / AS with E-7.2"
- Evidence: `CompatibilityTags` of the six records contain `NO_ATTACK_SPEED`. `W:Landslide_Fists`: "Does not benefit from Attack Speed", and "Casting Speed bonuses do not hasten the
  attack animation". `W:Shattered_Lash`: "Speed is scaled by Cast Speed, rather than Attack Speed". `W:Blade_Storm`: Shadow Clones animation speed is affected by Attack Speed "but is capped at 1.5".
  `W:Shadow_Clones`: attack speed "does not affect the limit of 2 clone attacks per second". `09` line 435 knows the tag but only for mod legality.
- Proposed correction: if `NO_ATTACK_SPEED` is present, T_cyc is a user value (default 1.0 s, UNVERIFIED), scaled by Casting Speed for Shattered Lash and Whipclaw ("Whipclaw is
  affected by Casting Speed", `W:Whipclaw`), not for Landslide Fists. Shadow Clones: AS factor capped at 1.5.
- Confidence: high for the exclusion; no source gives the real cast cadence.
- Verification: corrected (2026-12-28): tags on six records and the quotes seen; 09 lines 435-438 use the tag for mod legality only. Whipclaw also scales with Casting Speed, which the finding had denied.

### AUD-ML-15 Warfan slams hit twice
- Severity: major for slam builds on warfans (6 records)
- Kind: gap
- Spec location: 07 §9.2 (one instance per slam)
- Evidence: `W:Gunsen`, `W:Gunsen_Prime`, `W:Vericres`, `W:Arum_Spinosa`, `W:Quassus` §Notes: "Warfan slams hit twice. The second hit of a heavy slam will use the stats of a normal slam."
  Only the Quassus Prime page is silent; the wording ("Warfan slams") is class-wide.
- Proposed correction: class rule Warfan: normal slam = 2 x `Slam Attack`; heavy slam = `Heavy Slam Attack` + `Slam Attack`. Whether the second hit of a heavy slam gets M_h is unknown; use no M_h.
  Without combo a heavy slam is then 3 + 2 = 5x weapon damage instead of 3x.
- Confidence: high for the second hit; low for its combo multiplier (test 6.8).
- Verification: corrected (2026-12-28): `W:Quassus` has the sentence too, so five of six pages state it; 07 §9.2 has one instance per slam.

### AUD-ML-16 Wolf Sledge: throw explosions are innate, and it has no `Charged Throw`
- Severity: major (one weapon)
- Kind: flaw
- Spec location: 07 §9.4 table (`Throw Bounce Explosion` = "Volatile Rebound / Volatile Quick Return … expected weight p_vol") and line 1246; EC-07-22
- Spec says: Wolf Sledge uses the glaive section. With no Volatile mod p_vol = 0, so it never explodes on hit.
- Evidence: `W:Wolf_Sledge`: "While traveling outward, the projectile produces a 5 meter explosion on each strike"; it "Cannot use the Glaive-exclusive 'Thrown Melee' mods". The explosion is 777 Blast,
  equal to the 777 throw hit, so half of the hit is lost.
  Its only throw has `ChargeTime = 0.75`; there is no `Charged Throw`, which `glaive_cycle` defaults to.
- Proposed correction: Wolf Sledge row: bounce explosion weight 1 per outward strike; throw = `Throw`, charge 0.75 s, scaled by ΣWU as EC-07-22 says (see section 8 for the
  refuted claim that it scales with attack speed).
- Confidence: high.
- Verification: corrected (2026-12-28): explosions confirmed (page, `Throw Bounce Explosion` 777, patch U29.5 "now explodes on impact when Thrown"). The charge-time half is refuted and moved to section 8.

### AUD-ML-17 Some weapons use another stance's combos when no stance is equipped
- Severity: major for unstanced builds of these weapons
- Kind: gap
- Spec location: 07 §4.2 E-7.0b (line 265)
- Evidence:

  | Weapon | Moveset without a stance | Source |
  |---|---|---|
  | Paracesis | Tempo Royale, "entire moveset" | `W:Paracesis` §Notes |
  | Broken War | Vengeful Revenant, "full moveset" | `W:Broken_War` §Notes |
  | Galatine Prime | "unranked Tempo Royale" | `W:Galatine_Prime` §Notes |
  | Sarpa | Bullet Dance "Samba Slash" | `W:Sarpa` §Notes |
  | Tatsu, Tatsu Prime | "default stance is Wise Razor" | `W:Tatsu`, `W:Tatsu_Prime` §Notes |
- Proposed correction: a hand-kept map `default_stance[weapon]` read in E-7.0b between the St and T branches. For Sarpa only the Block combo of Bullet Dance is used, for every input. "Unranked" for Galatine Prime may mean that only the Neutral combo is unlocked (UNVERIFIED).
- Size, Paracesis Neutral per loop: 19.0 in 4.65 s (4.09/s) against the stanceless 7.0 in 2.25 s (3.11/s) that the spec uses.
- Confidence: high for Paracesis, Broken War and Sarpa; low for Tatsu (the sentence may only refer to the polarity).
- Verification: confirmed (2026-12-28): all six quotes seen; Samba Slash is the Block combo of Bullet Dance in the stance data; reran 4.09/s against 3.11/s.

### AUD-ML-18 Zenistar: deploying the disc weakens the blade and adds a damage aura
- Severity: major (one weapon)
- Kind: gap
- Spec location: 07 §9.7 (line 1312, "multi-target, kept as data")
- Evidence: `D:Zenistar`: Normal Attack 298, `Attacks While Disc Deployed` 130, `Disc Aura` 50 Heat with FireRate 1.2, SC 0.5. `W:Zenistar` §Mechanics: aura "50 Heat damage with 50% status chance every 0.8 seconds",
  4 m radius, "base duration of 10 seconds, which scales with the player's Combo Multiplier"; "The disc can be retrieved prematurely by performing another heavy attack"; the aura rate scales with attack speed.
- Consequence: in `build_spend` the light strikes after the heavy should use 130, not 298 (2.3x lower), while an aura of 60 (module, 1.2 per second) to 62.5 (page, every 0.8 s) base damage per second runs for 10 s x M. In `heavy_loop` every second heavy retrieves the disc.
- Proposed correction: a two-state schedule (disc in / disc out) with a per-weapon toggle, default "disc in" for light plans and "disc out after the first heavy" for heavy plans.
- Confidence: medium for the profile switch (`W:Zenistar` §Notes says "heat is replaced by physical damage of the same amount", which does not fit 298 against 130);
  low for overlap of the aura with a single target.
- Verification: corrected (2026-12-28): quotes and data seen. Added the conflicting damage-distribution note and the two aura rates. The disc does not use the combo multiplier for damage, see AUD-ML-32.

### AUD-ML-19 Tatsu slides always release five projectiles
- Severity: major for `slide_loop` (Tatsu, Tatsu Prime)
- Kind: flaw
- Spec location: 07 §9.7 (line 1316)
- Evidence: `W:Tatsu` §Notes: "Killing an enemy with the Tatsu will add a Soul Swarm charge. Up to 5 charges … Performing a slide attack will consume all charges"; 9 with Revenant. Against one living target no charges are gained.
- Proposed correction: class (c) stack count, 0 to 5 (9 with Revenant). Consumed by the first slide, not regained in the single-target metric. See §5.
- Confidence: high.
- Verification: confirmed (2026-12-28): page and data (`Hits` 5 on the slide) seen; charges also expire after 120 s.

### AUD-ML-20 The spec is one major update behind: Update 45 "Tau" (2026-12-09) changed melee mods, weapons and arcanes
- Severity: major
- Kind: outdated
- Spec location: 00 §1.1 (baseline Hotfix 44.1.4); no line of `docs/` mentions Update 45
- Evidence: `W:Update_45:_Tau`, newest entry Hotfix 45.0.5.1 of 2026-12-17.
  - New melee weapons: **Rain & Shine** (Fist), **Dabormu** (Tonfa), **Vitrica Prime** (Heavy Blade). No new stance.
  - Physical mods, melee examples (max rank, confirmed in `Module_Mods_data.lua`): Heavy Trauma, Jagged Edge and Sundering Strike +90 % → +150 %; Primed Heavy Trauma +165 % → +275 %;
    Collision Force → +180 % Impact and +60 % Melee Damage; Buzz Kill → +180 % Slash and +45 % Status Duration; Auger Strike → +180 % Puncture and +1 maximum Puncture stack; Amar's Contempt Slash +30 % → +60 %; Rending Strike → +110 % Puncture, +90 % Slash.
    The patch note prints "+180% Impact" for Auger Strike, Piercing Caliber, Breach Loader and Bore; for Auger Strike the mod module says Puncture, so take the values from the module.
    Riven physical bonuses x1.5.
  - New damage types Bind (Tau + Impact), Marrow (Tau + Puncture), Rend (Tau + Slash), and Tau mods (Sensate Strike +90 %). Caustic Reach was renamed Caustic Span.
  - New arcane **Melee Scourge**: 15 % chance per hit for 7 random statuses, "as long as Combo Count is less than 5x". `W:Melee_Scourge`: at 5x it still works; "Being at 6x combo or higher will prevent it". This is the first
    melee effect with an *upper* combo gate, so simulated ramps, T-10 and Initial Combo can switch it off. The spec has only lower gates (`M(c) ≥ 8`).
  - Fixes: Garuda Talons now get elemental augment buffs; Discipline's Merit no longer loops with a dual-wielded glaive.
- Proposed correction: move the baseline to 45.0.5.1 and rerun the mod table. Add Melee Scourge with gate `M(c) ≤ 5`, 2 to 7 procs by rank (rank 0 to 5), rolled per hit and per pellet, never Tau, Bind, Marrow or Rend.
- Confidence: high.
- Verification: confirmed (2026-12-28): release date, newest hotfix 45.0.5.1 (17 December), new weapons, mod values (module descriptions) and both arcane statements seen; no `docs/` line mentions Update 45. Added the Auger Strike misprint.

### AUD-ML-21 Projectiles of light combos would add combo that the game does not give
- Severity: minor
- Kind: ambiguity
- Spec location: 07 §6.3 E-7.13 (no line for mapped 9-C projectiles of light inputs, so the stance rule applies)
- Evidence: `W:Nepheri`: "Fireballs do not build or sustain combo count". `W:Verdilac`: "Projectiles do not build combo on hit". `JS(v5.07)` uses `comboPoints: 0` for Fireballs.
  Under the stance rule Nepheri gains 4 extra points per loop (4 x 50 %) and Verdilac 11 (4 + 2 + 5, on top of 17).
- Proposed correction: E-7.13: `g = 0` for every mapped 9-C attack; the exceptions stay gunblade shots, exalted waves and thrown hits. Also add Nepheri's "guaranteed Impact proc against enemies within 10 meters" to the row.
- Confidence: high.
- Verification: confirmed (2026-12-28): both quotes and `comboPoints: 0` seen; 4 and 11 points reproduce.

### AUD-ML-22 Flat extra combo points per hit are missing
- Severity: minor
- Kind: gap
- Spec location: 07 §6.3 E-7.13 (only chance-based extra points)
- Evidence: Skana Wartime Nerve "+9 Combo Count on undamaged enemies"; Dual Ichor "5 additional Combos on targets affected by Toxin"; Okina Seeing Red 5 with Slash; Sibear Master's Shatter 10 with Cold (all on the respective `W:<Weapon>_Incarnon_Genesis`);
  Praedos and Ruvox Shockwave Synergy "For each enemy hit by Slam radius, gain 4 Combo Count"; Thalys Nimble Scythe +5 per slide hit.
- Proposed correction: `g_i = floor(Dmg/100 + 0.5) + g_flat(i)`, `g_flat` from the perk table with a target-state condition. With Dual Ichor on a Toxin target a 100 % strike gives 6 points instead of 1, so 12x is reached about 6 times sooner.
- Confidence: high for the values; per strike or per input is not stated.
- Verification: confirmed (2026-12-28): all values seen on their pages. True Punishment doubles Praedos' 4 points to 8 (`W:Praedos` §Notes).

### AUD-ML-23 Combo gain of shotgun gunblades is contradicted by their own pages
- Severity: minor
- Kind: contradiction
- Spec location: 07 §6.3 (gunblade shot "g = 1 per pellet that hits")
- Evidence, points per shot on one target: `W:True_Punishment` 10 (Redeemer); `W:Redeemer` 1 ("Multiple pellets striking a single target will only count as 1 hit"); `W:Redeemer_Prime` 5 ("will increase by 5 for each enemy hit … regardless of how many pellets");
  `W:Vastilok` per pellet; `W:Sarpa` per bullet.
- Proposed correction: keep 1 per pellet as default, record the conflict in OQ-704, and make the gain a per-weapon field. Test 6.6.
- Confidence: low which value is current.
- Verification: confirmed (2026-12-28): all five statements seen; `W:Sarpa` also says each pellet counts. `W:Redeemer_Prime` reports True Punishment as bugged to 4x there.

### AUD-ML-24 Signature bonuses: one is wrong, four are missing
- Severity: minor
- Kind: flaw
- Spec location: 07 EC-07-17 ("Corufell / Dual Keres +20 % with their warframe" as heavy attack **efficiency**)
- Evidence: `W:Corufell`, `W:Corufell_Prime` and `W:Signature_Weapon`: with Citrine "+20% Heavy Attack **Wind Up Speed**". Only the gallery on `W:Melee_Combo` says efficiency. The per-weapon pages win.
  Missing: Tekko and Tekko Prime with Atlas +6 % *base* status chance (0.10 → 0.16, 0.26 → 0.32); Volnus with Gara "+100% radial Slam Attack damage"; Venato with Caliban 50 % extra combo point; Dorrclave (no damage effect).
- Proposed correction: move Corufell to ΣWU, add the others to the passive table with gate `frame = …`.
- Confidence: high for Corufell and Tekko; the bucket of Volnus's bonus (M_slam or a separate factor) is unknown.
- Verification: confirmed (2026-12-28): `W:Signature_Weapon` and both Corufell pages say Wind Up Speed, `W:Melee_Combo` says efficiency; Dual Keres is efficiency on both. Tekko, Volnus and Venato quotes seen.

### AUD-ML-25 Orvius' quick throw is not a quick glaive throw
- Severity: minor
- Kind: gap
- Spec location: 07 §9.4 quick-throw variant (line 1226)
- Evidence: `W:Orvius`: an uncharged throw hovers over the first enemy, "suspend them in midair for 3 seconds. The disc then inflicts 3 ticks of damage … before exploding in a 4 meter radius". `D:Orvius` `Hover Attack`: 75 Cold, SC 0.6, `EffectDuration` 3.
  The page's notes give "10 Slash damage per second" instead: conflict.
- Proposed correction: quick-throw cycle for Orvius = throw hit, 3 `Hover Attack` ticks at 1 s spacing, then the explosion; cycle time at least 3 s.
- Confidence: medium.
- Verification: confirmed (2026-12-28): page and `Hover Attack` data seen, conflict included.

### AUD-ML-26 Quoted module values that are no longer true
- Severity: minor
- Kind: outdated
- Spec location: 07 §4.3, §9.1 (line 1145), §9.3 (line 1196)
- Evidence: the melee module changed on 2026-12-02 to 12-27 (`R:Module:Weapons/data/melee`, comment "slam damage and radius, heavy and slide attack, wind-up … as in Public Export"). The spec's text against today's module:

  | Spec text | Now |
  |---|---|
  | 250 melee records | 253 |
  | `ComboDur` 10 s: Vitrica | Vitrica and Vitrica Prime |
  | `HeavyAttack`: Cadus 850, Coda Caustacyst 1560, Wolf Sledge 1036, Prisma Machete 756 deviate | 650, 1710, 1554, 1158: all equal the class value |
  | `SlideAttack`: Skana 0.625x, Zenistar 0.8725x, Cadus 1.3077x | 1.0x (120), 2.0x (596), 1.0x (130) |
  | (not quoted in the spec, changed since) | Argo & Vel and Edun wind-up 0.7 → 1.0 s; Galariak Prime slam 702 → 468, heavy slam 1170 → 702; Machete Wraith slam 240 → 422 |

  The new records Rain & Shine and Dabormu have no `Family` field, which E-7.0b falls back to (harmless today: they have no unique combos).
- Proposed correction: remove the exception lists; compute them at data-build time.
- Confidence: high.
- Verification: confirmed (2026-12-28): 253 records and every "Now" value in the table reproduce from today's module.

### AUD-ML-27 Throw data errors in the module
- Severity: minor
- Kind: flaw (data)
- Spec location: 07 §9.4 uses these numbers as they are
- Evidence: in 12 of 13 weapons with throws the bounce explosion is 0.50x the recall explosion of the same throw. **Halikar** `Throw Bounce Explosion` is 450, equal to its recall explosion 450; `W:Volatile_Rebound`: "Explosions do 50% of Heavy Attack damage".
  Critical chance of `Throw Recall Explosion` is 0.12 on Coda Pathocyst and Kestrel Prime, while their other throw attacks have 0.22 or 0.24 (likely typing errors).
  Kestrel and Kestrel Prime explosions have "linear Damage Falloff from 100% to 60%" (their pages); the module has no `Falloff` reduction and the spec says no falloff since U29.5 (no effect at d = 0).
- Proposed correction: pipeline check "bounce = 0.5 x recall ± 2 %" and "CC equal within one throw type", with a data report; override Halikar to 225.
- Confidence: high for Halikar; medium for the crit chances.
- Verification: confirmed (2026-12-28): reran the ratio: 0.50 on all others (Cerata charged 0.505), Halikar uncharged 1.00; the two 0.12 crit chances seen. Halikar's charged throw is correct (447 / 894).

### AUD-ML-28 Sources that answer open questions about gunblades
- Severity: minor
- Kind: gap
- Spec location: 07 §9.5 ("no page says whether the shot uses [the stance physical bonus]"), OQ-723, OQ-731, OQ-733
- Evidence:
  - OQ-731: `W:Sarpa` and `W:Vastilok` §Characteristics: "Shots receive a 25% bonus to physical damage types. This includes Heavy Attacks." This confirms the light rule and extends it to heavies, where `D:Stances` Gunblade Heavy has no multiplier (Vastilok heavy: 2,484 before, 3,105 after).
  - OQ-723 (gunblades): `W:Redeemer_Prime`, `W:Stropha`, `W:Vastilok`, `W:Sarpa` §Bugs: the arsenal shows 5x the melee base, "the actual value is only a 4x multiplier from the … shot damage". The spec's 400 % is right.
  - OQ-717/OQ-733: `W:Redeemer` and `W:Sarpa`: charged shots are affected by "Heavy Attack mods, such as Life Strike", "Stealth melee damage multiplier", "Melee Combo Counter".
  - `W:Sarpa` §Bugs: without a stance, heavies performed while moving "only have a 3x multiplier".
  - OQ-730: the new `W:Melee` heavy table counts the 100 % AoE entry in the total ("10x (2 × 400% + 2 × 100% Ragdoll)"), weak evidence that the AoE child hits the target.
- Proposed correction: close OQ-731 and the gunblade part of OQ-723; add S^phys = +0.25 to heavy shots of Sarpa and Vastilok (the other gunblades' shots have no Slash or Puncture; Stropha's Impact shot is not covered by a source).
- Confidence: high.
- Verification: confirmed (2026-12-28): the four "4x" notes and both 25 % quotes seen; 2,484 x 1.25 = 3,105.

### AUD-ML-29 Azothane's second heavy strikes once, not twice
- Severity: minor
- Kind: gap
- Spec location: 07 §9.1 (Two-Handed Nikana heavy 2 = 2 x 300 %)
- Evidence: `W:Azothane` §Bugs: "The second Heavy Attack only hits one time instead of two with half of the expected damage. This bug still exists in game as of Update 39.1.3."
- Proposed correction: weapon row: Azothane heavy 2 = 1 x 300 %, marked as a bug of unknown current state.
- Confidence: medium (old note).
- Verification: confirmed (2026-12-28): quote seen; the bug note was last renewed on 2025-10-04.

### AUD-ML-30 Exalted Blade heavy: two waves or four
- Severity: minor
- Kind: contradiction
- Spec location: 07 §9.8 (line 1343: "2 waves per heavy … both waves hit the single target")
- Evidence: `W:Exalted_Blade`: "Heavy attacks will emit 2 energy waves in a cross pattern". `W:Exalted_Blade_(Weapon)` §Notes: "a + pattern wave … made out of 4 individual waves, being able to trigger 4 instances of Melee Afflictions".
- Proposed correction: keep 2 (ability page), record 4 in OQ-736, and expose the number of waves that hit as a per-weapon input (0 to 4).
- Confidence: low which is right.
- Verification: confirmed (2026-12-28): both quotes seen; no source decides.

### AUD-ML-31 The inspiration now models unique melee combos and Tennokai
- Severity: minor
- Kind: outdated
- Spec location: 07 §12
- Evidence: `JS(v5.07) L9682-9777` `uniqueMeleeCombos` (Nepheri, Korumm, Syam, Argo & Vel: own hit lists, `comboPoints`, forced procs, total times 2.87, 4.15, 3.6 and 1.4 s), `L15858` `makeUniqueMeleeQueue`, `L15887` `makeTennokaiQueue`, `L15731` `addLightMeleeCombo` (a light combo ramp).
  Section 12 has no row for any of them, and D-062 says the site uses a fixed 12x when the option is off.
- Proposed correction: re-derive D-062, D-064 and D-065 from the new bundle before using it as a melee oracle.
- Confidence: high that the functions exist; I did not trace every caller.
- Verification: confirmed (2026-12-28): functions and line numbers seen; callers not traced here either.

### AUD-ML-32 Zenistar's disc ignores the combo multiplier and Killing Blow (added by verifier)
- Severity: major (one weapon)
- Kind: contradiction
- Spec location: 07 §9.7 (line 1298 default `heavy_combo` yes, line 1312 Zenistar row); 04 §2.14 row 169
- Evidence: `W:Zenistar` §Mechanics: "The disc will not count hits towards the combo meter and the disc's damage does not benefit from combo damage multiplier";
  "Killing Blow does not affect the damage of the disc's contact, explosion and aura damage"; "Condition Overload does not affect the disc's damage output".
  The last sentence contradicts 04 row 169 (Heavy Disc, adding, 75 / 780, from `W:Condition_Overload_(Mechanic)`).
- Size at 12x, unmodded: disc impact and explosion 425 x 12 = 5,100 in the spec against 425; with the blade's 21,456 the heavy is 21 % too high.
- Proposed correction: Zenistar row `heavy_combo` = no, `heavy_bonus` = no; record the Condition Overload conflict in `04` (the CO page is the per-mechanic page).
- Confidence: high for the combo multiplier and Killing Blow; the CO conflict is open.
- Verification: added by the verifier (2026-12-28) from the page; not checked by a second agent.

### AUD-ML-33 Which Incarnon projectiles take the Evolution II flat and the stance multiplier (added by verifier)
- Severity: minor (these attacks run only through `data_attack_loop`)
- Kind: gap
- Spec location: 07 §9.7 (Incarnon row), 04 §5.13 (per-perk attack filter)
- Evidence: Ack & Brunt, Ceramic Dagger and Hate projectiles are not affected by the Evolution II damage increase nor by the form's +100 % melee damage; Okina's Evolution II affects
  only the daggers. Hate: "All hits are affected by the stance multiplier of the attack that launched the blade" (all on the respective `W:<Weapon>_Incarnon_Genesis`).
- Proposed correction: attack filter X = 0 on the first three, X on Okina's daggers only; Hate's `Spectral Blade` and explosion `scaled` by the launching strike.
- Confidence: high.
- Verification: added by the verifier (2026-12-28) from the pages.

### AUD-ML-34 Sarpa's ten-bullet stance attacks: full or half damage per bullet (added by verifier)
- Severity: minor
- Kind: ambiguity
- Spec location: 07 §9.5
- Evidence: `W:Sarpa` introduction: "some stance combo attacks fire ten rounds at half damage". `D:Stances` High Noon Neutral input 1 is `Dmg 100, Hits 2`, which with AUD-ML-03 gives ten bullets at full damage.
- Proposed correction: keep the stance data (two shots of five bullets), record the conflict, and test one High Noon Neutral shot: ten numbers of about 35 or about 17.5.
- Confidence: low which is right.
- Verification: added by the verifier (2026-12-28).

## 3. Per-weapon and per-attack exceptions

**Table A. Passives that change damage and are missing from the spec** (source: the weapon's own page, §Characteristics or §Notes). "DU" = the record has a non-empty `DefaultUpgrades` path that signals a passive; the value itself is never in the data.

| Weapon | Behaviour | Bucket stated by the page | Trigger class | Detect | Verified 2026-12-28 |
|---|---|---|---|---|---|
| Lesion | +15 % AS, +100 % Toxin, +25 % SC for 6 s; no stacking, no refresh while active | AS multiplicative; Toxin additive and combining; SC flat after mods | on own status proc | DU `InfTipedoProcMeleeMod` | confirmed |
| Sibear | +50 % SC for 4 s after a heavy attack (not a heavy slam) | flat after mods | on heavy | page only | confirmed |
| Dorrclave | +100 % SC and +0.5 follow-through for the next 10 attacks after 10 kills or assists | flat after mods | external kills | page only | confirmed |
| Ekhein | +80 % Damage, +20 % AS for 8 s after a heavy hit | not stated | on heavy hit | page only | confirmed, bucket not stated |
| Galariak Prime | flat +10 % CC per status type on the target (Bind, Marrow, Rend not counted) | flat | target state | page only | confirmed |
| Wrath | +15 % CC per enemy hit by a slam, max 10, 10 s | additive with True Steel | own slams | DU `TnOrionInnateBuff` | confirmed |
| Pride | +15 % SC per enemy hit by a slam, max 10, 10 s | additive with Melee Prowess | own slams | DU `TnSiriusInnateBuff` | confirmed |
| Dual Viciss | +7 % AS per Gas-inflicting hit, max 5, 10 s | additive with Fury | on Gas proc | page only | confirmed |
| Amanata | one of 40 % *final* CC, 30 % final SC, 30 % final status damage, 20 % AS, or all; rerolled every 30 hits | "Final" (meaning not explained) | random | page only | confirmed (a further roll gives +1 m range only) |
| Coda Motovore | physical mods x6; then +40 % AS (Impact highest), +1.5 m (Puncture) or +100 % SC (Slash) | mod value x6; SC: base 0.30 shown as 0.60, so relative | from the build | page only | confirmed; the SC reading comes from the page note "shown as 60%" |
| Venato Prime | every status applied (not Radiation, Bind, Marrow, Rend) also procs Tau | – | on status | DU `PrimeVentoProcOnProcUpgrade` | confirmed |
| Slaytra | +100 % Slash proc duration | additive with status duration | always | DU `GrnSharbolaInnateUpgrade` | confirmed |
| War, War Prime | every hit on a non-ragdolled enemy procs Impact | forced proc | always | page only | confirmed |
| Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime) | +15 % CC and SC on the next attack per blocked attack, max 4 | additive with True Steel / Melee Prowess | blocking (external) | page only | confirmed |
| Ack & Brunt | next attack gains 17.5 % of blocked elemental damage, max 4 charges | not stated | blocking | page only | confirmed |
| Vinquibus (Melee) | "Vinquibus Precision": primary headshots give 2 stacks (max 16), melee damage +250 %, 1 stack per connecting attack | not stated | external | `Class = Bayonet` | confirmed |
| Tonkkatt | +4 % Heat (non-combining) per combo multiplier increase, max 30, 15 s | elemental, non-combining | combo tier event (07 emits it) | page only | confirmed |
| Pennant | +50 % AS per heavy kill for `4(M−1) + 2` s, stacks | additive among itself | kill | DU `TnRailJackGreatKatanaInnateUpgrade` | confirmed |
| Tekko (Prime) + Atlas | +6 % base SC | base | frame | DU `BrawlerKnucklesInnateUpgrade`, `TekkoPrimeInnateUpgrade` | confirmed |
| Volnus (Prime) + Gara | +100 % slam damage | not stated | frame | DU `GlassHammerInnateUpgrade` | confirmed |
| Venato (Prime) + Caliban | 50 % extra combo point | combo chance | frame | DU `SentJointedScytheInnateUpgrade` | confirmed |
| Garuda Talons + Blending Talons | up to +100 % combo chance on targets with Slash | combo chance | target state | augment mod | confirmed |
| Rain & Shine | 3+ enemies within 5 m: +150 % finisher damage, 20 % chance to open to finishers | additive with Finishing Touch | enemy count | page only | confirmed |
| Corufell Prime | "Innate 1.5x Heavy Attack Wind Up Speed"; module `WindUp` 1.3 equals Corufell's | unknown whether 1.3 already includes it | always | compare the Prime with its base | quote confirmed; the question is open |
| Brokk skin (Fragor), Manticore skin (Scindo) | +5 % AS and −1 s combo; +15 % damage and −15 % AS | not stated | cosmetic | page only | confirmed |

**Table B. Attack exceptions**

| Weapon / attack | Behaviour | Source | Detect from data | In the spec today? | Verified 2026-12-28 |
|---|---|---|---|---|---|
| Sarpa `Ranged Attack` | 5 sequential bullets | AUD-ML-03 | `BurstCount` | no | confirmed |
| Verdilac `Energy Wave` | stance % scales it | AUD-ML-05 | total = Normal total | wrong (9.7) | confirmed |
| Vinquibus `Gunshot` (Harrowing Spire Block, 300 %) | the same data pattern as Verdilac: 260 = Normal 260, so probably scaled to 780 | inference, UNVERIFIED | same rule | unmapped (OQ-727) | unverifiable (no source beyond the data match) |
| Argo & Vel heavy glaive | x3 | AUD-ML-06 | none: ratio 0.22 fits neither mode | wrong (9.7) | confirmed |
| Syam, Nepheri, Edun projectiles | data already holds the multiplier (ratio 1.00, 1.00, 0.99) | calculation | ratio within 2 % of 1 | yes, correct | confirmed |
| Arum Spinosa, Quassus (Prime) | data holds the 2.5x / 5x: 175 = 70 x 2.5, 190 = 76 x 2.5 | pages | second heavy = 2 x first heavy | yes, correct | confirmed |
| Tenet Agendus, Tenet Grigori disk | the data value is final; no melee damage mods | pages | page only | Grigori yes; Agendus wrong bucket | confirmed |
| Tenet Grigori disk | also released by the heavy **slide** | `W:Tenet_Grigori` | page only | no | confirmed |
| Edun, Corufell | heavy slide performs the normal class heavy | pages | page only | no | confirmed (Corufell page; its Prime page is silent) |
| Korumm Block, Azothane Block, Jat Kusar heavy | flat slam-type damage | AUD-ML-09 | Korumm: attack name; others page only | wrong | confirmed, Azothane value in conflict |
| Caustacyst `Corrosive Wave` | linear falloff to 0 at 35 m (module) / 37.5 m (page) | page | `Falloff.Reduction = 1` | via `06` falloff | confirmed |
| Caustacyst `Corrosive Pool` | 98 at SC 0.50 (Coda 145 at SC 1.00) per second; page 8 s, module `EffectDuration` 4 | page | `EffectDuration`, `CritChance = 0` | listed, no tick rule | corrected: status chance added |
| Sampotes heavy slam shockwaves | not multiplied by combo, no CO, SC 0.10 | `W:Sampotes` | page only | multi-target only | confirmed |
| Tenet Exec heavy slam shockwaves | multiplied by combo; normal ones add combo; also triggered by the last hit of heavy-blade Forward Block combos | `W:Tenet_Exec` | page only | multi-target only | confirmed |
| Dabormu slide | orb with Knockdown and Tau status, max 3 active; page gives no damage value | `W:Dabormu` | nothing in the modules | no (new) | confirmed |
| Vitrica, Vitrica Prime `Glass Explosion` | 999; melee damage mods yes and CO no (Prime page); x M on heavy slams (Vitrica page); needs a glassed target; physical and elemental mods: no (Prime page), or yes on the shattered enemy and no on its radial (Vitrica page) | both pages | attack name | selectable only | corrected: the two pages disagree on elements |
| Harmony heavy | detonates DoTs | `W:Harmony` | page only | yes (`03` §9.7) | confirmed |
| Warfan slams | two hits | AUD-ML-15 | `Class = Warfan` | no | confirmed on 5 of 6 pages |

## 4. Detection patterns

Applied in this order. "Covers" counts melee records of today's module. The verifier reran every predicate on the module.

| Rule | Predicate → behaviour | Covers | Where it is wrong | Verified 2026-12-28 |
|---|---|---|---|---|
| P-01 | `CompatibilityTags` has `POWER_WEAPON_LITE` → ability combo, no heavies, no slams, `cycle_loop` | 8 | none found | confirmed, count reproduced |
| P-02 | `NO_ATTACK_SPEED` → AS bonuses ignored | 6 | Shadow Clones has no tag but caps AS at 1.5 | confirmed, count reproduced |
| P-03 | `POWER_WEAPON` without `_LITE` → exalted melee with fixed stance (Diwata: none) | 13 | Garuda Talons are not tagged: correct, they act as claws | confirmed, count reproduced |
| P-04 | attack has `BurstCount` → sequential bullets | 1 (Sarpa) | – | confirmed, count reproduced |
| P-05 | `Ranged` stance entry with `Dmg` D > 0 and its hand-named data attack with total T, Normal total N: `|T/(N·D/100) − 1| ≤ 0.02` → `as_data`; else `|T/N − 1| ≤ 0.005` and D ≠ 100 → `scaled`; else → must have a hand row | 22 Ranged entries outside gunblade and exalted stances | the third branch holds Argo & Vel, Arum Spinosa, Quassus, Agendus, Grigori, Caustacyst, Tatsu, Zenistar, Sigma & Octantis | corrected: needs D > 0 (Vitrica Aerial has D = 0) and the attack named by hand (Syam, Quassus have two candidates); then reproduces |
| P-06 | `Class = Gunblade` and `Ranged` entry → `Ranged Attack` x D % | 5 | – | confirmed, count reproduced |
| P-07 | `Class = Warfan` → slam hits twice | 6 | Quassus Prime's page does not state it | corrected: 5 of 6 pages state it |
| P-08 | exact throw attack names (`Throw`, `Charged Throw` and their explosions; not `Polearm Throw` or `Shield Throw`) → glaive cycle; `Class ≠ Glaive` → innate bounce explosions | 12 glaives + Wolf Sledge | Orvius quick throw; Sigma & Octantis `Shield Throw` is an aerial attack | corrected: exact names |
| P-09 | `UniqueToWeapon` stance table (key = name or `Family`) → combo override | 22 tables | misses unique slides and slams kept only on pages (Dabormu, Jat Kusar explosion) | confirmed, count reproduced |
| P-10 | `DefaultUpgrades` holds a path other than `InnateDamageRandomMod` or an ability name → "this weapon has a passive": require a hand row or a recorded "no damage effect" | about 31 | false negatives: Sibear, Dorrclave, Ekhein, Galariak Prime, Amanata, Dual Viciss, War, Tonkkatt, Coda Motovore, shield weapons, Venka Prime, Dex Nikana | confirmed, 31 records |
| P-11 | `DefaultUpgrades` holds `InnateDamageRandomMod` or `IsLichWeapon` → progenitor element | 11 `IsLichWeapon` | – | confirmed, count reproduced |
| P-12 | attack `CritChance = 0` → crit locked; status locked only by hand row | 3 (Korumm slam, two Corrosive Pools) | does not find Azothane or Dual Ichor fields (not in data) | confirmed, count reproduced |
| P-13 | `IncarnonDuration` present → Genesis melee: form +1.00 in A, 180 s | 24 | Obex pair is 90 s; the 4 native weapons lack the field (hand list: Praedos, Innodem, Ruvox, Thalys) | confirmed, 24 records; the module says 180 for the Obex pair too |
| P-14 | `WindUp` differs from the class mode → use the field | 10 non-exalted records (Argo & Vel, Tenet Agendus, Edun, Corufell, Corufell Prime, Sampotes, Volnus, Volnus Prime, Sarpa, Keratinos) | – | confirmed, count reproduced |
| P-15 | validation only: slam/N = 2 ± 1 % and heavy slam/N = 3 ± 1 % | 2 exceptions: Vinquibus 1.69 / 2.54, Dark Split-Sword (Dual) heavy slam 3.98 | the two may be real or data errors; report them | confirmed, count reproduced |

Only on pages, so a hand-kept record per weapon is needed: every value of table A; default stances (AUD-ML-17); `heavy_A`, `heavy_crit2`, `tennokai_bonus` flags (AUD-ML-10); damage bucket of projectiles (AUD-ML-04);
`combo_slam_scaled` (AUD-ML-08); flat slam damage (AUD-ML-09); Incarnon perks (AUD-ML-12); combo tier rules of Venka Prime and Dex Nikana; innate Initial Combo of Synoid Heliocor, Furax Wraith and Fragor Prime.
Suggested guard: the data build fails when a melee record is new since the last run and has no reviewed entry ("no exceptions" counts as an entry).

## 5. Toggle candidates

| Toggle | Scope | Default | Automatic default | Relation to existing toggles |
|---|---|---|---|---|
| Ability combo: `simulated` / fixed 1..12, plus cast interval | per weapon (8) | `simulated`, 1.0 s | P-01; starts at the build's Initial Combo | replaces the default of T-11 |
| Weapon passive active: off / on / stack count | per weapon, one control per passive | follow T-02: `all_max` → on with full stacks; `simulated` → own-event passives (Lesion, Sibear, Ekhein, Wrath, Pride, Dual Viciss, Tonkkatt, Galariak) driven by the schedule, external ones (blocking, kills, other weapon) 0 | table A trigger class | extends T-02 |
| Heavy-only bonuses apply to the heavy projectile | per attack (9-C heavy rows) | per AUD-ML-10; Edun off | hand row; note "yes at close range" for Edun, Syam, Destreza | new; also answers OQ-717 per weapon |
| Combo mini-slams hit the target and scale with combo | per weapon (Gram Prime, Masseter pair, Paracesis) | on | weapon list | new; needs T-10's M or the simulated count |
| Combo and unique shockwaves hit the target | per weapon | on for Korumm, Azothane, Jat Kusar; off elsewhere | attack in table 9-C | new |
| Incarnon form active | per weapon | on when Evolution I is installed | P-13 and hand list | overlaps `07` §9.10; same idea as T-39 for guns |
| Stance multiplier applies to Incarnon flat | global | off (AUD-ML-02) | – | temporary, until test 6.1 |
| Zenistar disc deployed | per weapon | off for light plans, on after the first heavy | plan of T-30 | parameter of T-30 |
| Tatsu charges at start | per weapon, 0..5 (9 with Revenant) | 0 under `simulated`, 5 under `all_max` | T-02 | parameter of T-30 `slide_loop` |
| Pellets, spines, waves or daggers that hit | per attack | all; 2 for Exalted Blade heavy waves | – | T-41 exists: extend it to table 9-C attacks and waves. Needed because Quassus daggers "may occasionally get merged", and Redeemer notes "only 1 pellet will hit" when too close |
| Combo points per gunblade shot | per weapon | 1 per pellet | – | new, only until test 6.6 |
| Signature warframe | global (the selected frame) | from the build's frame, else none | `W:Signature_Weapon` table | same input as T-16's Saryn rule |
| Combo used: Neutral / Forward / Block / Forward Block | per weapon | Neutral; show the best of the four | – | exists as T-30 K; suggest that the UI ranks the four combos so the user need not try each |

T-08 (stealth), T-09 (heavy, start combo) and T-10 (fixed combo) need no change of meaning. T-10 must also feed the *upper* gate of Melee Scourge (AUD-ML-20): with T-10 = 12 the arcane is off.

## 6. Open questions for in-game testing

Unless stated: Simulacrum, unarmoured level 1 target with high health, no mods, no crit, combo below 20. Numbers are before rounding.

1. **AUD-ML-02.** Skana Incarnon Genesis with an Evolution II perk (X = 100, B = 120), form off. Hit with a 200 % strike of a Sword stance: 440 if the stance multiplies the flat, 340 if not. Repeat with Ack & Brunt: 598 or 448.
2. **AUD-ML-05/06.** Verdilac Block combo waves: 852, 426, 1,065 or 213 each. Argo & Vel heavy glaive: 600 or 200.
3. **AUD-ML-08.** Paracesis (B = 222) with Tempo Royale Neutral at 12x combo, one target. Mini-slam number: about 2,664 (scaled), 222 (unscaled) or none. Repeat with Pressure Point.
4. **AUD-ML-07.** Prisma Machete (193), first heavy: four numbers of 241.25 (sum 965) or 289.5 (sum 1,158).
5. **AUD-ML-04.** Tenet Agendus heavy disk without a progenitor bonus, with and without Primed Pressure Point: 2,880 both times, or 2,880 and 7,632. Same check for Tatsu Soul Swarm: 96, or 96 and 254.4.
6. **AUD-ML-23.** Combo counter after one full-hit Redeemer shot at 5 m: 1, 5 or 10. After one Sarpa shot: 5.
7. **AUD-ML-01.** Landslide with Corrupt Charge, first cast: 700 (2x) or 350 (1x). Blade Storm: counter after one enemy hit: 3 or 20.
8. **AUD-ML-15.** Gunsen (160), normal slam at the centre: one or two numbers of 320. Heavy slam: 480 alone, or 480 and 320. Repeat with Quassus Prime.
9. **AUD-ML-13.** Lesion with Primed Fury and an active Frenzy: time 20 loops of one combo; speed ratio to no buff 1.7825 (multiplicative) or 1.70.
10. **AUD-ML-09.** Korumm Block combo shockwave on the struck target: is a third number of 1,040 shown, and does it become 3,120 with Seismic Wave? Azothane Block shockwave: 85 or 170.
11. **AUD-ML-10.** Arum Spinosa first heavy with and without Killing Blow; Syam wave crit rate with True Steel (CC 0.22): 0.484 or 0.748.
12. **Corufell**: does one heavy input fire one or two projectiles ("up to two consecutive")?
13. **OQ-714** stays open: I found no page that explains the stance field `StatusMultiplier` (Blind Justice, Tranquil Cleave, Decisive Judgement).

## 7. Checked and found correct

- Module structure: 135 stance entries, 22 unique tables, 28 stanceless, 21 Conclave; durations on 250 of 251 PvE stance combos (missing: Gleaming Talon Block).
- All τ_class values of 07 §5.2 and the global median 0.40 reproduce from today's stance module.
- 22 `Ranged` stance entries outside gunblade and exalted stances, as 07 §9.7 states.
- The only stance data change since the baseline is the finisher damage of Bayonet (2 x 1200 %) and Hysteria (5 x 1000 % + 400 %); both agree with `W:Finisher`, and Hysteria with 07's "54x (10x x 5 + 4x)".
- Table 9-A against the current `W:Melee` table: every class except Machete heavy 1 (Gunblade and Bayonet rows are new).
- κ_w members: Hirudo 6.5, Coda Hirudo 6.503, Korrudo 10.699, Tak & Lug 12 against the class; no new member.
- Slams at 2x and heavy slams at 3x: all records except the two in P-15.
- Combo rules: 20 per tier, cap 12x, Venka Prime 13x, Dex Nikana 11 per tier and 11x, base durations, Initial Combo 40 per second, efficiency cap 90 % (`W:Melee_Combo`, only edit since the baseline: Vitrica Prime).
- Normal attacks are not multiplied by the combo multiplier (`W:Melee_Combo` §Mechanics).
- Tennokai: 15 %, 2 s, one event per input, gunblade shots counted per shot, other wind-up bonuses excluded (`W:Melee` §Tennokai, `W:Discipline's_Merit`).
- Gunblade shots scale with the stance % and heavies with 400 % (four weapon pages, AUD-ML-28).
- Glaive rules: explosion 1x headshot, Volatile at 50 %, no combo gain, no spending; crit-doubling bugs still listed (`W:Glaive_(Weapon_Type)`).
- Table 9-C as_data for Syam, Nepheri, Edun, Arum Spinosa, Quassus (Prime), Tenet Grigori.
- Harmony (`03` §9.7), Paracesis' Sentient bonus and Arca Titron (`04` §5.12-5.13) match their pages.
- Garuda Talons: no Strength scaling, any Claw stance (`W:Garuda_Talons`).
- Zaw records carry no wind-up in the wiki modules, as 07 §9.9 states.

## 8. Refuted during verification

No finding was refuted as a whole. One part was:

- **From AUD-ML-16: "Wolf Sledge's throw charge scales with attack speed when a stance is equipped."** The claim rested on `W:Wolf_Sledge` §Notes ("Charge Time and short throwing animation is
  affected by Attack Speed mods"; wind-up bonuses are "only visual"). Two stronger sources say the opposite: the DE patch note of Update 36 on the same page ("Fixed Wolf Sledge not benefitting from
  Heavy Attack Wind Up Speed Mods or Tennokai's Wind Up Speed bonus"), which ranks above page prose in 00 §1.4, and `W:Attack_Speed`, whose wind-up text was clarified on 2026-10-16
  ("Ranged charge attacks on weapons such as Glaives and Wolf Sledge are not affected by Attack Speed, only by Heavy Attack Wind Up Speed"). 07 line 1246 and EC-07-22 are right; do not change them.
