Status: cross-checked (2026-12-28, one verifier pass)

# Audit 2026-12-28: Condition Overload family and per-weapon additive or multiplicative behaviour

Abbreviations: **CO page** = `W:Condition_Overload_(Mechanic)`, revision 2838812 (2026-12-27), cached as
`research/external/cache/wiki/Condition_Overload_(Mechanic).wiki`; **Testing page** = its subpage `/Testing`, revision
2838568 (2026-12-27), cached as `Condition_Overload_(Mechanic)__Testing.wiki`; **old CO page** = revision 2825275
(2026-11-23), the one the spec imported (`?action=raw&oldid=2825275`). `D:<weapon>` = `Module_Weapons_data_*.lua`.
A, C, B_ref, G_F, ρ_co, κ as in spec 00 §2.4. "PPP" = Primed Pressure Point (A = 1.65).

## 1. Scope and method

Read: spec 00 §3.3, §5.2 (D-056 to D-060), §6.1 (T-04, T-05, T-43), §1.2-1.3; spec 04 §2, §3.1, §3.2, §3.4, CO items of
§12-§15; 03 §14; 07 §7.6 and table 9-C; 01 table 4.8-A (Primary Compression); `F:wiki-additive-vs-multiplicative-edge-cases`
and the CO parts of the inspiration findings.

Done:

1. Downloaded the CO page as of today and as of 2026-11-23, parsed both attack catalogues with a script and compared them
   row by row; then compared today's rows with the 202 rows of 04 §2.14.
2. Parsed all eight weapon modules (919 entries) with a small Lua-table parser, resolved the spec's `Data attack` column
   (all rows resolve, to 216 distinct weapon-attack pairs), implemented 04 §2.5 D2-D6 plus 06 E-6.23 (parent links and
   its override table), and compared.
3. Downloaded the current text of all 656 weapon pages (14 batched API calls) and extracted every line about
   Galvanized Aptitude/Savvy/Shot, Condition Overload, GunCO and Secondary Shiver. This is a **third wiki source** that
   the spec does not use; it is worded almost uniformly ("Galvanized X is multiplicative to base damage sources on direct
   hits from Y").
4. Read the CO code of the inspiration (v5.07) and 15 live weapon records from its `/getWeapon.php`.

Not covered: in-game tests (none possible here); the community spreadsheets the CO page cites (Google Docs, not opened);
the numeric values of the stance ratios beyond confirming they did not change; Primary Compression beyond what question 3
needs (another audit may own it).

**What changed on the CO page since the spec's import (2026-11-23 to 2026-12-27).** Old: 201 catalogue rows (corrected in
verification, was "199"), new: 205 (2 Corecracker rows, 2 splits). No existing row changed its behaviour, damage values or ratio
(re-diffed by the verifier with an own parser; the stance table is byte-identical).

| Change | Detail | Spec impact |
|---|---|---|
| Added | Corecracker (Brysko's exalted pistol, U45): Normal Attack 550 / 550 / 100 % Adding; Alt-Fire Direct Hit 75 / 75 / 100 % Multiplying | AUD-CO-09 |
| Split | Zakti and Zakti Prime; Artemis Bow uncharged and charged (same values) | none, spec already resolves both |
| Notes changed | Tenet Agendus, both waves: new note (no melee base damage; "Also does not factor Melee Combo or Stance multipliers") | AUD-CO-01 |
| Renamed | Attack names now follow `Module:Weapons/data` (edit 2838299 "attack names as in Module:Weapons/data") | AUD-CO-16 |
| Moved | The behaviour column moved from second-last to fourth place ("Moving Math/Stacking Behavior column") | an importer keyed on column position breaks |
| Status list | Bind, Marrow, Rend and Glue procs now count | AUD-CO-08 |
| Shattering Frost | "Also affects Amps" | out of scope (amps) |
| Slams | listed as not applying CO "on every non-directly hit target" | no change needed, see section 7 |
| Removed | nothing | |

**Which rows E-11 cannot express:** Tenet Agendus (CO term without the combo multiplier on a *multiplying* attack,
AUD-CO-01); Tenet Detron (the real cause is a different attack record for extra pellets, AUD-CO-05); Innodem ("sometimes
doubled", AUD-CO-15). Everything else fits none / adding / multiplying with ratio, `co_omit`, fixed base and per-tick.
Rows 11, 14 and 148 fit the model but carry a wrong ratio (AUD-CO-06).

## 2. Findings

### AUD-CO-01 Tenet Agendus disk: wrong damage bucket and CO term multiplied by combo
- Severity: major
- Kind: outdated, contradiction
- Spec location: 04 §3.4 `single_bucket` row and rule M3 (lines 880, 893); 04 §2.14 rows 165-166 (lines 746-747); E-4.3 (line 273); 07 table 9-C (line 1309)
- Spec says: the "Energy Disk" uses `max(0, 1 + A_m + A_w)` (Pressure Point applies); `Y = Y0·(1 + 0.2·C)·G_F`, with the combo multiplier M in G, so M multiplies the CO term.
- Evidence: CO page, Melees, both Agendus rows: "The Energy Disk's damage does not increase with melee base damage sources such as Pressure Point and Arcane Fury. However, universal weapon damage bonuses such as Arcane Arachne ... do increase the Energy Disk's damage and are affected by CO multiplicatively. Also does not factor Melee Combo or Stance multipliers." Edit 2838709: "CO does not factor Tenet Agendus' combo multiplier". `W:Tenet_Agendus` §Tips: "Unaffected by Melee Damage Mods like Primed Pressure Point"; §Characteristics: 2880 is "Based on 576 and multiplied by 5 by the heavy combo". So 0.2 = 1/5: the CO term scales from the un-multiplied 576. Calculation (python3), 2 statuses (C = 1.6), 12x combo, no universal damage: page 2880·12 + 576·1.6 = **35,481.6**; spec 2880·12·1.32 = **45,619.2** (+29 %); spec with PPP **120,890.9** (3.4 times too high). `W:Arcane_Arachne` calls Arachne "additive" on Agendus, but it says the same of Tenet Grigori, which the spec already treats as `universal_only`; "additive" there means additive with the other universal bonuses.
- Proposed correction: move Tenet Agendus from M3 to `universal_only`. Allow `co_omit` on multiplying rows: `Y·G = B'·max(0, 1 + A_w)·G'·(O + ρ_co·C)`, where O = product of the `co_omit` factors (here M(c)) and G' = the remaining G. Flag rows 165-166 `co_omit = {combo}`: the 5x heavy factor is already in the data value 2880 (`as_data`, S_j = H_j = 1, 07 table 9-C) and already taken out by ρ_co = 0.2, so adding `stance` to `co_omit` would do nothing at best and count it twice at worst. TV-04-34 stays valid only at combo 1x with its A read as A_w.
- Confidence: high for the bucket (two pages), medium for the combo part (one page, one editor). Test 1 in section 6 settles it.
- Verification: corrected (2026-12-28): read both CO rows, edit 2838709 and `W:Tenet_Agendus` L10, L43-46: Pressure Point excluded, universal bonuses, combo and crit apply to the disk, CO "multiplicative to Universal Weapon Damage ... at only 20 %". Re-ran the numbers: 35,481.6 / 45,619.2 / 120,890.9. Changed: `co_omit` is `{combo}` only (was `{combo, stance}`). The bucket part is the same defect as AUD-ML-04 in the melee audit: one ticket.

### AUD-CO-02 Vadarya Prime: the main shot gets no CO because a row for its lightning is mapped onto it
- Severity: major
- Kind: flaw
- Spec location: 04 §2.14 row 82 (line 663)
- Spec says: "Primary Fire Lightning Strikes" resolves to data attack "Normal Attack", behaviour `none`.
- Evidence: `D:Vadarya Prime` has exactly one attack, "Normal Attack", Hit-Scan, 400 Electricity: the sniper's own shot. The CO page row is about the lightning ("Primary Fire Lightning Strikes | AoE | N/A"). `W:Vadarya_Prime` L17, under the lightning bullets: "Damage is not affected by Galvanized Aptitude". The Testing page lists the weapon as tested, "Additive". Calculation: 400 damage, Serration, 2 statuses, 2 stacks: spec 400·2.65 = 1060; correct 400·(2.65 + 1.6) = **1700** (spec 38 % low).
- Proposed correction: row 82 becomes `no_data_attack` (lightning is not in the data); "Normal Attack" takes D6 `adding` 1.0 with `co_tested = true`. Add a data-build check: a `none` row may not resolve to a weapon's only firing attack unless reviewed.
- Confidence: high.
- Verification: confirmed (2026-12-28): `D:Vadarya Prime` has the single Hit-Scan attack "Normal Attack" (400); the page row names only the lightning (type AoE); L17 stands under the lightning bullets; Testing page "Additive". The inspiration does not exclude the shots either. No other spec section repairs the mapping (04 L427 names the lightning correctly, only row 82 maps it wrongly). 1060 / 1700 recomputed.

### AUD-CO-03 Multiplying variants are missing from the catalogue and fall to `adding`
- Severity: major
- Kind: gap
- Spec location: 04 §2.5 D6 (line 353) and §2.14; the family-row rule at line 531 expands only the tokens a row names
- Spec says: "Data attacks that no row names receive the §2.5 defaults".
- Evidence: these attacks have no row, get D6 `adding` 1.0, and two independent wiki sources say otherwise:

| Attack | Behaviour | Weapon page note | Testing page |
|---|---|---|---|
| Coda Bubonico: Auto, Burst | multiplying | "Galvanized Savvy is multiplicative ... on direct hits" | Multiplicative |
| Fulmin Prime: Semi-Auto Mode | multiplying | "multiplicative to semi-auto's base damage sources" | Multiplicative |
| Trumna Prime: Grenade Impact | multiplying | "... on direct hits from alt-fire" | Multiplicative |
| Epitaph Prime: Charged Shot, Uncharged Direct Hit | multiplying | "... in both firing modes" | Multiplicative |
| Akarius: Rocket Impact | multiplying | "... on direct hits" | Multiplicative |
| Coda Catabolyst: Partial Reload Impact, Reload From Empty Impact | multiplying | none on its own page | Multiplicative |
| Latron Wraith: Incarnon Form | multiplying | none | "Additive, but Multiplicative on Incarnon" |
| Mk1-Paris: Incarnon Form Charged Shot | multiplying | `W:Paris_Incarnon_Genesis`: "multiplicative ... on Incarnon Form direct hits" | "... Multiplicative on Incarnon" |
| Onos: Normal Attack | multiplying | "... on direct hits from primary fire" | Multiplicative |
| Daikyu: Charged Shot | adding, ratio 0.5 | "acts the same as damage mods like Serration" | "Additive, but bonus only applies to uncharged (base) damage" |

  The inspiration's live data also sets `isCoMult` on the four of these I sampled (Coda Bubonico both attacks, Fulmin Prime, Epitaph Prime both attacks, Akarius); it does not set it on Mk1-Paris. Size of the error with Serration and C = 1.6: multiplying 2.65·2.6 = 6.89, adding 2.65 + 1.6 = 4.25, so the spec is **38 % low** (true value 1.62 times higher; 2.16 times at Hornet Strike with C = 3.6).
- Proposed correction: add the rows above, and add the family-inheritance rule R2 of section 4 for variants released later. Also likely, no direct source: Corufell Prime "Charged Projectile", Quassus heavy daggers (rows 160-161 name only Prime), Artemis Bow Prime (fixed 75; its data is identical to Artemis Bow), Kuva Grattler and Larkspur ("Likely Multiplicative" on the Testing page).
- Confidence: high for the table, medium for the "also likely" list.
- Verification: confirmed (2026-12-28): every weapon-page note and Testing entry in the table was read and is as quoted; no document in docs/mechanics names these variants for CO; all attack names exist in the data. An own script finds the same 12 attacks by Family + AttackName. Of the inspiration's live records re-fetched, Coda Bubonico, Fulmin Prime, Epitaph Prime and Akarius have `isCoMult`; Mk1-Paris **and Trumna Prime** do not (Trumna has it), so the wiki pages carry those two. Daikyu has no uncharged attack in the data, so its 0.5 rests on the Testing page alone. For Quassus the ratios 0.4 / 0.2 and `no_combo` must be copied from the Prime rows, because neither R3 nor R5 yields them.

### AUD-CO-04 Atmospheric archguns do not match any catalogue row
- Severity: major
- Kind: gap
- Spec location: 04 §2.14 rows 170-183 (lines 751-764); 04 §2.11
- Spec says: rows are keyed to `Arbucep`, `Kuva Ayanga`, `Corvas Prime`, `Grattler`, `Larkspur Prime`, `Mandonel`, `Mausolon`, `Velocitus`; only row 172 names an "(Atmosphere)" record.
- Evidence: the module has separate records with the same attack names (`D:Arbucep (Atmosphere)`, `Kuva Ayanga (Atmosphere)`, `Corvas Prime (Atmosphere)`, `Grattler (Atmosphere)`, `Mandonel (Atmosphere)`, `Velocitus (Atmosphere)`, ...). My script finds 16 atmospheric attacks that share name and family with a multiplying row and get D6 `adding` (14 on the same weapon, plus Kuva Grattler and Larkspur). 09 line 213 accepts both slots as archguns. The Testing page's section title is "Archgun (Atmosphere)", so the tests were made on the atmospheric versions.
- Proposed correction: archgun rows apply to both records of the weapon. In the pipeline: strip the suffix " (Atmosphere)" before matching, but only when both records give the attack the same `ShotType`. That condition matters for Corvas: its atmospheric shots (row 172, `adding`) are Hit-Scan, the plain ones are Projectile, so row 172 must not be copied to plain Corvas (its projectile relative Corvas Prime multiplies; untested).
- Confidence: high that the spec mis-resolves; medium that both modes behave alike (only the atmospheric mode is stated as tested). Matters only with Secondary Shiver or Shattering Frost, the only CO sources on archguns.
- Verification: corrected (2026-12-28): own script: 14 atmospheric attacks are twins of multiplying rows, plus Kuva Grattler and Larkspur ("Likely Multiplicative"); 09 L213 accepts both slots; the Testing section is titled "Archgun (Atmosphere)". Added the same-`ShotType` condition: 7 weapons (Corvas, Cyngas, Dual Decurion, Prisma Dual Decurions, Imperator, Imperator Vandal, Phaedra) are Projectile in space and Hit-Scan in atmosphere.

### AUD-CO-05 Tenet Detron: extra pellets are plain Detron pellets, not weaker CO
- Severity: major
- Kind: flaw
- Spec location: 00 §3.3 E-11 κ (line 475), §2.4 `co_ms_factor` (line 302); 04 E-4.3 (line 274), row 114, TV-04-35 (line 2497); 02 OQ-212 (line 1551)
- Spec says: every pellet j ≥ 1 deals the 26-damage pellet with 65 % of the CO term.
- Evidence: `W:Tenet_Detron` L56: "Projectiles created by modified multishot on Tenet Detron use the Detron stats which results in significantly worse critical chance and critical damage, and slightly worse status chance. Condition Overload effects continue to scale off of Tenet's 26 damage rather than Detron's 40, resulting in CO being only 65% effective. The alt-fire is unaffected". 26/40 = 0.65. So the CO amount is the full 26·C and the *pellet base* is 40; and only pellets added by multishot **mods** are affected, not the innate 10. Data: Detron 40 Radiation, CC 4 %, CM 1.5, SC 12.86 %; Tenet Detron 26, 18 %, 2.0, 10 %. Per pellet, no damage mods, C = 2.4: innate 26 + 62.4 = 88.4 for all ten (spec gives 66.6 for nine of them, 25 % low); extra 40 + 62.4 = 102.4 (spec 66.6).
- Proposed correction: delete κ. Give Tenet Detron "Normal Attack" a flag `extra_pellet_record = Detron: Normal Attack`: pellets j ≥ MS0 (10) use Detron's damage (40) and crit record (4 %, 1.5x), a status chance of **9 %** per pellet (Detron's 0.90 total divided by Tenet's 10 pellets, not Detron's own 12.86 %), and `B_co = 26` (Tenet's B_ref); pellets j < 10 are normal with κ = 1. "Burst Shot" unaffected. This answers the generated-pellet part of OQ-212 for this weapon (`n_pel − MS0`).
- Confidence: high for the mechanism (explicit statement, the ratio matches the data exactly). Unknown: whether the progenitor bonus applies to the extra pellets' 40.
- Verification: corrected (2026-12-28): `W:Tenet_Detron` L56 is as quoted, the module values match, 26/40 = 0.65, and 88.4 / 102.4 / 66.56 recompute. Edit 2796822 (2026-08-03): "upon further testing, co-like still uses tenet base damage on ms". Changed the status part: the page says "slightly **worse** status chance", which 12.86 % against 10 % is not; edit 2796820 explains it: "MS bug uses base's 90% sc pre-ms-division then divides by tenet's 10ms to get 9% base sc". 02 L260-263 and L1193 state the same wrong pellet range (j ≥ 1) and need the correction too.

### AUD-CO-06 Incarnon radial rows 11, 14 and 148 carry a ratio measured against flat-inflated damage
- Severity: major
- Kind: flaw
- Spec location: 04 §2.14 rows 11, 14, 148 (lines 592, 595, 729); §2.6 `parent` row (line 367); §2.9
- Spec says: ρ_co 0.9459 (Braton family), 0.2364 (Burston family), 0.9021 (Zylok family), `co_ref = parent`. The spec contradicts itself here: §2.14 (line 537) says "For Incarnon rows ρ_co = 1 relative to B_ref (the flat is excluded by E-4.3)", the column gives the ratios above, and §2.6 tells the pipeline to recompute parent / child.
- Evidence: the listed damage contains the Evolution II flat. Braton Prime 74 = 70 + 4 (Daring Reverie X = 4, `W:Braton_Incarnon_Genesis`), Burston Prime 55 = 13 + 42 ("Increase Base Damage by +42", `W:Burston_Incarnon_Genesis` L52), Zylok 776 = 700 + 76 (X = 76, `W:Zylok_Incarnon_Genesis`). `D:` gives the radials 70, 13 and 700 without flat. The CO bonus (70, 13, 700) equals the radial's **own** flat-free base, so the ratio to B_ref is 1.0 in all three. Using the stored ratio with B_ref, which already excludes the flat, excludes it twice: Burston Prime, C = 1.6, no mods: 55 + 0.2364·13·1.6 = 59.9 instead of 55 + 20.8 = **75.8**. The spec's alternative ("the pipeline recomputes ρ_co = parent/child") gives 1.0 for Braton and Burston but 500/700 = 0.714 for Zylok Prime, whose hitscan is 500 (row 149), against a measured 700. These three rows also lack the note "CO-bonus scales off hitscan damage" that Ambassador, Ferrox, Opticor and Trumna carry.
- Proposed correction: rows 11, 14, 148: `co_ref = self`, ρ_co = 1, flags `direct_target_only, flat_excluded`. State in §2.14 that "B listed" of an Incarnon row may include the flat, and make the build check `B listed` against data ± flat.
- Confidence: high for the arithmetic; medium that the parent rule does not apply (Zylok is the only weapon where the two bases differ). Side note: 76 is the page's first X column (Zylok) while the row says it lists Zylok Prime (X = 30), so the page itself mixes variants; the CO value 700 is unaffected.
- Verification: corrected (2026-12-28): data give radial / hitscan 70 / 70 (Braton Prime), 13 / 13 (Burston Prime), 600 / 400 (Zylok), 700 / 500 (Zylok Prime); the flats are +4, +42 and 76 (Zylok) or 30 (Zylok Prime) on the Genesis pages; "with inactive Daring Reverie / Precision's Payoff" on the CO page means the conditional half is off, the flat is on. 59.9 / 75.8 and test 5 recompute. Corrected the "Spec says": line 537 already states ρ_co = 1 for Incarnon rows, so the defect is three statements that disagree, and the 59.9 result follows only for a reader who uses the column. For Braton and Burston own base and parent base are equal; only Zylok distinguishes them.

### AUD-CO-07 Six families of melee projectiles are `multiplying` and ignore Pressure Point; the spec says neither
- Severity: major
- Kind: gap, contradiction
- Spec location: 04 §3.4 M3 and M4 (lines 893-894), table row `single_bucket` (line 880); 07 table 9-C (Tatsu, Caustacyst lines)
- Spec says: Ceramic Dagger, Ack & Brunt and Hate Incarnon projectiles are `single_bucket` (Pressure Point applies); Okina, Tatsu and Caustacyst projectiles are `standard` by M4; all take D6 `adding`.
- Evidence (all from the weapon or Genesis page):

| Attack (data name) | Pressure Point | Universal damage | CO |
|---|---|---|---|
| Okina, Okina Prime "Spectral Dagger" | "not affected by ... Pressure Point" (L41) | affected (L42) | "multiplicative to sources of universal base damage" (L44) |
| Ceramic Dagger "Spectral Dagger" | not affected (L40, L107) | affected (L38) | "multiplicative to base damage bonuses" (L110); "ignores the +100 / +120 innate damage" (L112, L114), flats which "do not apply either" to the daggers (L108) |
| Ack & Brunt "Spectral Axe" | not affected (L40, L110) | affected (L38) | "multiplicative to base damage" (L111) |
| Hate "Spectral Blade" | not affected (L40) | affected (L38) | "affected by Condition Overload"; behaviour not stated |
| Tatsu, Tatsu Prime "Soul Swarm Projectile" | not affected (L28-29) | affected (Tatsu Prime) | "affects the souls' damage multiplicatively" (Tatsu Prime L39) |
| Caustacyst, Coda Caustacyst "Corrosive Wave" | "not affected" | affected | Testing page: Caustacyst "Multiplicative" |

  The explosions of Okina, Ceramic Dagger, Ack & Brunt and Hate get no CO (D2 already gives `none`). Ack & Brunt axes are also "not affected by the stance mod, combo multiplier". The Testing page disagrees on Ack & Brunt ("No Effect") and says "Special" (Okina) and "Unknown" (Ceramic Dagger, Tatsu). Example: Okina dagger 140 with PPP, C = 1.6: spec 140·(2.65 + 1.6) = 595; page 140·2.6 = **364**.
- Proposed correction: `universal_only` for all of them, `multiplying` ρ = 1 for all except Hate (`multiplying`, co_tested = false), and an attack filter for the Evolution II flat (04 L1681 has the mechanism): X does **not** reach the spectral projectiles of Ack & Brunt (+150), Ceramic Dagger (+100, +120) and Hate (+30) at all, so no special CO exclusion is needed there; Ceramic Dagger's conditional +80 (Breacher's Opportunity) does reach them; on Okina it is the reverse, the flat (+60, Prime +20) reaches only the daggers and not the weapon. "Corrosive Pool" is the reverse: Pressure Point yes, universal damage no, CO none. `single_bucket` then keeps only Exodia Epidemic and Wolf Sledge (not checked here).
- Confidence: high for the bucket, medium for CO (one page each).
- Verification: corrected (2026-12-28): all six pages read, quotes are right; Testing page entries as stated (Coda Caustacyst has no tested entry). 595 / 364 recomputed. Replaced the proposed treatment of the Evolution flat, which misread `W:Ceramic_Dagger_Incarnon_Genesis` L107-114 (see also `W:Ack_&_Brunt_Incarnon_Genesis` L40 and `W:Okina_Incarnon_Genesis` L123). Reach: 07 table 9-C triggers only Tatsu (slide) and Caustacyst (heavy) in default plans; the four Incarnon projectiles are evaluated only when selected directly. The bucket part duplicates AUD-ML-04 and AUD-WB-04: one ticket.

### AUD-CO-08 Three new statuses count; the maximum is 20, not 17
- Severity: major
- Kind: outdated
- Spec location: 03 §14 E-3.12 (line 1136 on, "s over the 18 StatusTypes ... n ≤ 17"); 00 §2.2 `StatusType` (line 190); 04 line 215, EC-04-28, OQ-408
- Spec says: 18 status types, n ≤ 17; Bind, Marrow and Rend appear nowhere in docs/mechanics (grep: 0 hits).
- Evidence: CO page §What Counts lists Bind, Marrow, Rend and Glue ("only found on Scyto Raknoids"); edit 2837196: "new physical procs count". `W:Condition_Overload`, `W:Galvanized_Aptitude`, `_Savvy`, `_Shot` all list "Bind, Marrow, Rend ... Tau" and say "the maximum number of status effects that can be applied to an enemy is 20", because Lifted and Knockdown exclude each other. Bind is "one of the three secondary physical damage types, composed of Impact and Tau" (`W:Damage/Bind_Damage`), released with Update 45 (2026-12-09).
- Proposed correction: add BIN, MAR, REN to `StatusType` (their own effects belong to the damage-type audit), n ≤ 20; ignore Glue (one enemy). Close OQ-408 with 20. In `weapon_types` mode the new types count as damage types of the attack.
- Confidence: high.
- Verification: confirmed (2026-12-28): the CO page list, edits 2837196 and 2826494 (Glue) and the four mod pages ("the maximum number of status effects that can be applied to an enemy is 20") read; 18 damage-type statuses + Microwave + one of Lifted / Knockdown = 20; grep of docs/mechanics for the three names: no hit.

### AUD-CO-09 Attacks with a stated behaviour that the spec does not have
- Severity: major
- Kind: gap
- Spec location: 04 §2.10, §2.14
- Spec says: nothing on these (grep), so D6 or D3 applies.
- Evidence and proposed rows:

| Attack | Behaviour | Source |
|---|---|---|
| Corecracker "Alt-Fire" (projectile) | multiplying 1.0 | CO page; `W:Corecracker_(Weapon)` |
| Corecracker "Normal Attack" | adding 1.0 (same as D6; mark tested) | CO page |
| Vondar "Alternate Fire" | none | `W:Vondar` L26: "Galvanized Savvy mod doesnt work on Alternate Fire" |
| Grimoire "Active Attack" (alt-fire) and radials | none | `W:Grimoire` L55: "Alt-Fire and the radial effect of the primary attack do not receive any damage bonus from Galvanized Shot" |
| Grimoire "Normal Attack" | adding 1.0 (as D6; mark reported) | same page L73-75: "Neither fire mode seems to work properly with Galvanized Shot", explained by the next line: "The **main projectile of the primary fire mode works at the expected value**, but the radial effect is not affected at all" |
| Embolist with Vile Discharge (augment alt-fire; no data attack) | multiplying | `W:Vile_Discharge`; Testing page |
| Artemis Bow Concentrated Arrow | none | Testing page "No Effect"; the spec has the `off_with` flag, but data attacks "Concentrated Arrow ... Shot" would take D6 |
| Spinnerex special, Thalys shards | none | weapon pages; no matching data attack |
| Vitrica Prime "Glass Explosion" | none | weapon page; the data attack exists (AoE, 999) and D2 already gives `none` |

- Confidence: medium (one page each; the Vondar and Grimoire lines are informal player notes).
- Verification: corrected (2026-12-28): pages of Corecracker, Vondar, Grimoire, Embolist, Vile Discharge, Spinnerex, Thalys and Vitrica Prime read; "Concentrated Arrow ... No Effect" is on the Testing page. Changed: Grimoire's primary projectile is not uncertain (the quote had been cut before its explanation), and Vitrica's explosion does have a data attack. The same Grimoire section says the alt-fire's base damage "is listed as 350, but is actually 280"; the module has 350.

### AUD-CO-10 T-04 cannot represent what the user needs
- Severity: major
- Kind: gap
- Spec location: 00 §6.1 T-04 (line 1025); 04 §2.5 `co_tested`; `docs/architecture/domain-model.md` L576 (`co_multiplicative: bool`)
- Spec says: one global on/off; on turns every `adding` attack into `multiplying`; `none` stays `none`.
- Evidence: the switch cannot (a) fix one weapon without breaking the others, (b) turn a wrongly catalogued `multiplying` attack into `adding`, (c) enable CO on a `none` attack or disable it, or (d) say which values are guesses: `co_tested` is one bit, although 04 has at least four levels of evidence. Where the behaviour is unknown the two answers differ by 1.62 times (Serration, C = 1.6) to 2.16 times (Hornet Strike, C = 3.6).
- Proposed correction: section 5, TG-1 and TG-2.
- Confidence: high.
- Verification: confirmed (2026-12-28): T-04, 04 §2.5 and `domain-model.md` L576 read; `conditions.overrides` (L638) overrides effects, not an attack's CO behaviour, and no other per-attack CO override exists in docs/. 1.62 and 2.16 recomputed.

### AUD-CO-11 The default rules are reliable for hitscan but wrong for one projectile in three
- Severity: major
- Kind: gap
- Spec location: 04 §2.5 D1-D6
- Spec says: the "projectiles tend to multiply" pattern "is **not** a default".
- Evidence: script results, method in section 4. (1) On the 216 catalogued attacks D2-D6 give the right behaviour for 96 (44 %) and the right behaviour and ratio for 54 (25 %); expected, since the page lists "only discrepant attacks". (2) On all 539 direct attacks with a tested weapon (catalogue row, else the Testing page's weapon-level entry): behaviour right 433 (80 %). Hitscan 247 of 248 `adding`, and the one exception is the mis-mapped row of AUD-CO-02. Projectiles on primaries and secondaries: 182 adding, 89 multiplying, 4 none, so D6 is right for 66 %. (3) The opposite default, "projectile means multiplying", is worse: 350 of 539. The spec's choice is therefore correct, but a projectile that rests on D6 alone is wrong about one time in three and the UI must say so.
- Proposed correction: keep D6, add rules R2, R3 and R6 of section 4, record the evidence level.
- Confidence: high for hitscan; medium for the projectile share (weapon-level Testing entries were spread over attacks by my rule, and 04's rows were taken as truth).
- Verification: confirmed (2026-12-28): rebuilt from the module, the 04 rows and the Testing page with an own script: 216 attacks, 96 right in behaviour, 54 right in both; 539 tested attacks, 433 right; Hit-Scan 247 of 248; gun projectiles 182 / 89 / 4. Note that the set holds only one atmospheric archgun (Corvas); with all of them it is 565 attacks and 445 right (79 %).

### AUD-CO-12 D3 and D5 overlap, and D5 has no data predicate
- Severity: minor
- Kind: ambiguity
- Spec location: 04 §2.5 (D3, D5)
- Spec says: D3 (radial child of a projectile: `none`) comes before D5 (embedded cloud: `adding` on the embedded target); "first matching default".
- Evidence: the clouds are `ShotType = AoE` children of projectiles in the data (Pox, Coda Pox, Torid "Poison Cloud", Mutalist Cernos "Toxin Cloud"), so D3 always wins and D5 never fires. Coda Pox "Poison Cloud" gets `none` while Pox "Poison Cloud" (row 130) is `adding` at 2.5. The predicate `EffectDuration present ∧ ShotType = AoE ∧ parent is Projectile` selects Mutalist Cernos, Torid, Pox, Coda Pox and the two Ferrox "Attraction Field"s (`none`, CO page) among the guns, and also the melee "Corrosive Pool" of Caustacyst and Coda Caustacyst, which gets no CO (weapon pages).
- Proposed correction: put D5 before D3 with that predicate; `co_ref = parent`; Ferrox fields stay `none` by row. Zakti "Gas Cloud" has no `EffectDuration` and stays D3 (unknown). Keep D2 ahead of the moved D5.
- Confidence: medium.
- Verification: corrected (2026-12-28): ran the predicate over all modules: it also matches the two Corrosive Pools, so it must be limited to guns or stay behind D2.

### AUD-CO-13 Primary Compression: some rows are now "Bugged"; the behaviour can be derived from data
- Severity: major
- Kind: outdated
- Spec location: 04 §3.1 details (lines 809-816), 01 Table 4.8-A Primary Compression row (line 369)
- Spec says: Trumna and Trumna Prime "Adds"; the page's table is imported by hand.
- Evidence: `W:Primary_Compression` table today: Trumna and Trumna Prime primary and alt-fire "0% | Bugged ... recent hotfixes have left it bugged" (edits 2836597 and 2836731, 2026-12-21); the same for Bubonico, Coda Bubonico alt-fire and Shedu. Rule check by script: every "Additive" row (Ambassador, Battacor alt, Braton and Burston Incarnon, Ferrox ×2, Opticor ×2, Mausolon ×2) is the AoE child of a **Hit-Scan** attack; every "Multiplicative" row with a resolvable parent is the child of a **Projectile** (72 weapon-rows, no counterexample; 9 more have no `ShotType` or no AoE entry in the data).
- Proposed correction: Trumna family, Bubonico family alt-fire and Shedu: no damage bonus and no radius change, but the ammo efficiency stays ("Ammo Efficiency is always granted based on radius lost, regardless of how the damage bonus functions"). Default for attacks the table does not list: AoE child of Hit-Scan → additive (A); of Projectile → multiplicative (G_F); beams (HELD), cluster bomblets and lingering clouds or fields → none (Torid's cloud multiplies by its row). There is **no** rule for thrown spearguns: Afentis and Ferrox throws do not work, Javlok and Scourge throws are "100 % Multiplicative". Listed exceptions to the projectile default: Enkaus alt-fire and the atmospheric Larkspurs ("Doesn't Work"), Vectis Incarnon (4 %).
- Confidence: high for the current table; the "Bugged" rows may be hotfixed at any time, so this needs a toggle (TG-4).
- Verification: corrected (2026-12-28): parsed today's table and joined it to the module: 72 multiplicative weapon-rows with only Projectile parents, all additive rows with Hit-Scan parents, no counterexample, 9 multiplicative rows without a usable parent. The bug notes and both edits are as cited. Removed the wrong "thrown spearguns → none" and added the ammo efficiency. Overlaps AUD-WB-13 (which also cites Update 45: "Fixed Primary Compression not applying when equipped on Archguns"): one ticket.

### AUD-CO-14 The spec's list of untested weapons is out of date
- Severity: minor
- Kind: outdated
- Spec location: 04 §2.5 after the table, OQ-409; `F:wiki-additive-vs-multiplicative-edge-cases` §1.9
- Spec says: "Kuva primaries, most Tenet and Coda weapons" untested.
- Evidence: the Testing page was rewritten on 2026-12-22/23 and now has a behaviour column for about 645 weapon entries. Kuva Bramma, Chakkhurr, Drakgoon, Tonkor, Zarr and others are tested. Primary and secondary **projectile** attacks still without a tested entry (26, computed; Corecracker is settled by its new catalogue rows): Artemis Bow (Concentrated Arrow Uncharged Shot, Concentrated Arrow Charged Shot); Artemis Bow Prime (Base Uncharged Shot, Base Charged Shot, Concentrated Arrow Uncharged Shot, Concentrated Arrow Charged Shot); Kuva Ogris (Rocket Impact); Lizzie (Viral Wave, Magnetic Wave, Cold Wave, Corrosive Wave); Tenet Quanta (Cube (direct hit)); Vondar (Primary, Alternate Fire); Aksondol (Normal Attack); Coda Pox (Spore Impact); Coda Tysis (Normal Attack); Corecracker (Normal Attack, Alt-Fire); EFV-8 Mars (Alt-Fire); Grimoire (Normal Attack, Active Attack); Kompressa Prime (Normal Attack); Riot-848 (Normal Attack); Scyotid (Auto); Thermian RPG (Projectile Impact).
- Proposed correction: import the Testing page as an evidence source (`tested` flag per weapon) and replace OQ-409's list with this one.
- Confidence: high.
- Verification: confirmed (2026-12-28): recomputed the 26 attacks: identical list. Kuva Ogris and Kuva Quartakk are on the page without a tested mark. The quoted spec sentence is in EC-04-29 and OQ-409, not directly after the §2.5 table.

### AUD-CO-15 Wiki pages contradict each other on some catalogued attacks
- Severity: major
- Kind: contradiction
- Spec location: 04 §2.14 rows 1, 68-69, 99, 102-104, 156, 169, 180-181
- Evidence:

| Weapon | Spec (CO page) | Other wiki statement |
|---|---|---|
| Scourge, Scourge Prime | the **spear throw** multiplies (rows 68, 69); primary fire D6 `adding` | both weapon pages: "multiplicative to base damage sources on direct hits from **primary fire**"; Testing page "Multiplicative" for the weapon |
| Zenistar disc | row 169, adding, ratio 10.4 | `W:Zenistar` L60: "Condition Overload does not affect the disc's damage output" |
| Ballistica and Rakta Ballistica Incarnon | D6 `adding` (no row) | not a real conflict: row 99 has Ballistica Prime's Incarnon as multiplying, the CO page edit that added it (2787759) says "ballistica incarnon is multico", and the Testing page lacks an Incarnon remark for **all three**, Prime included, so its silence proves nothing. R2 gives `multiplying` |
| Mausolon radials | rows 180, 181 adding | Testing page: Mausolon "Multiplicative" |
| Castanas, Sancti Castanas | rows 102-104 `none` | Testing page: both "Additive" |
| Acceltra Prime | D6, ratio 1 | Acceltra row 1: 26/35 = 0.743; Prime not measured |
| Innodem projectile | row 156, adding, ratio 2.0 | `W:Innodem`: CO bonus "is **sometimes** doubled for projectiles", with the formula "((Condition Overload bonus + Location multiplier * Stance multiplier * (1 + Pressure Point bonus)) * (1 + Elemental damage bonus)) * Base damage" |

- Proposed correction: rows stay, marked `disputed` (evidence level "conflict", section 5). Scourge first: the primary fire is the attack people build for (70 damage, Serration, C = 1.6: 297.5 adding against 482.3 multiplying). The evidence there is evenly split: the CO page lists only the throw and says unlisted attacks are additive, and the inspiration flags only "Spear Throw Impact"; the two weapon pages carry the same sentence naming primary fire; the Testing entry is per weapon and fits both readings. The Innodem formula also puts the location multiplier on the damage term but **not** on the CO term, which is counter-evidence to OQ-001 ("body part multiplies the CO term") for that projectile.
- Confidence: low on which source is right; high that they conflict.
- Verification: corrected (2026-12-28): all pages in the table read and quoted correctly (Innodem: §Bugs L155-157; the formula there is said to hold for direct hits as well). Ballistica is not a contradiction (row rewritten); the inspiration's Scourge record was fetched and added. Which side is right for Scourge, Zenistar, Castanas, Mausolon and Innodem is unverifiable from the sources (tests 3, 7 and 11). Zenistar's disc also ignores the combo multiplier: AUD-ML-32.

### AUD-CO-16 Importing today's page needs mapping changes
- Severity: minor
- Kind: outdated
- Spec location: 04 §2.14 resolution rule; docs/data pipeline
- Evidence: 181 of today's non-melee page rows (after expanding families) now join directly on `AttackName` and agree with the spec. The remainder still needs a hand map: Mutalist Cernos clouds, Glaxion Vandal AoE, Vadarya lightning, Zenith disk, Azima bullets, Castanas "Normal Attack", Sonicor "Projectile Wave", Arbucep, Corvas (Atmosphere), Corecracker "Alt-Fire Direct Hit" (data "Alt-Fire"), Noctua Wordwarden, Exalted Umbra Blade waves, Vulcax. Scyotid's row is now called "Semi", which exists in the data, so row 140 no longer needs `no_data_attack`.
- Proposed correction: key the importer on column titles, match by name first, and keep the hand map for the list above only.
- Confidence: high.
- Verification: not checked (2026-12-28): minor; only the Scyotid part was looked up ("Semi" exists in the data, as an AoE attack of 40, while the page row says Projectile, 320; `none` either way).

### AUD-CO-17 The inspiration no longer uses a static status count everywhere
- Severity: minor
- Kind: outdated
- Spec location: 00 §5.2 D-056 (line 969), D-057; 04 §13
- Spec says: the inspiration's n is static, the number of damage types of the attack.
- Evidence: JS(v5.07) L15013 calls `getCountDifferentStatusesFromTimeline(I[H])` (L15546) in the per-hit simulation: n = the number of status types live on the target at that hit. The arsenal numbers (`reCalcWithTypeBase` L13188, `reCalcWithNonCritBase` L13028) still use the static `getCountDifferentStatuses` (L15541).
- Proposed correction: update D-056; oracle tests of simulated DPS must not assume the static count.
- Confidence: high.
- Verification: confirmed (2026-12-28): L15013, L15541, L15546 read. The static count also remains in the simulation for the flat crit chance per status (L14622), and the live count applies only while conditions are on.

### AUD-CO-18 "Cull the Weak" is a member of the family and is not mentioned
- Severity: minor
- Kind: gap
- Spec location: 04 §2.1
- Evidence: `Module_Mods_data.lua` "Cull the Weak", Type Claws: "+60% Melee Damage per Status Type affecting the target / Non-Critical hits deal +240% damage"; `W:Cull_the_Weak` links it to the CO mechanic page.
- Proposed correction: companion claws are not in 00 §1.2 ("companion robotic weapons" are), so add one line to 04 §2.1 "excluded: beast claws, out of scope", so that nobody re-reports it.
- Confidence: high.
- Verification: confirmed (2026-12-28): module entry (Type Claws, 5 ranks, introduced 37) and page read; no hit in docs/mechanics.

### AUD-CO-19 Burston Incarnon "Fatal Affliction" is missing from the CO family, and two perks have unlisted conditions (added by verifier)
- Severity: major
- Kind: gap
- Spec location: 04 §2.1 source table (lines 172-175)
- Spec says: "Angstrum / Despair / Zylok / Soma Incarnon 'Fatal Affliction'" 0.40·n; Dual Toxocyst 0.33·n and Latron 0.30·n without a condition.
- Evidence: `W:Burston_Incarnon_Genesis` L104-107, Evolution IV "Fatal Affliction": "+40% Direct Damage per Status Type affecting the target"; `W:Duality` L76 also names "Burston incarnon's Fatal Affliction" as a CO effect. The CO page's source list omits Burston, which is how the spec lost it. A grep for "per status type" over the cached Genesis pages finds eight weapons, the spec has the other seven. `W:Dual_Toxocyst_Incarnon_Genesis` L58: the bonus "has an unlisted requirement of 'With Energy Max ≥ 200.'"; `W:Latron_Incarnon_Genesis` L67-72: "With Sprint Speed 1.2 or Higher", but "Despite the description, the effect only requires 1.1 or higher sprint speed".
- Proposed correction: add Burston and Burston Prime, Evo 4, 0.40·n; add the energy and sprint speed conditions to the two perks. Already covered by AUD-WB-05: one ticket.
- Confidence: high.
- Verification: added by the verifier (2026-12-28) from the pages named above.

## 3. Per-weapon and per-attack exceptions

3.1 lists what the rules cannot find. "Spec" = already in 04 §2.14 (row number). Detection codes R1-R7 are defined in section 4.

| Weapon / attack | Behaviour | Source | Detectable from data? | In the spec today? | Verdict |
|---|---|---|---|---|---|
| Vadarya Prime "Normal Attack" | adding 1.0 | AUD-CO-02 | R4 (Hit-Scan) | wrong (row 82) | confirmed |
| Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon | multiplying | AUD-CO-03 | R2 (`Family` + `AttackName`) | no | confirmed |
| Daikyu "Charged Shot" | adding 0.5 | AUD-CO-03 | R2 (Daikyu Prime row 32) | no | confirmed |
| Onos "Normal Attack" | multiplying | AUD-CO-03 | no | no | confirmed |
| 14 attacks of "(Atmosphere)" archguns | as the plain record | AUD-CO-04 | name suffix | no | confirmed; twin needs the same `ShotType` |
| Tenet Detron pellets j ≥ 10 | Detron attack record, B_co 26 | AUD-CO-05 | no | wrong (row 114) | corrected: status chance 9 % (AUD-CO-05) |
| Tenet Agendus "Energy Disk" | multiplying 0.2, no combo, universal only | AUD-CO-01 | no | partly wrong (165-166) | confirmed |
| Braton, Burston, Zylok families, Incarnon radial | adding, own base, 1.0 | AUD-CO-06 | R5 plus "Incarnon" in the name | wrong ratio (11, 14, 148) | confirmed; spec text is self-contradictory |
| Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles | multiplying, universal only | AUD-CO-07 | no | no (bucket wrong) | confirmed; Hate's behaviour is not stated |
| Corecracker "Alt-Fire" | multiplying | AUD-CO-09 | no | no | confirmed |
| Vondar "Alternate Fire", Grimoire "Active Attack", Artemis Bow "Concentrated Arrow ..." | none | AUD-CO-09 | no | no | confirmed |
| Coda Pox "Poison Cloud" | adding, parent base | AUD-CO-12 | R5a | no (gets `none`) | confirmed (inferred from Pox, untested) |
| Miter "Charged Shot" | adding 0.4 | row 51 | R3 gives 0.2: data has 100 / 500, the page's reference is 200 (partial charge) | yes | confirmed |
| Ballistica Prime "Charged Shot" | adding 0.5 | row 98 | R3 gives 40/76 = 0.526 (page 38/76) | yes | confirmed |
| Burston, Burston Prime "Fatal Affliction" (Evo 4) | C +0.40·n | AUD-CO-19 | no | no | added by verifier |

3.2 Full output of the D-rule check against the 216 catalogued attacks. The number in brackets is the 04 §2.14 row.
Verification (2026-12-28): the totals (120 behaviour mismatches, 96 right, 54 right with ratio) were reproduced with an independent
script; the single lines were not compared one by one.

**Behaviour mismatches (120).**

- **D6 says `adding`, catalogue says `multiplying`** (110): Aeolak: Normal Attack [2]; Aeolak: Alt-Fire [3]; Alternox: Normal Attack [4]; Alternox Prime: Normal Attack [5]; Arca Plasmor: Normal Attack [7]; Tenet Arca Plasmor: Normal Attack [8]; Basmu: Auto [9]; Battacor: Normal Attack [10]; Bubonico: Auto [12]; Bubonico: Burst [13]; Buzlok: Normal Attack [15]; Buzlok: Beacon [16]; Catchmoon (Primary): Normal Attack [17]; Cedo Prime: Alt-Fire Glaive [18]; Cedo: Alt-Fire Glaive [18]; Coda Bassocyst: Normal Attack [21]; Coda Hema: Normal Attack [23]; Mutalist Cernos: Uncharged Shot [25]; Cinta: Quick Shot [29]; Cinta: Charged Shot [30]; Cinta: Perfect Shot [31]; Dread: Incarnon Form Charged Shot [36]; Exergis: Normal Attack [39]; Felarx: Normal Attack [40]; Felarx: Incarnon Form [41]; Fulmin: Semi-Auto Mode [44]; Harpak: Harpoon [46]; Hema: Normal Attack [47]; Javlok: Projectile Impact [48]; Latron Prime: Incarnon Form [49]; Latron: Incarnon Form [49]; Miter: Incarnon Form [52]; Nataruk: Charged Shot [53]; Nataruk: Perfect Shot [54]; Nunchasa: Alt-Fire [55]; Paracyst: Infested Harpoon [58]; Paracyst: Infested Harpoon Contact [58]; Paris Prime: Incarnon Form Charged Shot [62]; Paris: Incarnon Form Charged Shot [62]; Quellor: Alt-Fire [67]; Scourge: Spear Throw Impact [68]; Scourge Prime: Spear Throw [69]; Shedu: Normal Attack [70]; Sporelacer (Primary): Normal Attack [71]; Stahlta: Auto [72]; Stahlta: Alt-Fire [73]; Steflos Prime: Normal Attack [74]; Steflos: Normal Attack [74]; Tenet Envoy: Grenade Impact [75]; Tombfinger (Primary): Normal Attack [77]; Torid: Grenade Impact [78]; Trumna: Grenade Impact [81]; Akarius Prime: Rocket Impact [89]; Aegrit: Direct Hit [92]; Angstrum: Incarnon Form [93]; Prisma Angstrum: Incarnon Form [93]; Ballistica Prime: Incarnon Form [99]; Catabolyst: Partial Reload Impact [105]; Catabolyst: Reload From Empty Impact [106]; Catchmoon (Secondary): Normal Attack [107]; Cyanex: Projectile Impact [110]; Cyanex: Burst Mode [111]; Epitaph: Charged Shot [117]; Epitaph: Uncharged Direct Hit [118]; Kunai: Incarnon Form [123]; Mk1-Kunai: Incarnon Form [124]; Tenet Plinx: Alt-Fire [129]; Seer: Normal Attack [131]; Kuva Seer: Projectile Impact [132]; Sepulcrum: Primary-Fire [133]; Sepulcrum: Lock-On Mode [134]; Tenet Diplos: Lock-on Mode [142]; Tenet Spirex: Slug Impact [143]; Tombfinger (Secondary): Normal Attack [144]; Zakti Prime: Normal Attack [147]; Zakti: Dart Impact [147]; Zymos: Homing Spore Contact [150]; Corufell: Charged Projectile [152]; Nepheri: Fireballs [157]; Syam: First Shockwave [163]; Syam: Second Shockwave [164]; Tenet Agendus: Energy Disk (ratio 0.2) [166]; Tenet Grigori: Energy Disk [167]; Verdilac: Energy Wave [168]; Arbucep: 1st Attack [170]; Arbucep: 2nd Attack [170]; Arbucep: 3rd Attack [170]; Arbucep: 4th Attack [170]; Arbucep: 5th Attack [170]; Arbucep: 6th Attack [170]; Kuva Ayanga: Grenade Impact [171]; Corvas Prime: Uncharged Shot [173]; Corvas Prime: Charged Shot [174]; Grattler: Projectile Impact [176]; Larkspur Prime: Alt-Fire Projectile Impact [177]; Mandonel: Horizontal Spread [178]; Velocitus: Uncharged Shot [182]; Velocitus: Charged Shot [183]; Burst Laser Prime: Normal Attack [190]; Burst Laser: Normal Attack [190]; Prisma Burst Laser: Normal Attack [190]; Cryotra: Direct Hit [191]; Helstrum: Normal Attack [192]; Prime Laser Rifle: Normal Attack [193]; Laser Rifle: Normal Attack [194]; Multron: Projectile Impact [195]; Vulklok: Normal Attack [198]; Shwaak Prism: Normal Attack [199]; Phahd Scaffold: Direct Hit [200]; Shraksun Scaffold: Direct Hit [201].
- **D6 says `adding`, catalogue says `none`** (5): Coda Bassocyst: Alt-Fire [22]; Vadarya Prime: Normal Attack [82]; Castanas: Mid-Flight Detonation [102]; Sancti Castanas: Mid-Flight Detonation [103]; Sonicor: Projectile Impact [135].
- **D3 says `none`, catalogue says `adding`** (2): Mutalist Cernos: Toxin Cloud (ratio 41) [28]; Pox: Poison Cloud (ratio 2.5) [130].
- **D5a says `adding`, catalogue says `multiplying`** (2): Phantasma: Cluster Bombs Impact [63]; Phantasma Prime: Cluster Bombs Impact [64].
- **D3 says `none`, catalogue says `multiplying`** (1): Torid: Poison Cloud [79].

Row 82 (Vadarya Prime) is a spec error, not a rule error.

**Behaviour right, ratio wrong (42).** On rows 11 and 14 the D-rule value (1) is the correct one (AUD-CO-06).

| Row | Weapon: attack | D-rule ratio | Catalogue ratio | R3 charge rule (section 4) |
|---|---|---|---|---|
| 1 | Acceltra: Rocket Impact | 1 | 0.7429 | does not fire |
| 11 | Braton: Incarnon Form AoE | 1 | 0.9459 | does not fire |
| 11 | Braton Prime: Incarnon Form AoE | 1 | 0.9459 | does not fire |
| 11 | Braton Vandal: Incarnon Form AoE | 1 | 0.9459 | does not fire |
| 11 | Mk1-Braton: Incarnon Form AoE | 1 | 0.9459 | does not fire |
| 14 | Burston: Incarnon Form Radial Attack | 1 | 0.2364 | does not fire |
| 14 | Burston Prime: Incarnon Form Radial Attack | 1 | 0.2364 | does not fire |
| 19 | Cernos: Charged Shot | 1 | 0.5 | right (0.5) |
| 20 | Cernos Prime: Charged Horizontal/Vertical Shot | 1 | 0.5 | right (0.5) |
| 24 | Rakta Cernos: Charged Shot | 1 | 0.5 | right (0.5) |
| 26 | Mutalist Cernos: Charged Shot | 1 | 0.5 | right (0.5) |
| 32 | Daikyu Prime: Charged Shot | 1 | 0.5 | right (0.5) |
| 33 | Drakgoon: Charged Shot | 1 | 0.5714 | right (0.5714) |
| 34 | Kuva Drakgoon: Charged Shot | 1 | 0.5 | right (0.5) |
| 35 | Dread: Charged Shot | 1 | 0.5 | right (0.5) |
| 37 | Evensong: Charged Shot | 1 | 0.65 | right (0.65) |
| 50 | Lanka: Charged Shot | 1 | 0.381 | right (0.381) |
| 51 | Miter: Charged Shot | 1 | 0.4 | wrong (0.2) |
| 59 | Paris: Charged Shot | 1 | 0.5 | right (0.5) |
| 60 | Paris Prime: Charged Shot | 1 | 0.5 | right (0.5) |
| 61 | Mk1-Paris: Charged Shot | 1 | 0.5 | right (0.5) |
| 97 | Ballistica: Charged Shot | 1 | 0.25 | right (0.25) |
| 98 | Ballistica Prime: Charged Shot | 1 | 0.5 | wrong (0.5263) |
| 100 | Rakta Ballistica: Charged Shot | 1 | 0.25 | right (0.25) |
| 136 | Sporelacer (Secondary): Normal Attack | 1 | 0.6298 | does not fire |
| 137 | Sporelacer (Secondary): Bomblet Impact | 1 | 6.333 | does not fire |
| 148 | Zylok: Incarnon Form Radial Attack | 0.6667 | 0.9021 | does not fire |
| 148 | Zylok Prime: Incarnon Form Radial Attack | 0.7143 | 0.9021 | does not fire |
| 151 | Argo & Vel: Heavy Attack Glaive | 1 | 0.3333 | does not fire |
| 154 | Edun: Polearm Throw | 1 | 0.25 | does not fire |
| 156 | Innodem: Dagger Projectile | 1 | 2 | does not fire |
| 158 | Arum Spinosa: First Heavy Attack - Toxic Spines | 1 | 0.2 | does not fire |
| 159 | Arum Spinosa: Second Heavy Attack - Toxic Spines | 1 | 0.1029 | does not fire |
| 160 | Quassus Prime: First Heavy Attack - Ethereal Daggers | 1 | 0.4 | does not fire |
| 161 | Quassus Prime: Second Heavy Attack - Ethereal Daggers | 1 | 0.2 | does not fire |
| 162 | Stropha: Ranged Attack | 1 | 0.25 | does not fire |
| 169 | Zenistar: Disc Impact | 1 | 10.4 | does not fire |
| 184 | Noctua: Normal Attack | 1 | 0.8 | does not fire |
| 185 | Noctua: Active Attack | 1 | 0.9091 | does not fire |
| 187 | Artemis Bow: Base Charged Shot | 1 | 0.3125 | does not fire |
| 187 | Artemis Bow: Base Uncharged Shot | 1 | 0.3125 | does not fire |
| 197 | Vulcax: Impact | 1 | 2 | does not fire |

## 4. Detection patterns

Method for the accuracy figures: "truth" for an attack = its 04 row; without a row, the Testing page's entry for the weapon,
assigned to attacks as follows: "Additive" → adding 1; "Multiplicative" on a weapon without any row → its projectiles
multiply; "... Multiplicative on Incarnon" → the Incarnon projectile multiplies; "only applies to uncharged" → 0.5 on the
attack named "Charged ...". Set = 539 Hit-Scan and Projectile attacks of tested primaries, secondaries, kitguns, robotic weapons,
and amps, plus Corvas (Atmosphere) by its row 172 (corrected in verification: the other atmospheric archguns are not in the set, nor are
the plain archgun records).

Apply in this order; the first match wins. Verification changed the order: slams and other melee radials (first part of R5b) must be
tested before R5 and R5a, see the verdicts below the table.

| # | Predicate over module fields | Result | Covers | Wrong where |
|---|---|---|---|---|
| R1 | (weapon, `AttackName`) has a catalogue row, after stripping " (Atmosphere)" (only if `ShotType` is equal in both records) and kitgun grip names | the row | 216 attacks + atmospheric twins | rows flagged in section 2 |
| R2 | same non-empty `Family`, same `AttackName` **and same `ShotType`** as a catalogued or tested attack; ratio recomputed for this variant where R3 or R5 applies, otherwise copied together with `co_ref`, the fixed base and `co_omit` (Quassus, Artemis Bow Prime) | that attack's behaviour | 12 confirmed today, plus every future Prime, Coda, Kuva or Wraith variant | 225 of 228 tested same-family pairs agree. Exceptions: Sporelacer primary / secondary, and Ballistica Incarnon (2 pairs, which disagree only because the truth rule above reads the Testing page's silence as `adding`; AUD-CO-15). `Family` is empty on 9 guns (Lizzie, Neutralizer, Nunchasa, Vondar, Aksondol, Glory, Noctua, Sagek Prime, Thermian RPG): never match on an empty family. Names differ inside some families (Zakti "Dart Impact" / Zakti Prime "Normal Attack"; Scourge "Spear Throw Impact" / "Spear Throw"; Seer / Kuva Seer) |
| R3 | `ShotType = Projectile`, name contains "Charged" but not "Uncharged" or "Partially", and a sibling projectile of the same form (both or neither "Incarnon") is named "Uncharged ...", "Partially Charged ...", "Quick Shot", "Burst Shot" or "Normal Shot" | `adding`, ρ_co = sibling damage / own damage | reproduces 15 of 17 catalogued charge ratios, including the odd ones: Evensong 0.65, Lanka 0.381, Drakgoon 0.571, Ballistica 0.25 | ratio: Miter, Ballistica Prime. Behaviour: Cinta, Nataruk, Epitaph, Epitaph Prime, Corvas Prime, Velocitus multiply (all by R1 or R2). Do **not** use a flat 0.5 for every bow: Kuva Bramma, Lenz, Prisma Lenz and Proboscis Cernos are tested plain additive and have no uncharged sibling |
| R4 | `ShotType = Hit-Scan` | `adding`, 1.0 | 299 attacks | 247 of 248 tested attacks right; the one exception is AUD-CO-02, so none known |
| R5 | `ShotType = AoE`, not a slam, parent (06 E-6.23) is Hit-Scan | `adding` on the direct target; ρ_co = parent / own; Incarnon radials: own base, 1.0 | 16 catalogued, 8 uncatalogued (Battacor alt, Opticor ×2 Quick Shot, Trumna Prime, Onos charge, Mausolon (Atmosphere) ×2, Vulcax) | Vulcax AoE is `none` by row 197's note; Zylok shows the parent ratio is not universal |
| R5a | gun attack, `ShotType = AoE`, `EffectDuration` present, parent is Projectile | embedded cloud: `adding`, parent base (Torid and the uncharged Mutalist cloud multiply by row) | Coda Pox beyond the rows | Ferrox, Tenet Ferrox "Attraction Field" are `none` |
| R5b | any other AoE, `ShotType = DoT`, slams | `none` | 144 AoE children, 551 melee slams and explosions | none known |
| R6 | companion weapon (`Slot = Robotic`) and `Projectile` | `multiplying`, low confidence | Deconstructor, Deconstructor Prime (6 attacks) | 9 of 10 tested robotic projectiles multiply; Stinger does not |
| R7 | everything else, mostly gun projectiles | `adding` 1.0, **guess** | 26 primary and secondary attacks today (AUD-CO-14) | wrong about 1 in 3 (89 multiplying + 4 none of 275 tested) |

Accuracy on the 539-attack set:

| Rule set | Behaviour right | Behaviour and ratio right |
|---|---|---|
| spec D2-D6 | 433 (80 %) | 407 (76 %) |
| D2-D6 + R3 | 433 | 422 (78 %) |
| R2 (leave one out: each attack predicted only from its relatives), then R3, then D-rules | 480 (89 %) | 465 (86 %) |
| "every projectile multiplies" | 350 (65 %) | 348 (65 %) |

(The R2 figure copies the relative's ratio; recomputing it per variant, as proposed, fixes Drakgoon, Zarr and Ballistica.)

**Verdicts on the rules (2026-12-28, own script over the same modules).**

| Rule | Verdict | What was seen |
|---|---|---|
| R1 | corrected | 216 attacks reproduced; 7 archguns change `ShotType` between the two records, so the suffix may be stripped only when it is equal (Corvas) |
| R2 | corrected | without the `ShotType` condition Corvas (Atmosphere), Hit-Scan `adding`, and Corvas Prime (Atmosphere), Projectile `multiplying`, would copy from each other. Pairs with atmospheric archguns included: 223 of 228 agree, 223 of 226 with the condition. "Never copy the ratio" was wrong for Quassus (0.4 / 0.2) and Artemis Bow Prime (fixed 75) |
| R3 | confirmed | 15 of 17. It also fires on Artemis Bow and Staticor with ratio 1 (harmless) and on plain Corvas with 0.5 (R2 comes first) |
| R4 | confirmed | 247 of 248, exception as stated |
| R5 | corrected | 16 catalogued and 8 uncatalogued attacks confirmed, but the predicate also matches 8 slam attacks of Redeemer, Redeemer Prime, Sarpa and Vastilok, whose first attack is Hit-Scan; slams must be excluded first |
| R5a | corrected | also matches "Corrosive Pool" of both Caustacysts, which gets no CO; limited to guns |
| R5b | confirmed for slams, projectile explosions and DoT attacks by the CO page's lists; the counts 144 and 551 were not checked | |
| R6 | confirmed | 9 of 10; the Testing page also calls both Deconstructors "Likely Multiplicative" |
| R7 | confirmed | 89 + 4 of 275; the 26 untested attacks reproduced |

The accuracy table reproduces: 433, 433, 480 and (counting child projectiles as the spec does) 350 of 539.

I looked for a predicate that separates multiplying from adding gun projectiles (release version, `Class`, charge time, has an
AoE child, Incarnon form) and **found none**. The best single hints are newer weapons (updates 24-33) and `Class = Pistol`,
both close to even odds. The wiki explains why: the cause is a hidden internal record, `impact:LotusWeaponImpactBehavior`
against `projectileType.AttackData` (CO page /Trivia, "Why Projectile Weapons Deviate", marked speculation), and no public
data module carries it. So a table per attack is necessary; rules only extend it.

**How the inspiration matches weapons (question 4).**

- Global option `is_MultiplicativeBasePerStatus` (JS(v5.07) L7876, checkbox `optMultiplicativeBasePerStatus`, link key `o.md`; label: "Property "damage per status" calculated as multiplicative (~Condition Overload)"). It is one switch for the whole weapon.
- Per-attack boolean `isCoMult`, stored in the weapon record served by `/getWeapon.php`, not in the bundle (the bundle holds it only for unique melee combos: Nepheri "Fireballs", Syam shockwaves, `uniqueMeleeCombos`). Test: `attack.isCoMult || is_MultiplicativeBasePerStatus` → `(1 + cold + n·x)·(1 + A)·sharpshot`, else `n·x + cold + (1 + A)·sharpshot` (`reCalcWithTypeBase` L13188, `reCalcWithNonCritBase` L13028, per-hit code L15018).
- `shot_type = AoE` or a name containing "slam" → no CO at all. There is **no ratio field**: no 0.5 for bows, no parent base, no hitscan-explosion CO. So on charged bows it overstates CO, and on Trumna or Opticor radials it gives none.
- There is **no pattern or rule**: the flag is a hand-kept list keyed by weapon and attack. In 15 sampled records the flag agreed with the wiki on 13 weapons, including variants our spec misses; it is absent on Mk1-Paris Incarnon and Tenet Agendus, and (verifier's sample of 12) on Trumna Prime "Grenade Impact" and Ballistica Incarnon; on Scourge only the throw has it. Vadarya Prime's shots are not excluded there.
- Primary Compression has the same design: per-attack `primaryCompression: {stacking: "multiplicative" | "none", reduceRadius: false}` or `false` = no effect; **absent = additive** (`getPrimaryCompression` L12571). Verified; `"none"` still gives the ammo efficiency and the radius change, `false` gives nothing.

**What the owner's two terms mean (question 3).**

- *"Multiplicative primary CO"*: not an item. "GunCO" / "Gun CO" is the community name for Galvanized Aptitude, Savvy and Shot (`W:Galvanized_Aptitude` §Trivia; CO page §Community Terminology), and "multico" in edit summaries means an attack on which it is a separate multiplier. That is behaviour `multiplying` here and the inspiration's checkbox above.
- *"Primary Compression"*: found by exact name. It is a primary arcane introduced in 43.0 (`Module_Arcane_data.lua` L2103, `/Lotus/Upgrades/CosmeticEnhancers/Utility/ConvergeRadialAttackOnAim`): "On aim: x0.2 explosion radius, +100% damage and +5.5% ammo efficiency for every 1m radius lost." `W:Primary_Compression`: "On projectile weapons, the damage bonus is multiplicative to other damage bonus sources". The inspiration has it too (L6867). It is the only item by that name; the other hits for "compress" are the unrelated mod Shell Compression, a damage-type name "Decompress" and text-compression code. It is the same kind of problem as CO, additive or multiplicative per attack, and unlike CO its additive or multiplicative side follows a clean data rule (AUD-CO-13); whether it works at all needs the table.

## 5. Toggle candidates

**TG-1 CO behaviour, per attack** (replaces the global T-04; T-04 stays as a link-import alias that sets every `adding`
attack to `multiplying` 1.0).

- States: `auto` (default) / `adding` / `multiplying` / `none`. Optional advanced field: ratio ρ_co, default from data, or 1.0 when the user forces a behaviour on an attack whose automatic behaviour differs.
- Scope: weapon + attack, stored with the build. The UI groups attacks and offers "apply to all attacks of this weapon". A single per-weapon switch is not enough: Cedo, Trumna, Kunai, Basmu, Battacor and Harpak each mix behaviours.
- `none` must be selectable, and overridable: Vondar and Grimoire rest on informal notes.
- Show the toggle only when a CO source is equipped (C > 0 possible); otherwise it does nothing.
- Next to it show the hit value under both behaviours ("adding 4,250 / multiplying 6,890"), so a user can settle it with one in-game hit.

**Automatic default: first source that answers, with an evidence level the UI shows.**

| Order | Source | Level | UI |
|---|---|---|---|
| 1 | user override | user | "set by you" |
| 2 | catalogue row, no other page disagrees | measured | no mark |
| 3 | catalogue row contradicted elsewhere (AUD-CO-15) | conflict | warning, both sources named |
| 4 | weapon-page note or Testing page entry, no row | reported | light mark |
| 5 | R4 (hitscan), R5b (explosions, slams) | rule, reliable | no mark |
| 6 | R2 (variant of a measured weapon), R3, R5, R5a | rule, likely | "inferred from <weapon>" |
| 7 | R6, R7 (projectile without any evidence) | guess | warning: "unknown; about 1 in 3 such attacks multiply" |

Engine contract: `co_behavior`, `co_ratio`, `co_ref`, `co_omit` as today, plus `co_source` (enum above) and `co_evidence`
(source text), replacing the boolean `co_tested`. The optimizer uses the effective behaviour; for level 7 it can report
whether the best build changes under the other behaviour.

Other candidates:

- **TG-2 disputed rows:** no separate toggle; TG-1 with level "conflict". Defaults: Zenistar disc as the row; Ballistica and Rakta Incarnon `multiplying` by R2 (changed in verification, level "inferred", not "conflict"); Scourge primary is open for the manager: the evidence is evenly split (AUD-CO-15), so neither default is better supported and test 3 should come first.
- **TG-3 Tenet Detron extra pellets use Detron stats:** bug switch, per weapon, default on (current game behaviour); off if DE fixes it.
- **TG-4 Primary Compression, per attack:** `auto` / `additive` / `multiplicative` / `none`, default from the page's table, then the parent rule of AUD-CO-13. Needed because three weapon families (Trumna, Bubonico, Shedu) are listed as "Bugged" since the 2026-12-21 edits and may be fixed.
- **TG-5 status count (T-05):** keep global. Raise the natural maximum to 20; the manual range 1..50 already covers it.
- **Not a toggle:** Galvanized stack count. It is condition state (T-02 and its per-effect overrides), already designed.

## 6. Open questions for in-game testing

Common setup: Simulacrum, unarmored target of neutral type, no weak-point hit, read the non-critical number. "2 statuses" =
two different statuses applied beforehand by another source.

| # | Test | Expected per hypothesis |
|---|---|---|
| 1 | Tenet Agendus heavy disk within 10 m, Condition Overload only, 2 statuses (C = 1.6), no valence counted, at 1x and at 12x combo | 1x: 3,801.6 either way. 12x: CO without combo 35,481.6; with combo 45,619.2. Add Primed Pressure Point: unchanged if `universal_only`, 2.65 times higher otherwise |
| 2 | Vadarya Prime body shot, Serration + Galvanized Aptitude at 2 stacks, 2 statuses | 1,700 (adding); 1,060 (none) |
| 3 | Scourge **primary fire** direct hit (70), same mods | adding 297.5; multiplying 482.3. Repeat for the spear throw (150): 637.5 / 1,033.5 |
| 4 | Tenet Detron primary, one multishot mod, Galvanized Shot at 3 stacks, 2 statuses (C = 2.4), no damage mod, valence counted out (also note the crit colour: extra pellets should crit at 4 %) | innate pellets 88.4; extra pellets 102.4; spec today 66.6 for pellets 2 and up |
| 5 | Zylok Prime Incarnon radial on the directly hit target, Galvanized Shot 3 stacks, 2 statuses, an Evolution II perk without flat, or subtract it | own base: 700 + 1,680 = 2,380; parent base: 1,900; spec row 2,215.5 |
| 6 | Okina Incarnon "Spectral Dagger" (140), Primed Pressure Point + Condition Overload, 2 statuses | 364 (page); 595 (spec) |
| 7 | Zenistar disc contact (75), Condition Overload, 2 statuses | none 75; row 169: 1,323 |
| 8 | Ballistica Incarnon (640), Hornet Strike (2.2), Galvanized Shot 3 stacks, 2 statuses | adding 3,584; multiplying 6,963.2 |
| 9 | Vondar "Alternate Fire" (240 per data) and Grimoire "Active Attack" (350 per data, 280 per its page), Galvanized mod on and off, 2 statuses; Grimoire "Normal Attack" (100) as control | no change = `none`; the control should rise (its page: "works at the expected value") |
| 10 | Any R7 weapon (Kuva Ogris rocket impact, Coda Tysis, Riot-848 ...): Serration or Hornet Strike + Galvanized mod, 2 statuses | rifle, C = 1.6: 4.25 times base = adding, 6.89 times = multiplying; pistol, C = 2.4: 5.6 / 10.88 |
| 11 | OQ-001 on an adding weapon: head hit and body hit, with and without CO | CO part scales with the head multiplier, or does not (Innodem formula) |
| 12 | Acceltra Prime rocket impact (44), Galvanized Aptitude 2 stacks, 2 statuses, no damage mod | ratio 1: 114.4; ratio 0.743: 96.3 |

Not determinable from public sources: why a given projectile multiplies; whether Tenet Detron's extra pellets get the
progenitor bonus; Hate's CO behaviour; whether stance ratios r_in hold after U35.5.

## 7. Checked and found correct

- E-11's two forms (adding, multiplying) and the list of multipliers the adding form omits: identical on the CO page today; `W:Duality` gives a new worked example, 90 + 30·1.8 = 144, that matches the adding form.
- All 201 rows of the 2026-11-23 catalogue are unchanged in behaviour, values and ratio; the spec's rows agree with them except as listed in section 2.
- All 202 rows resolve to existing module attacks or carry `no_data_attack`.
- The stance table (63 rows) is unchanged since the import.
- Kunai Swift Conclusion +2.00 (catalogue note "+200% (3x) bonus vs <50% hp") against the source list's "+100%": the spec's choice is right.
- Galvanized Aptitude/Savvy 0.40 with 2 stacks and 20 s, Galvanized Shot 0.40 with 3 stacks and 14 s, Condition Overload 0.80, Secondary Shiver 0.45 per Cold stack: match the data modules and mod pages.
- Sequential pellets ("Multishot instances are treated as 'sequential' hits") and "not applied on the hit that procs": still stated on all three Galvanized pages.
- D2 (slams get no CO): `W:Condition_Overload` still says "does not apply to Slams, Heavy Slams"; the CO page's new wording "on every non-directly hit target" describes slam direct hits, which no longer exist ("Slam Direct Hits are no more", U35.5 notes on `W:Melee`).
- D6 as the fallback: better than "projectiles multiply" on tested data (section 4).
- D4 ratios for Ambassador, Ferrox, Tenet Ferrox, Opticor, Opticor Vandal, Trumna, Mausolon ×2: parent / own reproduces the page's values from module data. D5a does the same for Kulstar, Zarr, Kuva Zarr.
- Artemis Bow fixed 75 per arrow and Noctua fixed bases: unchanged.
- CO in the DoT seed on melee: still stated ("including proc damage like Slash").
- Verification of this section (2026-12-28): re-checked the Duality example (90 + 30·1.8 = 144, `W:Duality` L78), the unchanged rows and stance table, the resolution of all rows, the Kunai value, the slam statement (`W:Condition_Overload` L30, `W:Melee` L2113), D4 ratios and D6 against "projectiles multiply". The other lines were not re-checked.

## 8. Refuted during verification

No finding was refuted as a whole. These single claims inside findings were wrong; they are corrected above and listed here so that nobody raises them again.

- **Tenet Detron's extra pellets use Detron's status chance of 12.86 %** (AUD-CO-05). The page says the status chance gets slightly worse than Tenet's 10 %; edit 2796820 gives 9 % (0.90 / 10).
- **Tenet Agendus needs `co_omit = {combo, stance}`** (AUD-CO-01). The heavy factor 5 is inside the data value and already removed by the ratio 0.2; only the combo multiplier is omitted.
- **Ceramic Dagger's CO factor needs an exclusion of the Evolution flat** (AUD-CO-07). The +100 / +120 flats never reach the spectral daggers, so there is nothing to exclude; the +80 does reach them.
- **Grimoire's primary projectile is uncertain** (AUD-CO-09). The page says it "works at the expected value".
- **Vitrica Prime's explosion has no data attack** (AUD-CO-09). It is "Glass Explosion", already `none` by D2.
- **Primary Compression never works on thrown spearguns** (AUD-CO-13). Javlok and Scourge throws are listed as 100 % multiplicative.
- **The wiki contradicts itself on Ballistica and Rakta Ballistica Incarnon** (AUD-CO-15). The Testing page has no Incarnon remark for Ballistica Prime either, whose Incarnon form is catalogued as multiplying.
- **The old catalogue had 199 rows** (section 1). It had 201, as 04 §2.14 says.
