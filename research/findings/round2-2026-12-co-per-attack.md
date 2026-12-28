Status: cross-checked (2026-12-28, one verifier pass)

# Condition Overload on guns: one row per attack, with evidence

"CO" is the family of bonuses "+X% damage per status type on the target". On guns it is Galvanized Aptitude (rifles, bows, launchers), Galvanized Savvy (shotguns), Galvanized Shot (secondaries), Secondary Shiver and some Incarnon perks. **Additive** means it is summed with Serration-type mods: `base × (1 + Serration + CO)`. **Multiplicative** means it is a separate factor: `base × (1 + Serration) × (1 + CO)`. With Serration, two Galvanized stacks and two statuses, multiplicative is 1.62 times additive.

**Short answer to the owner's objection.**

- CO applies to direct projectile hits: in 207 of the 213 tested projectile attacks it does something. That part of the claim holds.
  - Verification: corrected (2026-12-28): was 219 of 225. Twelve uncharged bow and charge-weapon shots were counted as tested although the checklist entry only names the damage value the charged shot uses. Of the six exceptions, Castanas and Sancti Castanas are disputed (the checklist ticks them as "Additive").
- It does not add to explosions of projectiles: all 17 tested ones (on 11 weapons; Arbucep alone gives 6) get nothing, and the developers say so. That part holds too. The exceptions are clouds (Torid, Pox, Mutalist Cernos) and explosions of hitscan shots, which count on the enemy that was hit directly.
  - Verification: corrected (2026-12-28): was 18. Scyotid's alternate fire is a thrown snare with its own trigger, not an explosion (AC-72). Quote of the U30.9 note checked.
- "Every projectile multiplies" is not what the sources say, but the sources are weaker than they look. For **secondaries**, published numbers contradict it (Kunai, Despair, Pox, Kulstar, Detron and others add). For **primaries**, today's wiki has damage numbers for only two ordinary direct hits that add (Acceltra and Zhuge Prime) against 52 direct hits that multiply. Boltor, Attica, Supra, Tetra, Penta, Phenmor, Nagantaka and the rest are "additive" only through a tick in a checklist whose word "Additive" one editor filled in for the whole primary table in one edit on 2026-12-22 (Supra Vandal's own page also says so).
  - Verification: confirmed (2026-12-28): 52 and 2 recounted from the catalogue with an own parser; the edit is revision 2837066 (190 of the 196 primary entries got a word). Added: that column was wrong when it was filled in for Hema ("Additive" until revision 2837098, 37 minutes later, against its own page and the catalogue) and for the normal forms of Latron, Dread and Paris.
- **Acceltra:** from 2023-07-29 to 2025-05-22 the wiki itself listed two kinds of rocket, one multiplying and one adding. Today it lists one, adding with 74 % of the rocket's damage. Stahlta multiplies in both fire modes; three wiki pages agree, of which at most two are independent (weapon page note of 2023-05-25 and catalogue of 2023-07-29; the checklist was filled in later by an editor of the catalogue).
  - Verification: confirmed, with that limit (2026-12-28): both Acceltra states read in the diff of revision 2682162; Stahlta read in all three places.

## 1. Scope and method

**Read.** All under `research/external/cache/`:

- `Condition_Overload_(Mechanic).wiki` (revision 2838812, 2026-12-27): prose, attack catalogue, patch history. Called "CO page" and, for its tables, "catalogue" below.
- `Condition_Overload_(Mechanic)__Testing.wiki` (revision 2838568, 2026-12-27): the checklist. `__Trivia.wiki`: why projectiles deviate.
- The complete edit histories of both pages (210 and 43 revisions, fetched with contents through the wiki API today) and the talk page. Saved as wiki cache files: revisions 2594349, 2611450 and 2717940 of the CO page, 2776749 and 2837066 of the checklist, and the talk page.
- The pages of all guns, searched for Galvanized Aptitude, Savvy and Shot, "GunCO", "Condition Overload" and Secondary Shiver. 66 gun and Incarnon pages say something about how the bonus behaves (the verifier's own search finds 72, among them five Incarnon pages the first version did not use). The edit histories of twelve of these pages.
- `Module_Weapons_data_{primary,secondary,archwing,modular}.lua` (fetched today): 412 guns, 861 attacks.
- Spec 04 §2, 06 E-6.23 (which attack is the child of which), 10 §3, the register, and `audit-2026-12-co-family.md`.

**How the table was built.** A script (section 9) lists every attack from the modules, attaches every statement it finds, and keeps the strongest. Evidence levels:

| Code | Kind | Meaning |
|---|---|---|
| T1 | tested | a row of today's catalogue. Primaries, secondaries and exalted weapons have damage numbers; arch-gun rows have only a percentage |
| T2 | tested | a catalogue row with damage numbers that was deleted on 2025-12-26 only because it was "normal" (edit 2718500, "remove normal-adding wepon-attacks"); read from revision 2717940 |
| T3 | tested | a result per attack without numbers: the copy of the testers' spreadsheet in revision 2611450 (2024-03-24, "Works" or "Multiplicative"), or an edit comment that reports the result |
| T4 | tested | a ticked checklist entry whose wording names this attack or mode. An entry that says the bonus "only applies to uncharged (base) damage" does **not** count for the uncharged shot: Mutalist Cernos has the same wording and its uncharged shot multiplies |
| T5 | tested | a ticked checklist entry for the whole weapon, when only one attack can be meant. **Weakest level: a tick and one word, see section 4** |
| S1 | stated | the weapon's own page, or a named example on the CO page |
| S2 | stated | a general statement of the CO page (codes G1 to G5) |
| A | assumed | a ticked entry for a whole weapon with several possible attacks, an entry marked "Likely", the state of a sibling record, or the page's default (G4) |

"Works" in T3 is read as additive at 100 %: 48 attacks of that list also have numbers in the catalogue, and all 48 agree with this reading.

An attack "can be meant" by a checklist entry unless it is an explosion or cloud of a projectile, because the CO page excludes those. As instructed, a whole-weapon entry on a weapon with several candidate attacks was **not** spread: those rows are "assumed" and quote the entry. This is why common hitscan guns with an Incarnon form (Braton Prime, Lex) show "assumed" on their normal attack.

General statements used as sources:

- **G1** CO page, "Attacks That Don't Apply CO": "Projectile Explosion Radius". Supported by the developers' U30.9 note quoted there: "This mod never worked on AoE".
- **G2** CO page, "Attacks That Apply CO": "Hitscan Explosion, only on directly-hit target".
- **G3** CO page, same list: "Embedded Cloud, only on directly-embedded target. - (e.g., Pox)".
- **G4** CO page, §Primaries and §Secondaries: "Anything not listed should be assumed to be Additive with +100% bonus". This is a default, not evidence.
- **G5** CO page, "Attacks That Should Work With CO But Don't": "Ferrox family embedded Alt-Fire".

Source abbreviations in the table: `CAT L<n>` = catalogue row at line n of the cached CO page, with "attack damage -> CO damage at +100 % (ratio)"; `OLD-CAT` = T2; `SHEET` = T3; `checklist L<n>` = entry at line n of the cached checklist, "tested" when it has the tick; `PAGE <name> L<n>` = the weapon's page.

**Not covered.** No in-game test was possible. The four spreadsheets could not be opened (section 5). The two videos linked on the CO page were not watched. Melee, amps, companions and Railjack are outside the topic. The table says whether and how CO applies, not the Primary Compression, Longbow Sharpshot or falloff rules that interact with it (04 §3.1).

**"open"** in the result column (8 projectile attacks): the checklist calls the weapon "Multiplicative", the catalogue or the weapon page names only another of its attacks, and the page default says additive. Nothing says which holds.

**Kind** comes from the data module. "beam" is a Hit-Scan attack with trigger Held. 17 attacks without `ShotType` were assigned by hand or by name and are marked. The parent of an explosion follows 06 E-6.23.

## 2. The table

867 rows: 861 attacks of the modules and 6 attacks that the wiki measures but the module lacks (Glaxion Vandal beam area, Vadarya Prime lightning, Zenith disk, Azima turret, Noctua's Wordwarden, Embolist with Vile Discharge). Evidence: 386 tested, 177 stated, 304 assumed. A percentage in "CO result" is the CO damage relative to the attack's own base damage; no percentage means 100 % or not stated. "100% or 53%" is the wiki's notation for without and with the Incarnon flat damage perk.

### 2.1 Primaries (with exalted primaries and primary kitguns)

467 rows.

| Weapon | Attack | Kind | CO result | Evidence | Source | Note |
|---|---|---|---|---|---|---|
| Acceltra | Rocket Impact | projectile | additive, 74.3% | tested T1 | CAT L211 "Rocket Impact": Adding, 35 -> 26 (74.3%) | DISPUTED by history: until 2025-05-22 the page listed a "Red Rocket" (28 -> 28, multiplying) and a "Blue Rocket" (35 -> 28, adding); test T-A; also checklist L8 tested "Additive" |
| Acceltra | Rocket Explosion | explosion of Rocket Impact (projectile) | none | stated S2 | G1 |  |
| Acceltra Prime | Rocket Impact | projectile | additive | tested T5 | checklist L10 tested "Additive" | ratio unknown: 74.3% if it behaves like Acceltra; test T-A |
| Acceltra Prime | Rocket Explosion | explosion of Rocket Impact (projectile) | none | stated S2 | G1 |  |
| Aeolak | Normal Attack | projectile | multiplicative | tested T1 | CAT L213 "Normal Attack": Multiplying, 60 -> 60 (100%) | also PAGE Aeolak L37 "Galvanized Aptitude is multiplicative to base damage sources on direct shots."; also checklist L12 tested "Multiplicative", whole-weapon entry |
| Aeolak | Alt-Fire | projectile | multiplicative | tested T1 | CAT L215 "Alt-Fire": Multiplying, 97 -> 97 (100%) | also PAGE Aeolak L37 "Galvanized Aptitude is multiplicative to base damage sources on direct shots."; also checklist L12 tested "Multiplicative", whole-weapon entry |
| Aeolak | Alt-Fire Explosion | explosion of Alt-Fire (projectile) | none | stated S2 | G1 |  |
| Afentis | Semi | projectile | additive | assumed A | checklist L14 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Afentis | Radial Attack | explosion of Semi (projectile) | none | stated S2 | G1 |  |
| Afentis | Spear Throw | projectile | additive | assumed A | checklist L14 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Afentis Prime | Semi | projectile | additive | assumed A | checklist L16 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Afentis Prime | Radial Attack | explosion of Semi (projectile) | none | stated S2 | G1 |  |
| Afentis Prime | Spear Throw | projectile | additive | assumed A | checklist L16 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Alternox | Normal Attack | projectile | multiplicative | tested T1 | CAT L217 "Normal Attack": Multiplying, 62 -> 62 (100%) | also PAGE Alternox L41 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from primary fire."; also checklist L18 tested "Multiplicative", whole-weapon entry |
| Alternox | Alt-Fire Contact | projectile | **open**: additive by the page default (G4), multiplicative by the checklist entry | assumed A | checklist L18 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks | was "additive" (corrected by verifier): the catalogue or weapon page names another attack as the multiplicative one, which does not say what this one does |
| Alternox | Alt-Fire Damage over Time | lingering damage of Alt-Fire Contact (no ShotType in data) | none | assumed A | lingering damage, no entry |  |
| Alternox | Alt-Fire Explosion | explosion of Alt-Fire Contact (projectile) | none | stated S2 | G1 |  |
| Alternox Prime | Normal Attack | projectile | multiplicative | tested T1 | CAT L219 "Normal Attack": Multiplying, 75 -> 75 (100%) | also PAGE Alternox_Prime L42 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from primary fire."; also checklist L20 tested "Multiplicative", whole-weapon entry |
| Alternox Prime | Alt-Fire Contact | projectile | **open**: additive by the page default (G4), multiplicative by the checklist entry | assumed A | checklist L20 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks | was "additive" (corrected by verifier): the catalogue or weapon page names another attack as the multiplicative one, which does not say what this one does |
| Alternox Prime | Alt-Fire Damage over Time | lingering damage of Alt-Fire Contact (no ShotType in data) | none | assumed A | lingering damage, no entry |  |
| Alternox Prime | Alt-Fire Explosion | explosion of Alt-Fire Contact (projectile) | none | stated S2 | G1 |  |
| Ambassador | Auto | hit-scan | additive | assumed A | checklist L22 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Ambassador | Charge | hit-scan | additive | assumed A | checklist L22 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Ambassador | Charged AoE | explosion of Charge (hit-scan) | additive, 75% | tested T1 | CAT L221 "Charged AoE": Adding, 800 -> 600 (75%) | also checklist L22 tested "Additive", whole-weapon entry |
| Amprex | Normal Attack | beam | additive | tested T5 | checklist L24 tested "Additive" |  |
| Arca Plasmor | Normal Attack | projectile | multiplicative | tested T1 | CAT L223 "Normal Attack": Multiplying, 600 -> 600 (100%) | also checklist L26 tested "Multiplicative"; also PAGE Arca_Plasmor L46 "Galvanized Savvy is multiplicative to base damage sources on direct hits." |
| Argonak | Semi-Auto Mode | hit-scan | additive | assumed A | checklist L28 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Argonak | Full Auto Mode | hit-scan | additive | assumed A | checklist L28 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Artemis Bow | Base Uncharged Shot | projectile | additive, 31.25% | tested T1 | CAT L782 "Base Uncharged Shot": Adding, 1680 -> 525 (31.25%) | also checklist L1246 tested "Additive", whole-weapon entry |
| Artemis Bow | Base Charged Shot | projectile | additive, 31.25% | tested T1 | CAT L784 "Base Charged Shot": Adding, 1680 -> 525 (31.25%) | also checklist L1246 tested "Additive", whole-weapon entry |
| Artemis Bow | Concentrated Arrow Uncharged Shot | projectile | none | tested T4 | checklist, Modding: Concentrated Arrow tested "No Effect"; CAT Artemis Bow note "Does not work while Concentrated Arrow is equipped" | also checklist L1246 tested "Additive", whole-weapon entry |
| Artemis Bow | Concentrated Arrow Uncharged Headshot Explosion | explosion of Concentrated Arrow Uncharged Shot (projectile) | none | stated S2 | G1 |  |
| Artemis Bow | Concentrated Arrow Charged Shot | projectile | none | tested T4 | checklist, Modding: Concentrated Arrow tested "No Effect"; CAT Artemis Bow note "Does not work while Concentrated Arrow is equipped" | also checklist L1246 tested "Additive", whole-weapon entry |
| Artemis Bow | Concentrated Arrow Charged Headshot Explosion | explosion of Concentrated Arrow Charged Shot (projectile) | none | stated S2 | G1 |  |
| Artemis Bow Prime | Base Uncharged Shot | projectile | additive | assumed A | checklist L1246 tested "Additive"; whole-weapon entry, 4 candidate attacks |  |
| Artemis Bow Prime | Base Charged Shot | projectile | additive | assumed A | checklist L1246 tested "Additive"; whole-weapon entry, 4 candidate attacks |  |
| Artemis Bow Prime | Concentrated Arrow Uncharged Shot | projectile | none | assumed A | checklist, Modding: Concentrated Arrow tested "No Effect"; CAT Artemis Bow note "Does not work while Concentrated Arrow is equipped" | also checklist L1246 tested "Additive", whole-weapon entry |
| Artemis Bow Prime | Concentrated Arrow Uncharged Headshot Explosion | explosion of Concentrated Arrow Uncharged Shot (projectile) | none | stated S2 | G1 |  |
| Artemis Bow Prime | Concentrated Arrow Charged Shot | projectile | none | assumed A | checklist, Modding: Concentrated Arrow tested "No Effect"; CAT Artemis Bow note "Does not work while Concentrated Arrow is equipped" | also checklist L1246 tested "Additive", whole-weapon entry |
| Artemis Bow Prime | Concentrated Arrow Charged Headshot Explosion | explosion of Concentrated Arrow Charged Shot (projectile) | none | stated S2 | G1 |  |
| Astilla | Slug Impact | projectile | additive | tested T5 | checklist L30 tested "Additive" |  |
| Astilla | Glass Explosion | explosion of Slug Impact (projectile) | none | stated S2 | G1 |  |
| Astilla Prime | Slug Impact | projectile | additive | tested T5 | checklist L32 tested "Additive" |  |
| Astilla Prime | Glass Explosion | explosion of Slug Impact (projectile) | none | stated S2 | G1 |  |
| Attica | Normal Attack | projectile | additive | tested T5 | checklist L34 tested "Additive" |  |
| AX-52 | Normal Attack | hit-scan | additive | tested T5 | checklist L36 tested "Additive" |  |
| Basmu | Auto | projectile | multiplicative | tested T1 | CAT L227 "Auto": Multiplying, 39 -> 39 (100%) | also checklist L38 tested "Multiplicative, but Additive on Alt-Fire" (wording names this mode); also PAGE Basmu L72 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from primary fire." |
| Basmu | Radial Attack | explosion of Auto (projectile) | none | stated S2 | G1 |  |
| Basmu | Held | beam | additive | tested T4 | checklist L38 tested "Multiplicative, but Additive on Alt-Fire" (wording names this mode) |  |
| Battacor | Normal Attack | projectile | multiplicative | tested T1 | CAT L229 "Normal Attack": Multiplying, 66 -> 66 (100%) | also checklist L40 tested "Multiplicative, but Additive on Alt-Fire" (wording names this mode); also PAGE Battacor L45 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from primary fire." |
| Battacor | Secondary Fire | hit-scan | additive | tested T4 | checklist L40 tested "Multiplicative, but Additive on Alt-Fire" (wording names this mode) |  |
| Battacor | Secondary Fire AoE | explosion of Secondary Fire (hit-scan) | additive, direct target only; 100% if it uses the parent base (computed) | stated S2 | G2 | also checklist L40 tested "Multiplicative, but Additive on Alt-Fire", whole-weapon entry |
| Baza | Normal Attack | hit-scan | additive | tested T5 | checklist L42 tested "Additive" |  |
| Baza Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L44 tested "Additive" |  |
| Boar | Normal Attack | hit-scan | additive | assumed A | checklist L46 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Boar | Incarnon Form | beam | additive | assumed A | checklist L46 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Boar Prime | Normal Attack | hit-scan | additive | assumed A | checklist L48 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Boar Prime | Incarnon Form | beam | additive | assumed A | checklist L48 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Boltor | Normal Attack | projectile | additive | assumed A | checklist L50 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Boltor | Incarnon Form | projectile | additive | assumed A | checklist L50 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Boltor Prime | Normal Attack | projectile | additive | assumed A | checklist L52 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Boltor Prime | Incarnon Form | projectile | additive | assumed A | checklist L52 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Braton | Normal Attack | hit-scan | additive | stated S1 | CO page, Application Behaviors #3: "Braton's Normal Attack" | also checklist L54 tested "Additive", whole-weapon entry |
| Braton | Incarnon Form | hit-scan | additive | stated S1 | CO page, Application Behaviors #3: "Braton's Incarnon Mode" | also checklist L54 tested "Additive", whole-weapon entry; PAGE Braton_Incarnon_Genesis L141: the bonus "doesn't apply to the base damage bonuses from either Evolution II perk" (added by verifier) |
| Braton | Incarnon Form AoE | explosion of Incarnon Form (hit-scan) | additive, 95% | tested T1 | CAT L231 "Incarnon Form AoE": Adding, 74 -> 70 (95%) | row values are of another variant or contain a perk (data: 50); also checklist L54 tested "Additive", whole-weapon entry |
| Braton Prime | Normal Attack | hit-scan | additive | assumed A | checklist L56 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Braton Prime | Incarnon Form | hit-scan | additive | assumed A | checklist L56 tested "Additive"; whole-weapon entry, 3 candidate attacks | PAGE Braton_Incarnon_Genesis L141: the bonus "doesn't apply to the base damage bonuses from either Evolution II perk" (added by verifier) |
| Braton Prime | Incarnon Form AoE | explosion of Incarnon Form (hit-scan) | additive, 95% | tested T1 | CAT L231 "Incarnon Form AoE": Adding, 74 -> 70 (95%) | row values are of another variant or contain a perk (data: 70); also checklist L56 tested "Additive", whole-weapon entry |
| Braton Vandal | Normal Attack | hit-scan | additive | assumed A | checklist L58 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Braton Vandal | Incarnon Form | hit-scan | additive | assumed A | checklist L58 tested "Additive"; whole-weapon entry, 3 candidate attacks | PAGE Braton_Incarnon_Genesis L141: the bonus "doesn't apply to the base damage bonuses from either Evolution II perk" (added by verifier) |
| Braton Vandal | Incarnon Form AoE | explosion of Incarnon Form (hit-scan) | additive, 95% | tested T1 | CAT L231 "Incarnon Form AoE": Adding, 74 -> 70 (95%) | row values are of another variant or contain a perk (data: 65); also checklist L58 tested "Additive", whole-weapon entry |
| Bubonico | Auto | projectile | multiplicative | tested T1 | CAT L233 "Auto": Multiplying, 287 -> 287 (100%) | also PAGE Bubonico L59 "Galvanized Savvy is multiplicative to base damage sources on direct hits."; also checklist L60 tested "Multiplicative", whole-weapon entry |
| Bubonico | Burst | projectile | multiplicative | tested T1 | CAT L235 "Burst": Multiplying, 9 -> 9 (100%) | also PAGE Bubonico L59 "Galvanized Savvy is multiplicative to base damage sources on direct hits."; also checklist L60 tested "Multiplicative", whole-weapon entry |
| Bubonico | Radial Attack | explosion of Burst (projectile) | none | stated S2 | G1 |  |
| Burston | Normal Attack | hit-scan | additive | assumed A | checklist L62 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Burston | Incarnon Form | hit-scan | additive | assumed A | checklist L62 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Burston | Incarnon Form Radial Attack | explosion of Incarnon Form (hit-scan) | additive, 24% | tested T1 | CAT L237 "Incarnon Form Radial Attack": Adding, 55 -> 13 (24%) | row values are of another variant or contain a perk (data: 3); also checklist L62 tested "Additive", whole-weapon entry |
| Burston Prime | Normal Attack | hit-scan | additive | assumed A | checklist L64 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Burston Prime | Incarnon Form | hit-scan | additive | assumed A | checklist L64 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Burston Prime | Incarnon Form Radial Attack | explosion of Incarnon Form (hit-scan) | additive, 24% | tested T1 | CAT L237 "Incarnon Form Radial Attack": Adding, 55 -> 13 (24%) | row values are of another variant or contain a perk (data: 13); also checklist L64 tested "Additive", whole-weapon entry |
| Buzlok | Normal Attack | projectile | multiplicative | tested T1 | CAT L239 "Normal Attack": Multiplying, 60 -> 60 (100%) | also checklist L66 tested "Multiplicative", whole-weapon entry |
| Buzlok | Beacon | projectile | multiplicative | tested T1 | CAT L241 "Beacon": Multiplying, 3 -> 3 (100%) | also checklist L66 tested "Multiplicative", whole-weapon entry |
| Carmine Penta | Grenade Impact | projectile | additive | tested T5 | checklist L68 tested "Additive" |  |
| Carmine Penta | Grenade Detonation | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Catchmoon (Primary) | Normal Attack | projectile | multiplicative | tested T1 | CAT L243 "Normal Attack": Multiplying, 216 -> 216 (100%) | also checklist L1213 tested "Multiplicative"; also PAGE Catchmoon L59 "Galvanized Savvy and Galvanized Shot are multiplicative to base damage sources on direct hits." |
| Cedo | Normal Attack | hit-scan | additive | stated S1 | PAGE Cedo L11 "On the Primary Fire, this bonus is additive to all base damage bonuses, such as Point Blank and Galvanized Savvy." | also checklist L70 tested "Multiplicative", whole-weapon entry |
| Cedo | Alt-Fire Glaive | projectile | multiplicative | tested T1 | CAT L245 "Alt-Fire Glaive": Multiplying, 20 -> 20 (100%) | also PAGE Cedo L99 "Galvanized Savvy and the innate 60% effect are multiplicative to base damage sources on direct hits from alt-fire."; also checklist L70 tested "Multiplicative", whole-weapon entry |
| Cedo | Glaive Radial Attack | explosion of Alt-Fire Glaive (projectile) | none | stated S2 | G1 |  |
| Cedo Prime | Normal Attack | hit-scan | additive | stated S1 | PAGE Cedo_Prime L9 "On the Primary Fire, this bonus is additive to all base damage bonuses, such as Point Blank and Galvanized Savvy." | also checklist L72 tested "Multiplicative", whole-weapon entry |
| Cedo Prime | Alt-Fire Glaive | projectile | multiplicative | tested T1 | CAT L245 "Alt-Fire Glaive": Multiplying, 20 -> 20 (100%) | also PAGE Cedo_Prime L68 "Galvanized Savvy and the innate 60% effect are multiplicative to base damage sources on direct hits from alt-fire."; also checklist L72 tested "Multiplicative", whole-weapon entry |
| Cedo Prime | Glaive Radial Attack | explosion of Alt-Fire Glaive (projectile) | none | stated S2 | G1 |  |
| Cernos | Uncharged Shot | projectile | additive | assumed A | checklist L74 tested "Additive, but bonus only applies to uncharged (base) damage" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Cernos | Charged Shot | projectile | additive, 50% | tested T1 | CAT L247 "Charged Shot": Adding, 380 -> 190 (50%) | also checklist L74 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Cernos Prime | Uncharged Horizontal/Vertical Shot | projectile | additive | assumed A | checklist L76 tested "Additive, but bonus only applies to uncharged (base) damage" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Cernos Prime | Charged Horizontal/Vertical Shot | projectile | additive, 50% | tested T1 | CAT L249 "Charged Horizontal/Vertical Shot": Adding, 552 -> 276 (50%) | also checklist L76 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Cinta | Quick Shot | projectile | multiplicative | tested T1 | CAT L267 "Quick Shot": Multiplying, 450 -> 450 (100%) | also PAGE Cinta L22 "Galvanized Aptitude is multiplicative to base damage sources on uncharged, perfect and charged shots."; also checklist L78 tested "Multiplicative", whole-weapon entry |
| Cinta | Charged Shot | projectile | multiplicative | tested T1 | CAT L269 "Charged Shot": Multiplying, 800 -> 800 (100%) | also PAGE Cinta L22 "Galvanized Aptitude is multiplicative to base damage sources on uncharged, perfect and charged shots."; also checklist L78 tested "Multiplicative", whole-weapon entry |
| Cinta | Perfect Shot | projectile | multiplicative | tested T1 | CAT L271 "Perfect Shot": Multiplying, 600 -> 600 (100%) | also PAGE Cinta L22 "Galvanized Aptitude is multiplicative to base damage sources on uncharged, perfect and charged shots."; also checklist L78 tested "Multiplicative", whole-weapon entry |
| Coda Bassocyst | Normal Attack | projectile | multiplicative | tested T1 | CAT L251 "Normal Attack": Multiplying, 808 -> 808 (100%) | also checklist L80 tested "Multiplicative, but No Affect on Alt-Fire" (wording names this mode); also PAGE Coda_Bassocyst L51 "Galvanized Savvy is multiplicative to base damage sources on direct hit, and does not affect the damage of the alt-fire." |
| Coda Bassocyst | Alt-Fire | projectile | none | tested T1 | CAT L253 "Alt-Fire": N/A, 303 -> 0 (0%) | also checklist L80 tested "Multiplicative, but No Affect on Alt-Fire" (wording names this mode); also PAGE Coda_Bassocyst L51 "Galvanized Savvy is multiplicative to base damage sources on direct hit, and does not affect the damage of the alt-fire." |
| Coda Bubonico | Auto | projectile | multiplicative | stated S1 | PAGE Coda_Bubonico L68 "Galvanized Savvy is multiplicative to base damage sources on direct hits." | also checklist L82 tested "Multiplicative", whole-weapon entry |
| Coda Bubonico | Burst | projectile | multiplicative | stated S1 | PAGE Coda_Bubonico L68 "Galvanized Savvy is multiplicative to base damage sources on direct hits." | also checklist L82 tested "Multiplicative", whole-weapon entry |
| Coda Bubonico | Radial Attack | explosion of Burst (projectile) | none | stated S2 | G1 |  |
| Coda Hema | Normal Attack | projectile | multiplicative | tested T1 | CAT L255 "Normal Attack": Multiplying, 52 -> 52 (100%) | also checklist L84 tested "Multiplicative"; also PAGE Coda_Hema L42 "Galvanized Aptitude is multiplicative to base damage sources on direct hits." |
| Coda Sporothrix | Normal Attack | projectile | additive | tested T5 | checklist L86 tested "Additive" |  |
| Coda Sporothrix | AoE | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Coda Synapse | Normal Attack | beam | additive | tested T5 | checklist L88 tested "Additive" |  |
| Convectrix | Normal Attack | beam | additive | assumed A | checklist L90 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Convectrix | Alt-Fire | beam | additive | assumed A | checklist L90 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Corinth | Buckshot | hit-scan | additive | assumed A | checklist L92 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Corinth | Air Burst Projectile | projectile | additive | assumed A | checklist L92 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Corinth | Air Burst Explosion | explosion of Air Burst Projectile (projectile) | none | stated S2 | G1 |  |
| Corinth Prime | Buckshot | hit-scan | additive | assumed A | checklist L94 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Corinth Prime | Air Burst Projectile | projectile | additive | assumed A | checklist L94 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Corinth Prime | Air Burst Explosion | explosion of Air Burst Projectile (projectile) | none | stated S2 | G1 |  |
| Daikyu | Charged Shot | projectile | additive, uncharged base, value not given | tested T4 | checklist L96 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) | ratio DISPUTED: checklist says uncharged base (50% on Daikyu Prime), weapon page says it acts like Serration (100%); test T-5; also PAGE Daikyu L42 "The Daikyu reportedly does not benefit from multiplicative gun CO from Galvanized Aptitude. Instead, it acts the same as damage mods like Serration, Heavy Caliber, or gun" |
| Daikyu Prime | Quick Shot | projectile | additive | assumed A | checklist L98 tested "Additive, but bonus only applies to uncharged (base) damage" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Daikyu Prime | Charged Shot | projectile | additive, 50% | tested T1 | CAT L273 "Charged Shot": Adding, 750 -> 375 (50%) | also checklist L98 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Dera | Normal Attack | projectile | additive | assumed A | checklist L100 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Dera | Incarnon Form | hit-scan | additive | assumed A | checklist L100 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Dera Vandal | Normal Attack | projectile | additive | assumed A | checklist L102 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Dera Vandal | Incarnon Form | hit-scan | additive | assumed A | checklist L102 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Dex Sybaris | Normal Attack | hit-scan | additive | assumed A | checklist L104 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Dex Sybaris | Incarnon Form | hit-scan | additive | assumed A | checklist L104 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Drakgoon | Uncharged Shot | projectile | additive | assumed A | checklist L106 tested "Additive, but bonus only applies to uncharged (base) damage" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Drakgoon | Charged Shot | projectile | additive, 57% | tested T1 | CAT L275 "Charged Shot": Adding, 700 -> 400 (57%) | also checklist L106 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Dread | Uncharged Shot | projectile | additive | assumed A | checklist L108 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Dread | Charged Shot | projectile | additive, 50% | tested T1 | CAT L279 "Charged Shot": Adding, 336 -> 168 (50%) | also checklist L108 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode) |
| Dread | Incarnon Form Charged Shot | projectile | multiplicative | tested T1 | CAT L281 "Incarnon Form Charged Shot": Multiplying, 400 -> 400 (100%) | also checklist L108 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode) |
| EFV-5 Jupiter | Auto | hit-scan | additive | assumed A | checklist L110 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| EFV-5 Jupiter | Buckshot | hit-scan | additive | assumed A | checklist L110 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Enkaus | Primary | beam | additive | assumed A | checklist L112 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Enkaus | Alt-Fire | projectile | additive | assumed A | checklist L112 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Enkaus | Alt-Fire Radial Attack | explosion of Alt-Fire (projectile) | none | stated S2 | G1 |  |
| Evensong | Quick Shot | projectile | additive | tested T3 | CO page edit 2688884 (2025-07-11): "Removed Evensong Uncharged Attack due to Expected behavior" | also checklist L114 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode); DISPUTED by history: listed 325 -> 650, "Multiplying", from 2025-07-05 (2688544) to 2025-07-11, then changed to "Adding" and dropped the same day by another editor (2688883, 2688884) (added by verifier) |
| Evensong | Charged Shot | projectile | additive, 65% | tested T1 | CAT L283 "Charged Shot": Adding, 500 -> 325 (65%) | also checklist L114 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Evensong | Charged Radial Attack | explosion of Charged Shot (projectile) | none | tested T1 | CAT L285 "Charged Radial Attack": N/A, 150 -> 0 (0%) |  |
| Exergis | Normal Attack | projectile | multiplicative | tested T1 | CAT L287 "Normal Attack": Multiplying, 1620 -> 1620 (100%) | also checklist L116 tested "Multiplicative"; also PAGE Exergis L30 "Galvanized Savvy is multiplicative to base damage sources on direct hits." |
| Felarx | Normal Attack | projectile | multiplicative | tested T1 | CAT L289 "Normal Attack": Multiplying, 760 -> 760 (100%) | also PAGE Felarx L166 "In both regular and Incarnon form, Galvanized Savvy is multiplicative with base damage bonuses."; also checklist L118 tested "Multiplicative", whole-weapon entry |
| Felarx | Incarnon Form | projectile | multiplicative | tested T1 | CAT L291 "Incarnon Form": Multiplying, 600 -> 600 (100%) | also PAGE Felarx L166 "In both regular and Incarnon form, Galvanized Savvy is multiplicative with base damage bonuses."; also checklist L118 tested "Multiplicative", whole-weapon entry |
| Ferrox | Charged Shot | hit-scan | additive | assumed A | checklist L120 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Ferrox | Radial Attack | explosion of Charged Shot (hit-scan) | additive, 350% | tested T1 | CAT L293 "Radial Attack": Adding, 100 -> 350 (350%) | also checklist L120 tested "Additive", whole-weapon entry |
| Ferrox | Spear Throw | projectile | additive | assumed A | checklist L120 tested "Additive"; whole-weapon entry, 3 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Ferrox | Attraction Field | cloud of Spear Throw (projectile) | none | stated S2 | G5 |  |
| Flux Rifle | Normal Attack | beam | additive | tested T5 | checklist L122 tested "Additive" |  |
| Fulmin | Full Auto Mode | hit-scan | additive | assumed A | checklist L124 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks |  |
| Fulmin | Semi-Auto Mode | projectile | multiplicative | tested T1 | CAT L297 "Semi-Auto Mode": Multiplying, 500 -> 500 (100%) | also PAGE Fulmin L65 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from Semi mode."; also checklist L124 tested "Multiplicative", whole-weapon entry |
| Fulmin Prime | Full Auto Mode | hit-scan | additive | assumed A | checklist L126 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks |  |
| Fulmin Prime | Semi-Auto Mode | projectile | multiplicative | stated S1 | PAGE Fulmin_Prime L45 "Galvanized Aptitude is multiplicative to semi-auto's base damage sources on direct shots." | also checklist L126 tested "Multiplicative", whole-weapon entry |
| Gaze (Primary) | Normal Attack | beam | additive | assumed A | checklist L1217 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Gaze (Primary) | Area of Effect | explosion of Normal Attack (beam) (no ShotType in data) | additive | stated S2 | G2 | also checklist L1217 tested "Additive", whole-weapon entry |
| Glaxion | Normal Attack | beam | additive | tested T5 | checklist L128 tested "Additive" |  |
| Glaxion Vandal | Normal Attack | beam | additive | tested T5 | checklist L130 tested "Additive" |  |
| Glaxion Vandal | Normal Attack Hitscan AoE | beam AoE (not in data module) | additive | tested T1 | CAT L299 "Normal Attack Hitscan AoE": Adding, 29 -> 29 (100%) |  |
| Gorgon | Fully Spooled | hit-scan | additive | assumed A | checklist L132 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Gorgon | Incarnon Form | projectile | additive | assumed A | checklist L132 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Gorgon | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Gorgon Wraith | Fully Spooled | hit-scan | additive | assumed A | checklist L134 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Gorgon Wraith | Incarnon Form | projectile | additive | assumed A | checklist L134 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Gorgon Wraith | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Gotva Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L136 tested "Additive" |  |
| Grakata | Normal Attack | hit-scan | additive | tested T5 | checklist L138 tested "Additive" |  |
| Grinlok | Normal Attack | hit-scan | additive | tested T5 | checklist L140 tested "Additive" |  |
| Haalvu | Normal Attack | hit-scan | additive | assumed A | checklist L142 not tested "Likely Additive" |  |
| Haalvu | Alt-Fire | hit-scan | additive | assumed A | checklist L142 not tested "Likely Additive" |  |
| Harpak | Normal Attack | projectile | additive | tested T4 | checklist L144 tested "Additive, but Multiplicative on Alt-Fire" (wording names this mode) |  |
| Harpak | Harpoon | projectile | multiplicative | tested T1 | CAT L301 "Harpoon": Multiplying, 100 -> 100 (100%) | also checklist L144 tested "Additive, but Multiplicative on Alt-Fire" (wording names this mode); also PAGE Harpak L50 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from harpoon." |
| Hek | Normal Attack | hit-scan | additive | tested T5 | checklist L146 tested "Additive" |  |
| Hema | Normal Attack | projectile | multiplicative | tested T1 | CAT L303 "Normal Attack": Multiplying, 47 -> 47 (100%) | also checklist L148 tested "Multiplicative"; also PAGE Hema L36 "Galvanized Aptitude is multiplicative to base damage sources on direct hits." |
| Higasa | Auto | projectile | additive | assumed A | checklist L150 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Higasa | Charged Shot | hit-scan | additive | assumed A | checklist L150 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Hind | Burst Mode | hit-scan | additive | assumed A | checklist L152 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Hind | Semi-Auto Mode | hit-scan (no ShotType in data) | additive | assumed A | checklist L152 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Ignis | Normal Attack | beam | additive | tested T5 | checklist L154 tested "Additive" |  |
| Ignis Wraith | Normal Attack | beam | additive | tested T5 | checklist L156 tested "Additive" |  |
| Javlok | Projectile Impact | projectile | multiplicative | tested T1 | CAT L305 "Projectile Impact": Multiplying, 160 -> 160 (100%) | also PAGE Javlok L83 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from primary fire."; also checklist L158 tested "Multiplicative", whole-weapon entry |
| Javlok | Projectile Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Javlok | Spear Throw Impact | projectile | **open**: additive by the page default (G4), multiplicative by the checklist entry | assumed A | checklist L158 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks | was "additive" (corrected by verifier): the catalogue or weapon page names another attack as the multiplicative one, which does not say what this one does |
| Javlok | Spear Throw Explosion | explosion of Spear Throw Impact (projectile) | none | stated S2 | G1 |  |
| Karak | Normal Attack | hit-scan | additive | tested T5 | checklist L160 tested "Additive" |  |
| Karak Wraith | Normal Attack | hit-scan | additive | tested T5 | checklist L162 tested "Additive" |  |
| Kohm | Single Pellet | hit-scan | additive | assumed A | checklist L164 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Kohm | Fully Spooled | hit-scan | additive | assumed A | checklist L164 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Komorex | Normal Attack | projectile | additive | tested T5 | checklist L166 tested "Additive" | the checklist types it "Hitscan/AoE", the data module "Projectile" (added by verifier) |
| Komorex | 3.5x Zoom Radial Attack | explosion of Normal Attack (projectile) (no ShotType in data) | none | stated S2 | G1 |  |
| Kuva Bramma | Charged Shot | projectile | additive | assumed A | checklist L168 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Kuva Bramma | Radial Attack | explosion of Charged Shot (projectile) | none | stated S2 | G1 |  |
| Kuva Bramma | Cluster Bomb Contact | projectile, child of Charged Shot | additive, parent base, 187/49 = 382% (computed) | stated S1 | CO page, Application Behaviors #2: "Kuva Bramma's Cluster Bomb Contact" | also checklist L168 tested "Additive", whole-weapon entry |
| Kuva Bramma | Cluster Bomb Explosion | explosion of Cluster Bomb Contact (projectile) | none | stated S2 | G1 |  |
| Kuva Chakkhurr | Normal Attack | projectile | additive | tested T5 | checklist L170 tested "Additive" |  |
| Kuva Chakkhurr | Explosion | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Kuva Drakgoon | Uncharged Shot | projectile | additive | assumed A | checklist L172 tested "Additive, but bonus only applies to uncharged (base) damage" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Kuva Drakgoon | Charged Shot | projectile | additive, 50% | tested T1 | CAT L277 "Charged Shot": Adding, 460 -> 230 (50%) | also checklist L172 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Kuva Hek | Normal Attack | hit-scan | additive | assumed A | checklist L174 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Kuva Hek | Alt-Fire | hit-scan | additive | assumed A | checklist L174 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Kuva Hind | Burst | hit-scan | additive | assumed A | checklist L176 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Kuva Hind | Semi-Auto | hit-scan | additive | assumed A | checklist L176 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Kuva Hind | Auto | hit-scan | additive | assumed A | checklist L176 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Kuva Karak | Normal Attack | hit-scan | additive | tested T5 | checklist L178 tested "Additive" |  |
| Kuva Kohm | Single Pellet | hit-scan | additive | assumed A | checklist L180 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Kuva Kohm | Fully Spooled | hit-scan | additive | assumed A | checklist L180 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Kuva Ogris | Rocket Impact | projectile | additive | assumed A | G4 |  |
| Kuva Ogris | Rocket Explosion | explosion of Rocket Impact (projectile) | none | stated S2 | G1 |  |
| Kuva Quartakk | Full-Auto | hit-scan | additive | assumed A | G4 |  |
| Kuva Quartakk | Burst-Fire While Aiming | hit-scan | additive | assumed A | G4 |  |
| Kuva Sobek | Normal Attack | hit-scan | additive | assumed A | G4 |  |
| Kuva Tonkor | Grenade Impact | projectile | additive | tested T5 | checklist L188 tested "Additive" |  |
| Kuva Tonkor | Grenade Explosion | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Kuva Zarr | Cannon Mode Projectile | projectile | additive | assumed A | checklist L190 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Kuva Zarr | Cannon Mode Explosion | explosion of Cannon Mode Projectile (projectile) | none | stated S2 | G1 |  |
| Kuva Zarr | Cannon Mode Cluster Bomb Contact | projectile, child of Cannon Mode Projectile | additive, 333% | tested T1 | CAT L377 "Cannon Mode Cluster Bomb Contact": Adding, 15 -> 50 (333%) | also checklist L190 tested "Additive", whole-weapon entry |
| Kuva Zarr | Cannon Mode Cluster Bomb Explosion | explosion of Cannon Mode Cluster Bomb Contact (projectile) | none | stated S2 | G1 |  |
| Kuva Zarr | Barrage Mode | projectile | additive | assumed A | checklist L190 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Lanka | Partially Charged Shot | projectile | additive | assumed A | checklist L192 tested "Additive, but bonus only applies to uncharged (base) damage" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Lanka | Charged Shot | projectile | additive, 38% | tested T1 | CAT L309 "Charged Shot": Adding, 525 -> 200 (38%) | also checklist L192 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Latron | Normal Attack | hit-scan | additive | tested T4 | checklist L194 tested "Additive, but Multiplicative on Incarnon" (wording names this mode) |  |
| Latron | Incarnon Form | projectile | multiplicative | tested T1 | CAT L307 "Incarnon Form": Multiplying, 50 -> 50 (100%) | also checklist L194 tested "Additive, but Multiplicative on Incarnon" (wording names this mode) |
| Latron | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | tested T1 | CAT row Latron/Latron Prime, note "CO does not apply for Latron's AoE in any way" |  |
| Latron Prime | Normal Attack | hit-scan | additive | tested T4 | checklist L196 tested "Additive, but Multiplicative on Incarnon" (wording names this mode) |  |
| Latron Prime | Incarnon Form | projectile | multiplicative | tested T1 | CAT L307 "Incarnon Form": Multiplying, 50 -> 50 (100%) | also checklist L196 tested "Additive, but Multiplicative on Incarnon" (wording names this mode) |
| Latron Prime | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | tested T1 | CAT row Latron/Latron Prime, note "CO does not apply for Latron's AoE in any way" |  |
| Latron Wraith | Normal Attack | hit-scan | additive | tested T4 | checklist L198 tested "Additive, but Multiplicative on Incarnon" (wording names this mode) |  |
| Latron Wraith | Incarnon Form | projectile | multiplicative | tested T4 | checklist L198 tested "Additive, but Multiplicative on Incarnon" (wording names this mode) |  |
| Latron Wraith | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Lenz | Charged Shot | projectile | additive | tested T5 | checklist L200 tested "Additive" |  |
| Lenz | Initial Blast | explosion of Charged Shot (projectile) | none | stated S2 | G1 |  |
| Lenz | Bubble Collapse | explosion of Charged Shot (projectile) | none | stated S2 | G1 |  |
| Lizzie | Normal Attack | beam | additive | assumed A | checklist L1248 not tested "Likely Additive" |  |
| Lizzie | Viral Wave | projectile | additive | assumed A | checklist L1248 not tested "Likely Additive" |  |
| Lizzie | Magnetic Wave | projectile | additive | assumed A | checklist L1248 not tested "Likely Additive" |  |
| Lizzie | Cold Wave | projectile | additive | assumed A | checklist L1248 not tested "Likely Additive" |  |
| Lizzie | Corrosive Wave | projectile | additive | assumed A | checklist L1248 not tested "Likely Additive" |  |
| Miter | Uncharged Shot | projectile | additive | assumed A | checklist L202 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Miter | Charged Shot | projectile | additive, 40% | tested T1 | CAT L311 "Charged Shot": Adding, 500 -> 200 (40%) | also checklist L202 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode) |
| Miter | Incarnon Form | projectile | multiplicative | tested T1 | CAT L313 "Incarnon Form": Multiplying, 60 -> 60 (100%) | also checklist L202 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode) |
| Miter | Incarnon Form Radial Attack | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Mk1-Braton | Normal Attack | hit-scan | additive | assumed A | checklist L204 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Mk1-Braton | Incarnon Form | hit-scan | additive | assumed A | checklist L204 tested "Additive"; whole-weapon entry, 3 candidate attacks | PAGE Braton_Incarnon_Genesis L141: the bonus "doesn't apply to the base damage bonuses from either Evolution II perk" (added by verifier) |
| Mk1-Braton | Incarnon Form AoE | explosion of Incarnon Form (hit-scan) | additive, 95% | tested T1 | CAT L231 "Incarnon Form AoE": Adding, 74 -> 70 (95%) | row values are of another variant or contain a perk (data: 50); also checklist L204 tested "Additive", whole-weapon entry |
| Mk1-Paris | Uncharged Shot | projectile | additive | assumed A | checklist L206 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Mk1-Paris | Charged Shot | projectile | additive, 50% | tested T1 | CAT L331 "Charged Shot": Adding, 230 -> 115 (50%) | also checklist L206 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode) |
| Mk1-Paris | Incarnon Form Charged Shot | projectile | multiplicative | tested T4 | checklist L206 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode) | also PAGE Paris_Incarnon_Genesis L120 "Galvanized Aptitude is multiplicative to base damage sources on Incarnon Form direct hits." |
| Mk1-Strun | Normal Attack | hit-scan | additive | assumed A | checklist L208 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Mk1-Strun | Incarnon Form | projectile | additive | assumed A | checklist L208 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Mk1-Strun | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Mutalist Cernos | Uncharged Shot | projectile | multiplicative | tested T1 | CAT L259 "Uncharged Shot": Multiplying, 205 -> 205 (100%) | also checklist L210 tested "Additive on fully charged, but bonus only applies to uncharged (base) damage. Multiplicative on quickshot" (wording names this mode); also PAGE Mutalist_Cernos L51 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from uncharged shot and its cloud." |
| Mutalist Cernos | Charged Shot | projectile | additive, 50% | tested T1 | CAT L261 "Charged Shot": Adding, 410 -> 205 (50%) | also checklist L210 tested "Additive on fully charged, but bonus only applies to uncharged (base) damage. Multiplicative on quickshot" (wording names this mode) |
| Mutalist Cernos | Toxin Cloud | cloud of Charged Shot (projectile) | mixed (multiplicative from the uncharged shot, additive from the charged shot), 100% / 4100% | tested T1 | CAT L263 "Uncharged AoE Toxin Cloud": Multiplying, 5 -> 5 (100%) | also CAT L265 "Charged AoE Toxin Cloud": Adding, 5 -> 205 (4100%) |
| Mutalist Quanta | Normal Attack | projectile | additive | assumed A | checklist L212 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Mutalist Quanta | Infested Orb | projectile | additive | assumed A | checklist L212 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Mutalist Quanta | Orb Explosion | explosion of Infested Orb (projectile) | none | stated S2 | G1 |  |
| Nagantaka | Semi-Auto | projectile | additive | assumed A | checklist L214 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Nagantaka | Burst Shot | projectile | additive | assumed A | checklist L214 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Nagantaka Prime | Semi-Auto | projectile | additive | assumed A | checklist L216 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Nagantaka Prime | Burst Shot | projectile | additive | assumed A | checklist L216 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Nataruk | Quick Shot | projectile | **open**: additive by the page default (G4), multiplicative by the checklist entry | assumed A | checklist L218 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks | was "additive" (corrected by verifier): the catalogue or weapon page names another attack as the multiplicative one, which does not say what this one does; an empty catalogue row "Uncharged Attack" stood from 2025-07-11 to 2025-09-19, so nobody had filled in a result (added by verifier) |
| Nataruk | Charged Shot | projectile | multiplicative | tested T1 | CAT L315 "Charged Shot": Multiplying, 900 -> 900 (100%) | also PAGE Nataruk L50 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from perfect and charged shots."; also checklist L218 tested "Multiplicative", whole-weapon entry |
| Nataruk | Perfect Shot | projectile | multiplicative | tested T1 | CAT L317 "Perfect Shot": Multiplying, 900 -> 900 (100%) | also PAGE Nataruk L50 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from perfect and charged shots."; also checklist L218 tested "Multiplicative", whole-weapon entry |
| Neutralizer | Normal Attack | hit-scan | additive | assumed A | checklist L1244 not tested "Likely Additive" |  |
| Neutralizer | Cryo Grenade | area, no parent | none | assumed A | standalone area attack, no entry |  |
| Nunchasa | Charged Shot | projectile | **open**: additive by the page default (G4), multiplicative by the checklist entry | assumed A | checklist L220 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks | was "additive" (corrected by verifier): the catalogue or weapon page names another attack as the multiplicative one, which does not say what this one does |
| Nunchasa | Alt-Fire | projectile | multiplicative | tested T1 | CAT L319 "Alt-Fire": Multiplying, 1000 -> 1000 (100%) | also checklist L220 tested "Multiplicative", whole-weapon entry |
| Ogris | Rocket Impact | projectile | additive | tested T5 | checklist L222 tested "Additive" |  |
| Ogris | Rocket Explosion | explosion of Rocket Impact (projectile) | none | stated S2 | G1 |  |
| Opticor | Charged Shot | hit-scan | additive, 50% (quick/charged damage from data) | stated S1 | PAGE Opticor L60 "Galvanized Aptitude scales from the quick shot damage even if using the charged shot." | ratio DISPUTED: the catalogue row of its AoE uses the full charged 1000; test T-6; also checklist L224 tested "Additive", whole-weapon entry |
| Opticor | Charged Shot AoE | explosion of Charged Shot (hit-scan) | additive, 250% | tested T1 | CAT L321 "Charged Shot AoE": Adding, 400 -> 1000 (250%) | also checklist L224 tested "Additive", whole-weapon entry |
| Opticor | Quick Shot | hit-scan | additive | assumed A | checklist L224 tested "Additive"; whole-weapon entry, 4 candidate attacks |  |
| Opticor | Quick Shot AoE | explosion of Quick Shot (hit-scan) | additive, direct target only; 250% if it uses the parent base (computed) | stated S2 | G2 | also checklist L224 tested "Additive", whole-weapon entry |
| Opticor Vandal | Charged Shot | hit-scan | additive, 50% (quick/charged damage from data) | stated S1 | PAGE Opticor_Vandal L57 "Galvanized Aptitude scales from the quick shot damage even if using the charged shot." | ratio DISPUTED: the catalogue row of its AoE uses the full charged 400; test T-6; also checklist L226 tested "Additive", whole-weapon entry |
| Opticor Vandal | Charged Shot AoE | explosion of Charged Shot (hit-scan) | additive, 200% | tested T1 | CAT L323 "Charged Shot AoE": Adding, 200 -> 400 (200%) | also checklist L226 tested "Additive", whole-weapon entry |
| Opticor Vandal | Quick Shot | hit-scan | additive | assumed A | checklist L226 tested "Additive"; whole-weapon entry, 4 candidate attacks |  |
| Opticor Vandal | Quick Shot AoE | explosion of Quick Shot (hit-scan) | additive, direct target only; 200% if it uses the parent base (computed) | stated S2 | G2 | also checklist L226 tested "Additive", whole-weapon entry |
| Panthera | Normal Attack | projectile | additive | assumed A | checklist L228 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Panthera | Alt-Fire | beam | additive | assumed A | checklist L228 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Panthera Prime | Normal Attack | projectile | additive | assumed A | checklist L230 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Panthera Prime | Radial Attack | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Panthera Prime | Alt-Fire | beam | additive | assumed A | checklist L230 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Paracyst | Normal Attack | projectile | additive | assumed A | checklist L232 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Paracyst | Infested Harpoon | projectile | multiplicative | tested T1 | CAT L325 "Infested Harpoon": Multiplying, 15 -> 15 (100%) | also PAGE Paracyst L50 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from harpoon."; also checklist L232 tested "Additive", whole-weapon entry |
| Paracyst | Infested Harpoon Contact | lingering damage of Infested Harpoon (no ShotType in data) | none | assumed A | lingering damage, no entry |  |
| Paris | Uncharged Shot | projectile | additive | stated S1 | CO page, Application Behaviors #3: "Paris's Uncharged Shot" | also checklist L234 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon"; was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Paris | Charged Shot | projectile | additive, 50% | tested T1 | CAT L327 "Charged Shot": Adding, 320 -> 160 (50%) | also checklist L234 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode) |
| Paris | Incarnon Form Charged Shot | projectile | multiplicative | tested T1 | CAT L333 "Incarnon Form Charged Shot": Multiplying, 520 -> 520 (100%) | row values are of another variant or contain a perk (data: 460); also checklist L234 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode); also PAGE Paris_Incarnon_Genesis L120 "Galvanized Aptitude is multiplicative to base damage sources on Incarnon Form direct hits." |
| Paris Prime | Uncharged Shot | projectile | additive | assumed A | checklist L236 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Paris Prime | Charged Shot | projectile | additive, 50% | tested T1 | CAT L329 "Charged Shot": Adding, 360 -> 180 (50%) | also checklist L236 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode) |
| Paris Prime | Incarnon Form Charged Shot | projectile | multiplicative | tested T1 | CAT L333 "Incarnon Form Charged Shot": Multiplying, 520 -> 520 (100%) | also checklist L236 tested "Additive, but bonus only applies to uncharged (base) damage. Multiplicative on Incarnon" (wording names this mode); also PAGE Paris_Incarnon_Genesis L120 "Galvanized Aptitude is multiplicative to base damage sources on Incarnon Form direct hits." |
| Penta | Grenade Impact | projectile | additive | tested T5 | checklist L238 tested "Additive" |  |
| Penta | Grenade Detonation | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Perigale | Normal Attack | hit-scan | additive | tested T5 | checklist L240 tested "Additive" |  |
| Perigale Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L242 tested "Additive" |  |
| Phage | Normal Attack | beam | additive | tested T5 | checklist L244 tested "Additive" |  |
| Phantasma | Beam | beam | additive | assumed A | checklist L246 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks |  |
| Phantasma | Plasma Bomb Impact | projectile | **open**: additive by the page default (G4), multiplicative by the checklist entry | assumed A | checklist L246 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks | was "additive" (corrected by verifier): the catalogue or weapon page names another attack as the multiplicative one, which does not say what this one does |
| Phantasma | Plasma Bomb Explosion | explosion of Plasma Bomb Impact (projectile) | none | stated S2 | G1 |  |
| Phantasma | Cluster Bombs Impact | projectile, child of Plasma Bomb Impact | multiplicative | tested T1 | CAT L335 "Cluster Bombs Impact": Multiplying, 3 -> 3 (100%) | also PAGE Phantasma L77 "Galvanized Savvy is multiplicative to base damage sources on direct hits from bomblets."; also checklist L246 tested "Multiplicative", whole-weapon entry |
| Phantasma | Cluster Bombs Explosion | explosion of Cluster Bombs Impact (projectile) | none | stated S2 | G1 |  |
| Phantasma Prime | Beam | beam | additive | assumed A | checklist L248 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks |  |
| Phantasma Prime | Plasma Bomb Impact | projectile | **open**: additive by the page default (G4), multiplicative by the checklist entry | assumed A | checklist L248 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks | was "additive" (corrected by verifier): the catalogue or weapon page names another attack as the multiplicative one, which does not say what this one does |
| Phantasma Prime | Plasma Bomb Explosion | explosion of Plasma Bomb Impact (projectile) | none | stated S2 | G1 |  |
| Phantasma Prime | Cluster Bombs Impact | projectile, child of Plasma Bomb Impact | multiplicative | tested T1 | CAT L337 "Cluster Bombs Impact": Multiplying, 3 -> 3 (100%) | also PAGE Phantasma_Prime L55 "Galvanized Savvy is multiplicative to base damage sources on direct hits from bomblets."; also checklist L248 tested "Multiplicative", whole-weapon entry |
| Phantasma Prime | Cluster Bombs Explosion | explosion of Cluster Bombs Impact (projectile) | none | stated S2 | G1 |  |
| Phenmor | Normal Attack | projectile | additive | assumed A | checklist L250 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Phenmor | Incarnon Form | projectile | additive | assumed A | checklist L250 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Prisma Gorgon | Fully Spooled | hit-scan | additive | assumed A | checklist L252 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Prisma Gorgon | Incarnon Form | projectile | additive | assumed A | checklist L252 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Prisma Gorgon | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Prisma Grakata | Normal Attack | hit-scan | additive | tested T5 | checklist L254 tested "Additive" |  |
| Prisma Grinlok | Normal Attack | hit-scan | additive | tested T5 | checklist L256 tested "Additive" |  |
| Prisma Lenz | Charged Shot | projectile | additive | tested T5 | checklist L258 tested "Additive" |  |
| Prisma Lenz | Initial Blast | explosion of Charged Shot (projectile) | none | stated S2 | G1 |  |
| Prisma Lenz | Bubble Collapse | explosion of Charged Shot (projectile) | none | stated S2 | G1 |  |
| Prisma Tetra | Normal Attack | projectile | additive | tested T5 | checklist L260 tested "Additive" |  |
| Proboscis Cernos | Charged Shot | projectile | additive | tested T4 | checklist L262 tested "Additive, but No Effect on Alt-Fire" (wording names this mode) |  |
| Proboscis Cernos | Appendages | explosion of Charged Shot (projectile) | none | tested T1 | CAT L341 "Appendages": N/A, 90 -> 0 (0%) | also PAGE Proboscis_Cernos L55 "The appendages and final blast do not benefit from Galvanized Aptitude. See Condition Overload (Mechanic) for more info." |
| Proboscis Cernos | Charged Shot Explosion | explosion of Charged Shot (projectile) | none | tested T1 | CAT L339 "Charged Shot Explosion": N/A, 1003 -> 0 (0%) | also PAGE Proboscis_Cernos L55 "The appendages and final blast do not benefit from Galvanized Aptitude. See Condition Overload (Mechanic) for more info." |
| Purgator 1 | Normal Attack | projectile | additive | tested T5 | checklist L264 tested "Additive" |  |
| Quanta | Beam | beam | additive | assumed A | checklist L266 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Quanta | Cube (direct hit) | projectile | additive | assumed A | checklist L266 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Quanta | Cube Explosion | explosion of Cube (direct hit) (projectile) | none | stated S2 | G1 |  |
| Quanta | Cube (shot by player) | area, no parent (no ShotType in data) | none | assumed A | standalone area attack, no entry |  |
| Quanta Vandal | Beam | beam | additive | assumed A | checklist L268 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Quanta Vandal | Cube (direct hit) | projectile | additive | assumed A | checklist L268 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Quanta Vandal | Cube Explosion | explosion of Cube (direct hit) (projectile) | none | stated S2 | G1 |  |
| Quanta Vandal | Cube (shot by player) | area, no parent (no ShotType in data) | none | assumed A | standalone area attack, no entry |  |
| Quartakk | Burst-Fire | hit-scan | additive | tested T5 | checklist L270 tested "Additive" |  |
| Quellor | Auto | hit-scan | additive | assumed A | checklist L272 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks |  |
| Quellor | Alt-Fire | projectile | multiplicative | tested T1 | CAT L343 "Alt-Fire": Multiplying, 1400 -> 1400 (100%) | also PAGE Quellor L28 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from alt-fire."; also checklist L272 tested "Multiplicative", whole-weapon entry |
| Rakta Cernos | Uncharged Shot | projectile | additive | assumed A | checklist L274 tested "Additive, but bonus only applies to uncharged (base) damage" | was "tested T4": the entry names the uncharged damage value, not a test of this shot (corrected by verifier) |
| Rakta Cernos | Charged Shot | projectile | additive, 50% | tested T1 | CAT L257 "Charged Shot": Adding, 470 -> 235 (50%) | also checklist L274 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Rattleguts (Primary) | Normal Attack | hit-scan | additive | tested T5 | checklist L1221 tested "Additive" |  |
| Rauta | Normal Attack | hit-scan | additive | tested T5 | checklist L276 tested "Additive" |  |
| Rauta Prime | Normal Attack | hit-scan | additive | assumed A | checklist L278 not tested "Likely Additive" |  |
| Reconifex | Normal Attack | hit-scan | additive | tested T5 | checklist L280 tested "Additive" |  |
| Rubico | Normal Attack | hit-scan | additive | tested T5 | checklist L282 tested "Additive" |  |
| Rubico Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L284 tested "Additive" |  |
| Sancti Tigris | Normal Attack | hit-scan | additive | tested T5 | checklist L286 tested "Additive" |  |
| Scourge | Projectile Impact | projectile | multiplicative | stated S1 | PAGE Scourge L68 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from primary fire." | DISPUTED: the catalogue lists only the throw and calls unlisted attacks additive; test T-9; also checklist L288 tested "Multiplicative", whole-weapon entry |
| Scourge | Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Scourge | Spear Throw Impact | projectile | multiplicative | tested T1 | CAT L345 "Spear Throw Impact": Multiplying, 150 -> 150 (100%) | also checklist L288 tested "Multiplicative", whole-weapon entry |
| Scourge | Spear Throw Explosion | explosion of Spear Throw Impact (projectile) | none | stated S2 | G1 |  |
| Scourge Prime | Projectile Impact | projectile | multiplicative | stated S1 | PAGE Scourge_Prime L48 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from primary fire." | DISPUTED: the catalogue lists only the throw and calls unlisted attacks additive; test T-9; also checklist L290 tested "Multiplicative", whole-weapon entry |
| Scourge Prime | Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Scourge Prime | Spear Throw | projectile | multiplicative | tested T1 | CAT L347 "Spear Throw": Multiplying, 200 -> 200 (100%) | also checklist L290 tested "Multiplicative", whole-weapon entry |
| Scourge Prime | Spear Explosion | explosion of Spear Throw (projectile) | none | stated S2 | G1 |  |
| Secura Penta | Grenade Impact | projectile | additive | tested T5 | checklist L292 tested "Additive" |  |
| Secura Penta | Grenade Detonation | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Shedu | Normal Attack | projectile | multiplicative | tested T1 | CAT L349 "Normal Attack": Multiplying, 71 -> 71 (100%) | also checklist L294 tested "Multiplicative"; also PAGE Shedu L46 "Galvanized Aptitude is multiplicative to base damage sources on direct hits." |
| Shedu | Radial Attack | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Simulor | Orb Launch | projectile | additive | tested T5 | checklist L296 tested "Additive" |  |
| Simulor | Orb Merging Damage | explosion of Orb Launch (projectile) | none | stated S2 | G1 |  |
| Simulor | Orb Explosion | explosion of Orb Launch (projectile) | none | stated S2 | G1 |  |
| Snipetron | Normal Attack | hit-scan | additive | tested T5 | checklist L298 tested "Additive" |  |
| Snipetron Vandal | Normal Attack | hit-scan | additive | tested T5 | checklist L300 tested "Additive" |  |
| Sobek | Normal Attack | hit-scan | additive | tested T5 | checklist L302 tested "Additive" |  |
| Soma | Fully Spooled | hit-scan | additive | assumed A | checklist L304 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Soma | Incarnon Form | hit-scan | additive | assumed A | checklist L304 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Soma Prime | Fully Spooled | hit-scan | additive | assumed A | checklist L306 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Soma Prime | Incarnon Form | hit-scan | additive | assumed A | checklist L306 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Sporelacer (Primary) | Normal Attack | projectile | multiplicative | tested T1 | CAT L351 "Normal Attack": Multiplying, 127 -> 127 (100%) | also checklist L1225 tested "Multiplicative" |
| Sporelacer (Primary) | Explosion | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Sporothrix | Normal Attack | projectile | additive | tested T5 | checklist L308 tested "Additive" |  |
| Sporothrix | AoE | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Stahlta | Auto | projectile | multiplicative | tested T1 | CAT L353 "Auto": Multiplying, 52 -> 52 (100%) | test T-B; also PAGE Stahlta L45 "Galvanized Aptitude is multiplicative to base damage sources on direct hits in both firing modes."; also checklist L310 tested "Multiplicative", whole-weapon entry |
| Stahlta | Alt-Fire | projectile | multiplicative | tested T1 | CAT L355 "Alt-Fire": Multiplying, 600 -> 600 (100%) | test T-B; also PAGE Stahlta L45 "Galvanized Aptitude is multiplicative to base damage sources on direct hits in both firing modes."; also checklist L310 tested "Multiplicative", whole-weapon entry |
| Stahlta | Alt-Fire AoE | explosion of Alt-Fire (projectile) | none | stated S2 | G1 |  |
| Steflos | Normal Attack | projectile | multiplicative | tested T1 | CAT L357 "Normal Attack": Multiplying, 320 -> 320 (100%) | also checklist L312 tested "Multiplicative"; also PAGE Steflos L38 "Galvanized Savvy is multiplicative to base damage sources on direct hits." |
| Steflos Prime | Normal Attack | projectile | multiplicative | stated S1 | CAT L357 "Normal Attack": Multiplying, 320 -> 320 (100%) | not measured: edit 2825275 says it "retains multiplicative characteristics of CO that base Steflos has", damage values are those of Steflos; checklist L314 not tested "Likely Multiplicative" |
| Stradavar | Full Auto Mode | hit-scan | additive | assumed A | checklist L316 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Stradavar | Semi-Auto Mode | hit-scan | additive | assumed A | checklist L316 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Stradavar Prime | Full Auto Mode | hit-scan | additive | assumed A | checklist L318 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Stradavar Prime | Semi-Auto Mode | hit-scan | additive | assumed A | checklist L318 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Strun | Normal Attack | hit-scan | additive | assumed A | checklist L320 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Strun | Incarnon Form | projectile | additive | assumed A | checklist L320 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Strun | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Strun Prime | Normal Attack | hit-scan | additive | assumed A | checklist L322 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Strun Prime | Incarnon Form | projectile | additive | assumed A | checklist L322 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Strun Prime | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Strun Wraith | Normal Attack | hit-scan | additive | assumed A | checklist L324 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Strun Wraith | Incarnon Form | projectile | additive | assumed A | checklist L324 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Strun Wraith | Incarnon Form AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Supra | Fully Spooled | projectile | additive | tested T5 | checklist L326 tested "Additive" |  |
| Supra Vandal | Fully Spooled | projectile | additive | tested T5 | checklist L328 tested "Additive" | also PAGE Supra_Vandal L41 "Despite being listed as a projectile-based weapon, Galvanized Aptitude is additive to base damage increments like Primary Plated Round and Serration." |
| Sybaris | Normal Attack | hit-scan | additive | assumed A | checklist L330 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Sybaris | Incarnon Form | hit-scan | additive | assumed A | checklist L330 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Sybaris Prime | Normal Attack | hit-scan | additive | assumed A | checklist L332 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Sybaris Prime | Incarnon Form | hit-scan | additive | assumed A | checklist L332 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Synapse | Normal Attack | beam | additive | tested T5 | checklist L334 tested "Additive" |  |
| Synoid Simulor | Orb Launch | projectile | additive | tested T5 | checklist L336 tested "Additive" |  |
| Synoid Simulor | Orb Merging Damage | explosion of Orb Launch (projectile) | none | stated S2 | G1 |  |
| Synoid Simulor | Orb Explosion | explosion of Orb Launch (projectile) | none | stated S2 | G1 |  |
| Synoid Simulor | Fully Stacked Orb Singularity | lingering damage | none | assumed A | lingering damage, no entry |  |
| Telos Boltor | Normal Attack | projectile | additive | assumed A | checklist L338 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Telos Boltor | Incarnon Form | projectile | additive | assumed A | checklist L338 tested "Additive"; whole-weapon entry, 2 candidate attacks | former catalogue row (2023-07-29 to 2025-01-07): 64 -> 60, "Adds, Multiplies with Magazine Size"; removed as a fixed bug |
| Tenet Arca Plasmor | Normal Attack | projectile | multiplicative | tested T1 | CAT L225 "Normal Attack": Multiplying, 760 -> 760 (100%) | also checklist L340 tested "Multiplicative"; also PAGE Tenet_Arca_Plasmor L45 "Galvanized Savvy is multiplicative to base damage sources on direct hits." |
| Tenet Envoy | Grenade Impact | projectile | multiplicative | tested T1 | CAT L359 "Grenade Impact": Multiplying, 100 -> 100 (100%) | also checklist L342 tested "Multiplicative"; also PAGE Tenet_Envoy L73 "Galvanized Aptitude is multiplicative to base damage sources on direct hits." |
| Tenet Envoy | Rocket Explosion | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Tenet Ferrox | Charged Shot | hit-scan | additive | assumed A | checklist L344 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Tenet Ferrox | Radial Attack | explosion of Charged Shot (hit-scan) | additive, 333% | tested T1 | CAT L295 "Radial Attack": Adding, 60 -> 200 (333%) | also checklist L344 tested "Additive", whole-weapon entry |
| Tenet Ferrox | Spear Throw | projectile | additive | assumed A | checklist L344 tested "Additive"; whole-weapon entry, 3 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Tenet Ferrox | Attraction Field | cloud of Spear Throw (projectile) | none | stated S2 | G5 |  |
| Tenet Flux Rifle | Normal Attack | hit-scan | additive | assumed A | checklist L346 not tested "Likely Additive" |  |
| Tenet Glaxion | Normal Attack | beam | additive | assumed A | checklist L348 not tested "Likely Additive" |  |
| Tenet Quanta | Beam | beam | additive | assumed A | checklist L350 not tested "Likely Additive" |  |
| Tenet Quanta | Cube (direct hit) | projectile | additive | assumed A | checklist L350 not tested "Likely Additive" |  |
| Tenet Quanta | Cube Explosion | explosion of Cube (direct hit) (projectile) | none | stated S2 | G1 |  |
| Tenet Quanta | Cube (shot by player) | area, no parent (no ShotType in data) | none | assumed A | standalone area attack, no entry |  |
| Tenet Tetra | Normal Attack | projectile | additive | tested T3 | CO page edit 2824572 (2026-11-16): "Main-fire and Alt-fire impact follow expected 100% adding formulas" | also checklist L352 tested "Additive", whole-weapon entry |
| Tenet Tetra | Grenade Impact | projectile | additive | tested T3 | CO page edit 2824572 (2026-11-16): "Main-fire and Alt-fire impact follow expected 100% adding formulas" | also checklist L352 tested "Additive", whole-weapon entry |
| Tenet Tetra | Grenade AoE | explosion of Grenade Impact (projectile) | none | tested T1 | CAT L361 "Grenade AoE": N/A, 1000 -> 0 (0%) |  |
| Tenora | Fully Spooled | hit-scan | additive | assumed A | checklist L354 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Tenora | Charged Attack | hit-scan | additive | assumed A | checklist L354 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Tenora Prime | Fully Spooled | hit-scan | additive | assumed A | checklist L356 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Tenora Prime | Charged Attack | hit-scan | additive | assumed A | checklist L356 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Tetra | Normal Attack | projectile | additive | tested T5 | checklist L358 tested "Additive" |  |
| Thornbak | Normal Attack | hit-scan | additive | tested T5 | checklist L360 tested "Additive" |  |
| Tiberon | Normal Attack | hit-scan | additive | tested T5 | checklist L362 tested "Additive" |  |
| Tiberon Prime | Burst | hit-scan | additive | assumed A | checklist L364 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Tiberon Prime | Semi-Auto | hit-scan | additive | assumed A | checklist L364 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Tiberon Prime | Auto | hit-scan | additive | assumed A | checklist L364 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Tigris | Normal Attack | hit-scan | additive | tested T5 | checklist L366 tested "Additive" |  |
| Tigris Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L368 tested "Additive" |  |
| Tombfinger (Primary) | Normal Attack | projectile | multiplicative | tested T1 | CAT L363 "Normal Attack": Multiplying, 38 -> 38 (100%) | also checklist L1229 tested "Multiplicative"; also PAGE Tombfinger L80 "Galvanized Aptitude and Galvanized Shot are multiplicative to base damage sources on direct hits." |
| Tombfinger (Primary) | Quick Shot Explosion | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Tombfinger (Primary) | Charged Shot Explosion | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Tonkor | Grenade Impact | projectile | additive | tested T5 | checklist L370 tested "Additive" |  |
| Tonkor | Grenade Explosion | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Torid | Grenade Impact | projectile | multiplicative | tested T1 | CAT L365 "Grenade Impact": Multiplying, 100 -> 100 (100%) | also PAGE Torid L74 "Galvanized Aptitude is multiplicative to base damage sources on direct hits and resulting clouds of regular form."; also checklist L372 tested "Multiplicative", whole-weapon entry |
| Torid | Poison Cloud | cloud of Grenade Impact (projectile) | multiplicative | tested T1 | CAT L367 "Poison Cloud": Multiplying, 40 -> 40 (100%) | also PAGE Torid L74 "Galvanized Aptitude is multiplicative to base damage sources on direct hits and resulting clouds of regular form." |
| Torid | Incarnon Form | beam | additive | assumed A | checklist L372 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks | its beam area was listed 102 -> 51, "Adding", 50%, from 2024-12-02 to 2025-09-19 and dropped as one of "some incorrect entries" (2697570) (added by verifier) |
| Trumna | Auto | hit-scan | additive | assumed A | checklist L374 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks |  |
| Trumna | Auto AoE | explosion of Auto (hit-scan) | additive, 164% | tested T1 | CAT L369 "Auto AoE": Adding, 50 -> 82 (164%) | also checklist L374 tested "Multiplicative", whole-weapon entry |
| Trumna | Grenade Impact | projectile (no ShotType in data) | multiplicative | tested T1 | CAT L371 "Grenade Impact": Multiplying, 100 -> 100 (100%) | also PAGE Trumna L63 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from alt-fire."; also checklist L374 tested "Multiplicative", whole-weapon entry |
| Trumna | Grenade Bounce AoE | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Trumna Prime | Auto | hit-scan | additive | assumed A | checklist L376 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks |  |
| Trumna Prime | Auto AoE | explosion of Auto (hit-scan) | additive, direct target only; 170% if it uses the parent base (computed) | stated S2 | G2 | also checklist L376 tested "Multiplicative", whole-weapon entry |
| Trumna Prime | Grenade Impact | projectile (no ShotType in data) | multiplicative | stated S1 | PAGE Trumna_Prime L56 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from alt-fire." | also checklist L376 tested "Multiplicative", whole-weapon entry |
| Trumna Prime | Grenade Bounce AoE | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Vadarya Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L378 tested "Additive" |  |
| Vadarya Prime | Primary Fire Lightning Strikes | area (not in data module) | none | tested T1 | CAT L373 "Primary Fire Lightning Strikes": N/A, 400 -> 0 (0%) | also PAGE Vadarya_Prime L17 "Damage is not affected by Galvanized Aptitude." |
| Vaykor Hek | Normal Attack | hit-scan | additive | tested T5 | checklist L380 tested "Additive" |  |
| Vectis | Normal Attack | hit-scan | additive | assumed A | checklist L382 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Vectis | Incarnon Form | projectile | additive | assumed A | checklist L382 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Vectis | Incarnon Form Headshot AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Vectis | Incarnon Form Embed AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Vectis Prime | Normal Attack | hit-scan | additive | assumed A | checklist L384 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Vectis Prime | Incarnon Form | projectile | additive | assumed A | checklist L384 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Vectis Prime | Incarnon Form Headshot AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Vectis Prime | Incarnon Form Embed AoE | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Veldt | Normal Attack | hit-scan | additive | tested T5 | checklist L386 tested "Additive" |  |
| Vermisplicer (Primary) | Normal Attack | beam | additive | assumed A | checklist L1233 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Vermisplicer (Primary) | Tendril | beam | additive | assumed A | checklist L1233 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Vinquibus (Primary) | Normal Attack | hit-scan | additive | assumed A | checklist L388 not tested "Likely Additive" |  |
| Vondar | Primary | projectile | additive | assumed A | G4 |  |
| Vondar | Alternate Fire | projectile | none | stated S1 | PAGE Vondar L26 "Galvanized Savvy mod doesnt work on Alternate Fire" |  |
| Vulkar | Normal Attack | hit-scan | additive | tested T5 | checklist L392 tested "Additive" |  |
| Vulkar Wraith | Normal Attack | hit-scan | additive | tested T5 | checklist L394 tested "Additive" |  |
| Zarr | Cannon Mode Projectile | projectile | additive | assumed A | checklist L396 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Zarr | Cannon Mode Explosion | explosion of Cannon Mode Projectile (projectile) | none | stated S2 | G1 |  |
| Zarr | Cannon Mode Cluster Bomb Contact | projectile, child of Cannon Mode Projectile | additive, 167% | tested T1 | CAT L375 "Cannon Mode Cluster Bomb Contact": Adding, 15 -> 25 (167%) | also checklist L396 tested "Additive", whole-weapon entry |
| Zarr | Cannon Mode Cluster Bomb Explosion | explosion of Cannon Mode Cluster Bomb Contact (projectile) | none | stated S2 | G1 |  |
| Zarr | Barrage Mode | projectile | additive | assumed A | checklist L396 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Zenith | Auto Mode | hit-scan | additive | assumed A | checklist L398 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks |  |
| Zenith | Semi-Auto Mode | hit-scan | additive | assumed A | checklist L398 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks |  |
| Zenith | Alt-fire Disk Bonk | projectile (not in data module) | multiplicative | tested T1 | CAT L379 "Alt-fire Disk Bonk": Multiplying, 10 -> 10 (100%) | also PAGE Zenith L50 "Galvanized Aptitude is multiplicative to base damage sources on direct hits from disk." |
| Zhuge | Normal Attack | projectile | additive | tested T5 | checklist L400 tested "Additive" |  |
| Zhuge Prime | Arrow Impact | projectile | additive | tested T1 | CAT L381 "Arrow Impact": Adding, 50 -> 50 (100%) | also checklist L402 tested "Additive" |
| Zhuge Prime | Arrow Explosion | explosion of Arrow Impact (projectile) | none | tested T1 | CAT L383 "Arrow Explosion": N/A, 40 -> 0 (0%) |  |

### 2.2 Secondaries (with exalted secondaries and secondary kitguns)

298 rows.

| Weapon | Attack | Kind | CO result | Evidence | Source | Note |
|---|---|---|---|---|---|---|
| Acrid | Normal Attack | projectile | additive | tested T1 | CAT L395 "Normal Attack": Adding, 43 -> 43 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L410 tested "Additive" |
| Aegrit | Direct Hit | projectile | multiplicative | tested T1 | CAT L403 "Direct Hit": Multiplying, 9 -> 9 (100%) | also SHEET rev 2611450 (2024-03-24) "Direct Hit": "Multiplicative"; also checklist L412 tested "Multiplicative"; also PAGE Aegrit L37 "Galvanized Shot is multiplicative to base damage sources on direct hits." |
| Aegrit | Detonation | explosion of Direct Hit (projectile) | none | stated S2 | G1 |  |
| Afuris | Normal Attack | hit-scan | additive | tested T5 | checklist L414 tested "Additive" |  |
| Afuris Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L416 tested "Additive" |  |
| Akarius | Rocket Impact | projectile | multiplicative | tested T3 | SHEET rev 2611450 (2024-03-24) "Rocket Impact": "Multiplicative" | also checklist L418 tested "Multiplicative"; also PAGE Akarius L54 "Galvanized Shot is multiplicative to base damage sources on direct hits." |
| Akarius | Rocket Detonation | explosion of Rocket Impact (projectile) | none | stated S2 | G1 |  |
| Akarius Prime | Rocket Impact | projectile | multiplicative | tested T1 | CAT L397 "Rocket Impact": Multiplying, 68 -> 68 (100%) | also checklist L420 tested "Multiplicative" |
| Akarius Prime | Rocket Detonation | explosion of Rocket Impact (projectile) | none | tested T1 | CAT L399 "Rocket Detonation": N/A, 509 -> 0 (0%) |  |
| Akbolto | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L422 tested "Additive" |
| Akbolto Prime | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L424 tested "Additive" |
| Akbronco | Normal Attack | hit-scan | additive | tested T5 | checklist L426 tested "Additive" |  |
| Akbronco Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L428 tested "Additive" |  |
| Akjagara | Normal Attack | hit-scan | additive | tested T5 | checklist L430 tested "Additive" |  |
| Akjagara Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L432 tested "Additive" |  |
| Aklato | Normal Attack | hit-scan | additive | tested T5 | checklist L434 tested "Additive" |  |
| Aklex | Normal Attack | hit-scan | additive | tested T5 | checklist L436 tested "Additive" |  |
| Aklex Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L438 tested "Additive" |  |
| Akmagnus | Normal Attack | hit-scan | additive | tested T5 | checklist L440 tested "Additive" |  |
| Akmagnus Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L442 tested "Additive" |  |
| Aksomati | Fully Spooled | hit-scan | additive | tested T5 | checklist L444 tested "Additive" |  |
| Aksomati Prime | Fully Spooled | hit-scan | additive | tested T5 | checklist L446 tested "Additive" |  |
| Aksondol | Normal Attack | projectile | additive | assumed A | checklist L448 not tested "Likely Additive" | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Akstiletto | Normal Attack | hit-scan | additive | tested T5 | checklist L450 tested "Additive" |  |
| Akstiletto Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L452 tested "Additive" |  |
| Akvasto | Normal Attack | hit-scan | additive | tested T5 | checklist L454 tested "Additive" |  |
| Akvasto Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L456 tested "Additive" |  |
| Akzani | Normal Attack | hit-scan | additive | tested T5 | checklist L458 tested "Additive" |  |
| Angstrum | Single Rocket Impact | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Single Rocket Impact": Adding, 200 -> 200 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Single Rocket Impact": "Works"; also checklist L460 tested "Additive, Incarnon is Multiplicative" (wording names this mode) |
| Angstrum | Single Rocket Explosion | explosion of Single Rocket Impact (projectile) | none | stated S2 | G1 |  |
| Angstrum | Incarnon Form | projectile | multiplicative | tested T1 | CAT L405 "Incarnon Form": Multiplying, 30 -> 30 (100%) | also checklist L460 tested "Additive, Incarnon is Multiplicative" (wording names this mode) |
| Arca Scisco | Normal Attack | hit-scan | additive | tested T5 | checklist L462 tested "Additive" |  |
| Athodai | Normal Attack | hit-scan | additive | assumed A | checklist L464 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Athodai | Alt-Fire | hit-scan | additive | assumed A | checklist L464 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Athodai Prime | Normal Attack | hit-scan | additive | assumed A | checklist L466 not tested "Likely Additive" |  |
| Athodai Prime | Alt-Fire | hit-scan | additive | assumed A | checklist L466 not tested "Likely Additive" |  |
| Atomos | Normal Attack | beam | additive | assumed A | checklist L468 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Atomos | Incarnon Form | projectile | additive, 100% or 81% | tested T1 | CAT L401 "Incarnon Form": Adding, 100 or 124 (with Evolution II) -> 100 (100% or 81%) | also checklist L468 tested "Additive", whole-weapon entry |
| Atomos | Incarnon Form Radial Attack | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Azima | Normal Attack | hit-scan | additive | tested T5 | checklist L470 tested "Additive" |  |
| Azima | Turret Expiry | area, no parent (no ShotType in data) | none | assumed A | standalone area attack, no entry |  |
| Azima | Alt-Fire Turret Bullets | hit-scan (not in data module) | none | tested T1 | CAT L407 "Alt-Fire Turret Bullets": N/A, 20 -> 0 (0%) |  |
| Balefire Charger | Uncharged Shot | area, no parent | none | tested T1 | CAT L409 "Uncharged Shot": N/A, 500 -> 0 (0%) | also checklist L1261 tested "No Effect"; the CO page types this attack "projectile", the data module "AoE" |
| Balefire Charger | Charged Shot | area, no parent | none | tested T1 | CAT L411 "Charged Shot": N/A, 1000 -> 0 (0%) | also checklist L1261 tested "No Effect"; the CO page types this attack "projectile", the data module "AoE" |
| Balefire Charger | Alt Fire Shot | area, no parent | none | tested T5 | checklist L1261 tested "No Effect" |  |
| Balefire Charger Prime | Uncharged Shot | area, no parent | none | tested T5 | checklist L1261 tested "No Effect" |  |
| Balefire Charger Prime | Charged Shot | area, no parent | none | tested T5 | checklist L1261 tested "No Effect" |  |
| Balefire Charger Prime | Alt Fire Shot | area, no parent | none | tested T5 | checklist L1261 tested "No Effect" |  |
| Ballistica | Burst Shot | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Burst Shot": Adding, 25 -> 25 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Burst Shot": "Works"; also checklist L472 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Ballistica | Charged Shot | projectile | additive, 25% | tested T1 | CAT L413 "Charged Shot": Adding, 100 -> 25 (25%) | also SHEET rev 2611450 (2024-03-24) "Charged Shot": "Uses Quick Shot"; also checklist L472 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Ballistica | Incarnon Form | projectile | additive | assumed A | checklist L472 tested "Additive, but bonus only applies to uncharged (base) damage"; entry does not mention this attack |  |
| Ballistica Prime | Normal Shot | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Normal Shot": Adding, 40 -> 40 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Normal Shot": "Works"; also checklist L474 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Ballistica Prime | Charged Shot | projectile | additive, 50% | tested T1 | CAT L415 "Charged Shot": Adding, 76 -> 38 (50%) | also SHEET rev 2611450 (2024-03-24) "Charged Shot": "Uses Quick Shot"; also checklist L474 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Ballistica Prime | Incarnon Form | projectile | multiplicative | tested T1 | CAT L417 "Incarnon Form": Multiplying, 833 -> 833 (100%) | also checklist L474 tested "Additive, but bonus only applies to uncharged (base) damage", whole-weapon entry |
| Bolto | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L476 tested "Additive" |
| Brakk | Normal Attack | hit-scan | additive | tested T5 | checklist L478 tested "Additive" |  |
| Bronco | Normal Attack | hit-scan | additive | assumed A | checklist L480 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Bronco | Incarnon Form | hit-scan | additive | assumed A | checklist L480 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Bronco Prime | Normal Attack | hit-scan | additive | assumed A | checklist L482 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Bronco Prime | Incarnon Form | hit-scan | additive, 100% or 53% | tested T1 | CAT L421 "Incarnon Form": Adding, 238 or 448 (with Evolution II Perk 1) -> 238 (100% or 53%) | also checklist L482 tested "Additive", whole-weapon entry; the CO page types this attack "projectile", the data module "Hit-Scan" |
| Cantare | Normal Attack | projectile | additive | tested T5 | checklist L484 tested "Additive" |  |
| Castanas | Mid-Flight Detonation | projectile | none | tested T1 | CAT L423 "Normal Attack": N/A, 160 -> 0 (0%) | DISPUTED, other source says additive: checklist L486 tested "Additive" |
| Castanas | Embedded Detonation | explosion of Mid-Flight Detonation (projectile) | none | tested T1 | CAT L423 "Normal Attack": N/A, 160 -> 0 (0%) | DISPUTED: checklist L486 tested "Additive" |
| Catabolyst | Primary | beam | additive | assumed A | checklist L488 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks |  |
| Catabolyst | Partial Reload Impact | projectile | multiplicative | tested T1 | CAT L429 "Partial Reload Impact": Multiplying, 11 -> 11 (100%) | also SHEET rev 2611450 (2024-03-24) "Partial Reload Impact": "Multiplicative"; also PAGE Catabolyst L56 "Galvanized Shot is multiplicative to base damage sources on direct hits from thrown grenade in both empty and partially empty states."; also checklist L488 tested "Multiplicative", whole-weapon entry |
| Catabolyst | Partial Reload Explosion | explosion of Partial Reload Impact (projectile) | none | stated S2 | G1 |  |
| Catabolyst | Reload From Empty Impact | projectile | multiplicative | tested T1 | CAT L431 "Reload From Empty Impact": Multiplying, 11 -> 11 (100%) | also SHEET rev 2611450 (2024-03-24) "Reload From Empty Impact": "Multiplicative"; also PAGE Catabolyst L56 "Galvanized Shot is multiplicative to base damage sources on direct hits from thrown grenade in both empty and partially empty states."; also checklist L488 tested "Multiplicative", whole-weapon entry |
| Catabolyst | Reload From Empty Explosion | explosion of Reload From Empty Impact (projectile) | none | stated S2 | G1 |  |
| Catchmoon (Secondary) | Normal Attack | projectile | multiplicative | tested T1 | CAT L433 "Normal Attack": Multiplying, 256 -> 256 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Multiplicative"; also checklist L1215 tested "Multiplicative"; also PAGE Catchmoon L59 "Galvanized Savvy and Galvanized Shot are multiplicative to base damage sources on direct hits." |
| Cestra | Normal Attack | projectile | additive, 100% or 72.2% | tested T1 | CAT L435 "Normal Attack": Adding, 26 or 36 (with Evolution II) -> 26 (100% or 72.2%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L490 tested "Additive", whole-weapon entry |
| Cestra | Incarnon Form | projectile | additive, 100% or 83.3% | tested T1 | CAT L437 "Incarnon Form": Adding, 50 or 60 (with Evolution II) -> 50 (100% or 83.3%) | also checklist L490 tested "Additive", whole-weapon entry |
| Coda Catabolyst | Primary | beam | additive | assumed A | checklist L492 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks |  |
| Coda Catabolyst | Partial Reload Impact | projectile | multiplicative | assumed A | checklist L492 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks |  |
| Coda Catabolyst | Partial Reload Explosion | explosion of Partial Reload Impact (projectile) | none | stated S2 | G1 |  |
| Coda Catabolyst | Reload From Empty Impact | projectile | multiplicative | assumed A | checklist L492 tested "Multiplicative"; whole-weapon entry, 3 candidate attacks |  |
| Coda Catabolyst | Reload From Empty Explosion | explosion of Reload From Empty Impact (projectile) | none | stated S2 | G1 |  |
| Coda Pox | Spore Impact | projectile | additive | assumed A | checklist L494 not tested "Likely Additive" |  |
| Coda Pox | Poison Cloud | cloud of Spore Impact (projectile) | additive | stated S2 | G3 |  |
| Coda Tysis | Normal Attack | projectile | additive | assumed A | checklist L496 not tested "Likely Additive" |  |
| Coda Tysis | Corrosive DoT | lingering damage of Normal Attack | none | assumed A | lingering damage, no entry; Tysis row note "Does not affect DoT" |  |
| Corecracker | Normal Attack | projectile | additive | tested T1 | CAT L772 "Normal Attack": Adding, 550 -> 550 (100%) |  |
| Corecracker | Alt-Fire | projectile | multiplicative | tested T1 | CAT L774 "Alt-Fire Direct Hit": Multiplying, 75 -> 75 (100%) | also PAGE Corecracker_(Weapon) L31 "Galvanized Shot is multiplicative to base damage sources on direct hits in alt fire." |
| Corecracker | Alt-Fire Radial Attack | explosion of Alt-Fire (projectile) | none | stated S2 | G1 |  |
| Cyanex | Projectile Impact | projectile | multiplicative | tested T1 | CAT L439 "Projectile Impact": Multiplying, 50 -> 50 (100%) | also SHEET rev 2611450 (2024-03-24) "Projectile Impact": "Multiplicative"; also PAGE Cyanex L49 "Galvanized Shot is multiplicative to base damage sources on direct hits in both firing modes."; also checklist L498 tested "Multiplicative", whole-weapon entry |
| Cyanex | Projectile Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Cyanex | Burst Mode | projectile | multiplicative | tested T1 | CAT L441 "Burst Mode": Multiplying, 72 -> 72 (100%) | also SHEET rev 2611450 (2024-03-24) "Burst Mode": "Multiplicative"; also PAGE Cyanex L49 "Galvanized Shot is multiplicative to base damage sources on direct hits in both firing modes."; also checklist L498 tested "Multiplicative", whole-weapon entry |
| Cycron | Normal Attack | beam | additive | tested T5 | checklist L500 tested "Additive" |  |
| Despair | Normal Attack | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Normal Attack": Adding, 58 -> 58 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L502 tested "Additive", whole-weapon entry |
| Despair | Incarnon Form | projectile | additive, 100% or 50% | tested T1 | CAT L443 "Incarnon Form": Adding, 60 or 120 (with Evolution II Perk 2) -> 60 (100% or 50%) | also checklist L502 tested "Additive", whole-weapon entry |
| Despair | Incarnon Form Radial Attack | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Detron | Normal Attack | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Normal Attack": Adding, 40 -> 40 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L504 tested "Additive" |
| Dex Furis | Normal Attack | hit-scan | additive | tested T5 | checklist L506 tested "Additive" |  |
| Dex Pixia | Normal Attack | hit-scan | additive | tested T5 | checklist L1267 tested "Additive" |  |
| Dex Pixia Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L1267 tested "Additive" |  |
| Dual Cestra | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L508 tested "Additive" |
| Dual Coda Torxica | Normal Attack | hit-scan | additive | assumed A | checklist L510 not tested "Likely Additive" |  |
| Dual Toxocyst | Normal Attack | hit-scan | additive | assumed A | checklist L512 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Dual Toxocyst | Incarnon Form | hit-scan | additive, 100% or 56% | tested T1 | CAT L451 "Incarnon Form": Adding, 75 or 135 (with Evolution II Perk 1) -> 75 (100% or 56%) | also PAGE Dual_Toxocyst_Incarnon_Genesis L59 "Like all additive Damage per Status Type effects, this bonus does not apply to the 60 bonus damage provided by this evolution, making the bonus about 45% less effective t"; also checklist L512 tested "Additive", whole-weapon entry; the CO page types this attack "projectile", the data module "Hit-Scan" |
| EFV-8 Mars | Normal Attack | hit-scan | additive | assumed A | checklist L514 not tested "Likely Additive" |  |
| EFV-8 Mars | Alt-Fire | projectile | additive | assumed A | checklist L514 not tested "Likely Additive" | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| EFV-8 Mars | Alt-Fire AoE | explosion of Alt-Fire (projectile) | none | stated S2 | G1 |  |
| Embolist | Normal Attack | beam | additive | tested T4 | checklist L516 tested "Additive, Vile Discharge is Multiplicative" (wording names this mode) |  |
| Embolist | Vile Discharge projectile (mod) | projectile (not in data module) | multiplicative | tested T4 | checklist L516 tested "Additive, Vile Discharge is Multiplicative" (wording names this mode) | also PAGE Embolist L51 "Galvanized Shot is multiplicative to base damage sources on direct hits from alt-fire if using Vile Discharge." |
| Epitaph | Charged Shot | projectile | multiplicative | tested T1 | CAT L453 "Charged Shot": Multiplying, 300 -> 300 (100%) | also SHEET rev 2611450 (2024-03-24) "Charged Shot": "Multiplicative"; also PAGE Epitaph L64 "Galvanized Shot and other GunCO effects are multiplicative to base damage sources on direct hits in both firing modes."; also checklist L518 tested "Multiplicative", whole-weapon entry |
| Epitaph | Uncharged Direct Hit | projectile | multiplicative | tested T1 | CAT L455 "Uncharged Direct Hit": Multiplying, 100 -> 100 (100%) | also SHEET rev 2611450 (2024-03-24) "Uncharged Direct Hit": "Multiplicative"; also PAGE Epitaph L64 "Galvanized Shot and other GunCO effects are multiplicative to base damage sources on direct hits in both firing modes."; also checklist L518 tested "Multiplicative", whole-weapon entry |
| Epitaph | Uncharged AoE | explosion of Uncharged Direct Hit (projectile) | none | stated S2 | G1 |  |
| Epitaph Prime | Charged Shot | projectile | multiplicative | stated S1 | PAGE Epitaph_Prime L56 "Galvanized Shot is multiplicative to base damage sources on direct hits in both firing modes." | also checklist L520 tested "Multiplicative", whole-weapon entry |
| Epitaph Prime | Uncharged Direct Hit | projectile | multiplicative | stated S1 | PAGE Epitaph_Prime L56 "Galvanized Shot is multiplicative to base damage sources on direct hits in both firing modes." | also checklist L520 tested "Multiplicative", whole-weapon entry |
| Epitaph Prime | Uncharged AoE | explosion of Uncharged Direct Hit (projectile) | none | stated S2 | G1 |  |
| Euphona Prime | Slug | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Slug": Adding, 325 -> 325 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Slug": "Works"; also checklist L522 tested "Additive", whole-weapon entry |
| Euphona Prime | Buckshot | hit-scan | additive | assumed A | checklist L522 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Furis | Normal Attack | hit-scan | additive | assumed A | checklist L524 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Furis | Incarnon Form | beam | additive, 100% or 78% | tested T1 | CAT L457 "Incarnon Form": Adding, 100 or 128 (with Evolution II) -> 100 (100% or 78%) | also checklist L524 tested "Additive", whole-weapon entry; the CO page types this attack "projectile", the data module "Hit-Scan" |
| Fusilai | Full Auto Mode | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Full Auto Mode": "Works" | also checklist L526 tested "Additive", whole-weapon entry |
| Fusilai | Semi-Auto Mode | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Semi-Auto Mode": "Works" | also checklist L526 tested "Additive", whole-weapon entry |
| Gammacor | Normal Attack | beam | additive | assumed A | checklist L528 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Gammacor | Incarnon Form | projectile | additive | assumed A | checklist L528 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Gammacor | Incarnon Form Radial Attack | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Gaze (Secondary) | Normal Attack | beam | additive | tested T5 | checklist L1219 tested "Additive" |  |
| Glory | Normal Attack | area, no parent | none | tested T5 | checklist L1263 tested "No Effect" | also PAGE Glory L42 "Galvanized Shot's damage per status type has no effect on the explosion." |
| Glory | Alternate Fire | area, no parent | none | tested T5 | checklist L1263 tested "No Effect" | also PAGE Glory L42 "Galvanized Shot's damage per status type has no effect on the explosion." |
| Grimoire | Normal Attack | projectile | additive | stated S1 | PAGE Grimoire L74 "The main projectile of the primary fire mode works at the expected value, but the radial effect is not affected at all." |  |
| Grimoire | Normal Radial Attack | explosion of Normal Attack (projectile) | none | stated S1 | PAGE Grimoire L55 "Alt-Fire and the radial effect of the primary attack do not receive any damage bonus from Galvanized Shot." |  |
| Grimoire | Active Attack | projectile | none | stated S1 | PAGE Grimoire L55 "Alt-Fire and the radial effect of the primary attack do not receive any damage bonus from Galvanized Shot." |  |
| Grimoire | Active Radial Attack | explosion of Active Attack (projectile) | none | stated S1 | PAGE Grimoire L55 "Alt-Fire and the radial effect of the primary attack do not receive any damage bonus from Galvanized Shot." |  |
| Hikou | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L532 tested "Additive" |
| Hikou Prime | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L534 tested "Additive" |
| Hystrix | Poison Quill | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Poison Quill": "Works" | also checklist L536 tested "Additive", whole-weapon entry |
| Hystrix | Fire Quill | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Fire Quill": "Works" | also checklist L536 tested "Additive", whole-weapon entry |
| Hystrix | Electric Quill | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Electric Quill": "Works" | also checklist L536 tested "Additive", whole-weapon entry |
| Hystrix | Ice Quill | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Ice Quill": "Works" | also checklist L536 tested "Additive", whole-weapon entry |
| Hystrix Prime | Poison Quill | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Poison Quill": "Works" | also checklist L538 tested "Additive", whole-weapon entry |
| Hystrix Prime | Fire Quill | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Fire Quill": "Works" | also checklist L538 tested "Additive", whole-weapon entry |
| Hystrix Prime | Electric Quill | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Electric Quill": "Works" | also checklist L538 tested "Additive", whole-weapon entry |
| Hystrix Prime | Ice Quill | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Ice Quill": "Works" | also checklist L538 tested "Additive", whole-weapon entry |
| Knell | Normal Attack | hit-scan | additive | tested T5 | checklist L540 tested "Additive" |  |
| Knell Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L542 tested "Additive" |  |
| Kohmak | Single Pellet | hit-scan | additive | assumed A | checklist L544 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Kohmak | Fully Spooled | hit-scan | additive | assumed A | checklist L544 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Kompressa | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L546 tested "Additive" |
| Kompressa | Explosion | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Kompressa Prime | Normal Attack | projectile | additive | assumed A | checklist L548 not tested "Likely Additive" |  |
| Kompressa Prime | Explosion | explosion of Normal Attack (projectile) | none | tested T1 | CAT L459 "Explosion": N/A, 184 -> 0 (0%) |  |
| Kraken | Normal Attack | hit-scan | additive | tested T5 | checklist L550 tested "Additive" |  |
| Kulstar | Rocket Impact | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Rocket Impact": Adding, 200 -> 200 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Rocket Impact": "Works"; also checklist L552 tested "Additive", whole-weapon entry |
| Kulstar | Rocket Explosion | explosion of Rocket Impact (projectile) | none | stated S2 | G1 |  |
| Kulstar | Cluster Bombs | projectile, child of Rocket Impact | additive, 257% | tested T1 | CAT L461 "Cluster Bombs": Adding, 75 -> 200 (257%) | also checklist L552 tested "Additive", whole-weapon entry |
| Kulstar | Cluster Bomb Explosion | explosion of Cluster Bombs (projectile) | none | stated S2 | G1 |  |
| Kunai | Normal Attack | projectile | additive | tested T1 | CAT L463 "Normal Attack": Adding, 46 -> 46 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L554 tested "Additive, Incarnon is Multiplicative" (wording names this mode) |
| Kunai | Incarnon Form | projectile | multiplicative | tested T1 | CAT L465 "Incarnon Form": Multiplying, 40 -> 40 (100%) | also checklist L554 tested "Additive, Incarnon is Multiplicative" (wording names this mode); catalogue note: "CO-bonus DOES use base damage increase Evolution; does not factor +200% (3x) bonus vs <50% hp targets, effectively additive with it" (added by verifier) |
| Kuva Brakk | Normal Attack | hit-scan | additive | assumed A | checklist L556 not tested "Likely Additive" |  |
| Kuva Kraken | Normal Attack | hit-scan | additive | assumed A | checklist L558 not tested "Likely Additive" |  |
| Kuva Kraken | Alt-Fire | hit-scan | additive | assumed A | checklist L558 not tested "Likely Additive" |  |
| Kuva Nukor | Normal Attack | beam | additive | assumed A | checklist L560 not tested "Likely Additive" |  |
| Kuva Seer | Projectile Impact | projectile | multiplicative | tested T1 | CAT L483 "Projectile Impact": Multiplying, 131 -> 131 (100%) | also SHEET rev 2611450 (2024-03-24) "Projectile Impact": "Multiplicative"; also checklist L562 tested "Multiplicative"; also PAGE Kuva_Seer L45 "Galvanized Shot is multiplicative to base damage sources on direct hits." |
| Kuva Seer | Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Kuva Twin Stubbas | Normal Attack | hit-scan | additive | tested T5 | checklist L564 tested "Additive" |  |
| Laetum | Normal Attack | projectile | additive | tested T1 | CAT L469 "Normal Attack": Adding, 160 -> 160 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L566 tested "Additive", whole-weapon entry |
| Laetum | Incarnon Form | projectile | additive | tested T1 | CAT L471 "Incarnon Form": Adding, 100 -> 100 (100%) | also SHEET rev 2611450 (2024-03-24) "Incarnon Form": "Works"; also checklist L566 tested "Additive", whole-weapon entry |
| Laetum | Auto Radial Attack | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Lato | Normal Attack | hit-scan | additive | assumed A | checklist L568 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Lato | Incarnon Form | hit-scan | additive | assumed A | checklist L568 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Lato Prime | Normal Attack | hit-scan | additive | assumed A | checklist L570 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Lato Prime | Incarnon Form | hit-scan | additive | assumed A | checklist L570 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Lato Vandal | Normal Attack | hit-scan | additive | assumed A | checklist L572 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Lato Vandal | Incarnon Form | hit-scan | additive, 100% or 87% | tested T1 | CAT L473 "Incarnon Form": Adding, 152 or 174 (with Evolution II Perk 1) -> 152 (100% or 87%) | also checklist L572 tested "Additive", whole-weapon entry; the CO page types this attack "projectile", the data module "Hit-Scan"; PAGE Lato_Incarnon_Genesis L127 "Galvanized Shot ignores the base damage value of both Evolution II perks." (added by verifier) |
| Lex | Normal Attack | hit-scan | additive | assumed A | checklist L574 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Lex | Incarnon Form | projectile | additive | assumed A | checklist L574 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Lex Prime | Normal Attack | hit-scan | additive | assumed A | checklist L576 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Lex Prime | Incarnon Form | projectile | additive, 100% or 98% | tested T1 | CAT L475 "Incarnon Form": Adding, 1200 or 1220 (with Evolution II) -> 1200 (100% or 98%) | also checklist L576 tested "Additive", whole-weapon entry |
| Magnus | Normal Attack | hit-scan | additive | tested T5 | checklist L578 tested "Additive" |  |
| Magnus Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L580 tested "Additive" |  |
| Mara Detron | Normal Attack | projectile | additive | tested T1 | CAT L445 "Normal Attack": Adding, 40 -> 40 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L582 tested "Additive" |
| Marelok | Normal Attack | hit-scan | additive | tested T5 | checklist L584 tested "Additive" |  |
| Mk1-Furis | Normal Attack | hit-scan | additive | assumed A | checklist L586 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Mk1-Furis | Incarnon Form | beam | additive | assumed A | checklist L586 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Mk1-Kunai | Normal Attack | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Normal Attack": Adding, 40 -> 40 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L588 tested "Additive, Incarnon is Multiplicative" (wording names this mode) |
| Mk1-Kunai | Incarnon Form | projectile | multiplicative | tested T1 | CAT L467 "Incarnon Form": Multiplying, 24 -> 24 (100%) | also checklist L588 tested "Additive, Incarnon is Multiplicative" (wording names this mode); catalogue note: "CO-bonus DOES use base damage increase Evolution; does not factor +200% (3x) bonus vs <50% hp targets, effectively additive with it" (added by verifier) |
| Noctua | Normal Attack | projectile | additive, 80% | tested T1 | CAT L776 "Normal Attack": Adding, 250 -> 200 (80%) | also checklist L1259 tested "Additive", whole-weapon entry |
| Noctua | Active Attack | projectile | additive, 91% | tested T1 | CAT L778 "Active Attack": Adding, 2750 -> 2500 (91%) | also checklist L1259 tested "Additive", whole-weapon entry |
| Noctua | Final Verse Wordwarden | projectile (not in data module) | additive, 160% | tested T1 | CAT L780 "Final Verse Wordwarden": Adding, 125 -> 200 (160%) |  |
| Nukor | Normal Attack | beam | additive | tested T5 | checklist L590 tested "Additive" |  |
| Ocucor | Normal Attack | beam | additive | tested T5 | checklist L592 tested "Additive" |  |
| Onos | Normal Attack | projectile | multiplicative | stated S1 | PAGE Onos L160 "Galvanized Shot is multiplicative to base damage sources on direct hits from primary fire." | also checklist L594 tested "Multiplicative", whole-weapon entry |
| Onos | Incarnon Form Held Damage | projectile | **open**: additive by the page default (G4), multiplicative by the checklist entry | assumed A | checklist L594 tested "Multiplicative"; whole-weapon entry, 4 candidate attacks | was "additive" (corrected by verifier): the catalogue or weapon page names another attack as the multiplicative one, which does not say what this one does |
| Onos | Incarnon Form Charge Attack | hit-scan | additive | assumed A | checklist L594 tested "Multiplicative"; whole-weapon entry, 4 candidate attacks |  |
| Onos | Incarnon Form Charge Radial Attack | explosion of Incarnon Form Charge Attack (hit-scan) | additive, direct target only; 200% if it uses the parent base (computed) | stated S2 | G2 | also checklist L594 tested "Multiplicative", whole-weapon entry |
| Pandero | Normal Attack | hit-scan | additive | assumed A | checklist L596 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Pandero | Alt-Fire | hit-scan | additive | assumed A | checklist L596 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Pandero Prime | Normal Attack | hit-scan | additive | assumed A | checklist L598 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Pandero Prime | Alt-Fire | hit-scan (no ShotType in data) | additive | assumed A | checklist L598 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Plinx | Normal Attack | hit-scan | additive | tested T5 | checklist L600 tested "Additive" |  |
| Pox | Spore Impact | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Spore Impact": Adding, 50 -> 50 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Spore Impact": "Works"; also checklist L602 tested "Additive" |
| Pox | Poison Cloud | cloud of Spore Impact (projectile) | additive, 250% | tested T1 | CAT L479 "Poison Cloud": Adding, 20 -> 50 (250%) |  |
| Prisma Angstrum | Single Rocket Impact | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Single Rocket Impact": Adding, 200 -> 200 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Single Rocket Impact": "Works"; also checklist L604 tested "Additive, Incarnon is Multiplicative" (wording names this mode) |
| Prisma Angstrum | Single Rocket Explosion | explosion of Single Rocket Impact (projectile) | none | stated S2 | G1 |  |
| Prisma Angstrum | Incarnon Form | projectile | multiplicative | tested T1 | CAT L405 "Incarnon Form": Multiplying, 30 -> 30 (100%) | row values are of another variant or contain a perk (data: 50); also checklist L604 tested "Additive, Incarnon is Multiplicative" (wording names this mode) |
| Prisma Twin Gremlins | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L606 tested "Additive" |
| Pyrana | Normal Attack | hit-scan | additive | tested T5 | checklist L608 tested "Additive" |  |
| Pyrana Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L610 tested "Additive" |  |
| Quatz | Auto | hit-scan | additive | assumed A | checklist L612 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Quatz | Burst | hit-scan | additive | assumed A | checklist L612 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Rakta Ballistica | Burst Shot | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Burst Shot": Adding, 75 -> 75 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Burst Shot": "Works"; also checklist L614 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Rakta Ballistica | Charged Shot | projectile | additive, 25% | tested T1 | CAT L419 "Charged Shot": Adding, 300 -> 75 (25%) | also SHEET rev 2611450 (2024-03-24) "Charged Shot": "Uses Quick Shot"; also checklist L614 tested "Additive, but bonus only applies to uncharged (base) damage" (wording names this mode) |
| Rakta Ballistica | Incarnon Form | projectile | additive | assumed A | checklist L614 tested "Additive, but bonus only applies to uncharged (base) damage"; entry does not mention this attack |  |
| Rattleguts (Secondary) | Normal Attack | hit-scan | additive | tested T5 | checklist L1223 tested "Additive" |  |
| Regulators | Normal Attack | hit-scan | additive | tested T5 | checklist L1265 tested "Additive" |  |
| Regulators Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L1265 tested "Additive" |  |
| Riot-848 | Normal Attack | projectile | additive | assumed A | checklist L616 not tested "Likely Additive" | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Riot-848 | Radial Attack | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Sagek Prime | Normal Attack | hit-scan | additive | assumed A | checklist L618 not tested "Likely Additive" |  |
| Sancti Castanas | Mid-Flight Detonation | projectile | none | tested T1 | CAT L425 "Mid-Flight Detonation": N/A, 300 -> 0 (0%) | DISPUTED, other source says additive: checklist L620 tested "Additive"; the CO page types this attack "area", the data module "Projectile" |
| Sancti Castanas | Embedded Detonation | explosion of Mid-Flight Detonation (projectile) | none | tested T1 | CAT L427 "Embedded Detonation": N/A, 300 -> 0 (0%) | DISPUTED: checklist L620 tested "Additive" |
| Scyotid | Auto | projectile | additive | assumed A | G4 |  |
| Scyotid | Semi | area, own trigger, no parent (AC-72) | none | tested T1 | CAT L499 "Semi": Does not apply, 320 -> 0 (0%) | the CO page types this attack "projectile", the data module "AoE"; the alternate fire, a thrown snare whose damage no mod affects (`Scyotid` L10); was listed as an explosion of Auto (corrected by verifier) |
| Secura Dual Cestra | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L624 tested "Additive" |
| Seer | Normal Attack | projectile | multiplicative | tested T1 | CAT L481 "Normal Attack": Multiplying, 101.01 -> 101.01 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Multiplicative"; also checklist L626 tested "Multiplicative"; also PAGE Seer L34 "Galvanized Shot is multiplicative to base damage sources on direct hits." |
| Sepulcrum | Primary-Fire | projectile | multiplicative | tested T1 | CAT L485 "Primary-Fire": Multiplying, 48 -> 48 (100%) | also SHEET rev 2611450 (2024-03-24) "Primary-Fire": "Multiplicative"; also PAGE Sepulcrum L58 "Galvanized Shot is multiplicative to base damage sources on direct hits in both firing modes."; also checklist L628 tested "Multiplicative", whole-weapon entry |
| Sepulcrum | Radial Attack | explosion of Primary-Fire (projectile) | none | stated S2 | G1 |  |
| Sepulcrum | Lock-On Mode | projectile | multiplicative | tested T1 | CAT L487 "Lock-On Mode": Multiplying, 96 -> 96 (100%) | also SHEET rev 2611450 (2024-03-24) "Lock-On Mode": "Multiplicative"; also PAGE Sepulcrum L58 "Galvanized Shot is multiplicative to base damage sources on direct hits in both firing modes."; also checklist L628 tested "Multiplicative", whole-weapon entry |
| Sepulcrum | Lock-On Radial Attack | explosion of Lock-On Mode (projectile) | none | stated S2 | G1 |  |
| Sicarus | Normal Attack | hit-scan | additive | assumed A | checklist L630 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Sicarus | Incarnon Form | hit-scan | additive | assumed A | checklist L630 tested "Additive"; whole-weapon entry, 2 candidate attacks | PAGE Sicarus_Incarnon_Genesis L125: the base damage from Feigned Retreat and King's Gambit "is not taken into account for the damage bonus of Galvanized Shot" (added by verifier) |
| Sicarus Prime | Normal Attack | hit-scan | additive | assumed A | checklist L632 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Sicarus Prime | Incarnon Form | hit-scan | additive | assumed A | checklist L632 tested "Additive"; whole-weapon entry, 2 candidate attacks | PAGE Sicarus_Incarnon_Genesis L125: the base damage from Feigned Retreat and King's Gambit "is not taken into account for the damage bonus of Galvanized Shot" (added by verifier) |
| Sonicor | Projectile Impact | projectile | none | tested T1 | CAT L489 "Projectile Impact": N/A, 150 -> 0 (0%) | also CAT L501 "Projectile Wave": Does not apply, 150 -> 0 (0%); also SHEET rev 2611450 (2024-03-24) "Projectile Impact": "Doesn't Work"; also checklist L634 tested "No Effect" |
| Sonicor | Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Spectra | Normal Attack | beam | additive | tested T5 | checklist L636 tested "Additive" |  |
| Spectra Vandal | Normal Attack | beam | additive | tested T5 | checklist L638 tested "Additive" |  |
| Spira | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L640 tested "Additive" |
| Spira Prime | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L642 tested "Additive" |
| Sporelacer (Secondary) | Normal Attack | projectile | additive, 63% | tested T1 | CAT L491 "Normal Attack": Adding, 90.5 -> 57 (63%) | also checklist L1227 tested "Additive", whole-weapon entry |
| Sporelacer (Secondary) | Explosion | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Sporelacer (Secondary) | Bomblet Impact | projectile, child of Normal Attack | additive, 633% | tested T1 | CAT L493 "Bomblet Impact": Adding, 9 -> 57 (633%) | also checklist L1227 tested "Additive", whole-weapon entry |
| Sporelacer (Secondary) | Bomblet Explosion | explosion of Bomblet Impact (projectile) | none | stated S2 | G1 |  |
| Staticor | Uncharged Projectile | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Uncharged Projectile": Adding, 44 -> 44 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Uncharged Projectile": "Works"; also checklist L644 tested "Additive", whole-weapon entry |
| Staticor | Uncharged Explosion | explosion of Uncharged Projectile (projectile) | none | stated S2 | G1 |  |
| Staticor | Fully Charged Projectile | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Fully Charged Projectile": Adding, 44 -> 44 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Fully Charged Projectile": "Works"; also checklist L644 tested "Additive", whole-weapon entry |
| Staticor | Fully Charged Explosion | explosion of Fully Charged Projectile (projectile) | none | stated S2 | G1 |  |
| Stubba | Normal Attack | hit-scan | additive | tested T5 | checklist L646 tested "Additive" |  |
| Stug | Blob Embed | area, no parent | none | tested T1 | CAT L495 "Blob Embed": N/A, 4 -> 0 (0%) | also SHEET rev 2611450 (2024-03-24) "Blob Impact": "Doesn't Work"; also checklist L648 tested "No Effect"; the CO page types this attack "projectile", the data module "AoE" |
| Stug | Blob Explosion | explosion of Blob Embed (area) | none | tested T5 | checklist L648 tested "No Effect" |  |
| Stug | Incarnon Form Blob Embed | area, no parent | none | tested T1 | CAT L497 "Incarnon Form Blob Embed": Does not apply, 50 -> 0 (0%) | also checklist L648 tested "No Effect"; the CO page types this attack "projectile", the data module "AoE" |
| Stug | Incarnon Form Blob Explosion | explosion of Incarnon Form Blob Embed (area) | none | tested T5 | checklist L648 tested "No Effect" |  |
| Stug | Incarnon Form Bounce Explosion | explosion of Incarnon Form Blob Embed (area) | none | tested T5 | checklist L648 tested "No Effect" |  |
| Synoid Gammacor | Normal Attack | beam | additive | assumed A | checklist L650 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Synoid Gammacor | Incarnon Form | projectile | additive | assumed A | checklist L650 tested "Additive"; whole-weapon entry, 2 candidate attacks | the checklist types this weapon "Hitscan" without "Projectile", so its entry may not have considered this attack (added by verifier) |
| Synoid Gammacor | Incarnon Form Radial Attack | explosion of Incarnon Form (projectile) | none | stated S2 | G1 |  |
| Talons | Mid-Flight Detonation | area, no parent | additive | assumed A | checklist L652 tested "Additive"; both attacks of the weapon are explosions in the data, which the CO page excludes |  |
| Talons | Embedded Detonation | area, no parent | additive | assumed A | checklist L652 tested "Additive"; both attacks of the weapon are explosions in the data, which the CO page excludes |  |
| Telos Akbolto | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L654 tested "Additive" |
| Tenet Cycron | Normal Attack | beam | additive | assumed A | checklist L656 not tested "Likely Additive" |  |
| Tenet Detron | Normal Attack | projectile | additive | tested T1 | CAT L447 "Normal Attack": Adding, 26 -> 26 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L658 tested "Additive", whole-weapon entry; catalogue note: "Only 65% effective on projectiles created by Multishot" (added by verifier) |
| Tenet Detron | Burst Shot | projectile | additive | tested T1 | CAT L449 "Burst Shot": Adding, 26 -> 26 (100%) | also SHEET rev 2611450 (2024-03-24) "Burst Shot": "Works"; also checklist L658 tested "Additive", whole-weapon entry |
| Tenet Diplos | Normal Attack | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Normal Attack": Adding, 28 -> 28 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L660 tested "Additive", whole-weapon entry |
| Tenet Diplos | Lock-on Mode | projectile | multiplicative | tested T1 | CAT L503 "Lock-on Mode": Multiplying, 28 -> 28 (100%) | also SHEET rev 2611450 (2024-03-24) "Lock-on Mode": "Multiplicative"; also PAGE Tenet_Diplos L51 "Galvanized Shot is multiplicative to base damage sources on direct hits from lock-on mode."; also checklist L660 tested "Additive", whole-weapon entry |
| Tenet Plinx | Semi-Auto | hit-scan | additive | assumed A | checklist L662 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks |  |
| Tenet Plinx | Alt-Fire | projectile | multiplicative | tested T1 | CAT L477 "Alt-Fire": Multiplying, 1000 -> 1000 (100%) | also SHEET rev 2611450 (2024-03-24) "Alt Fire Impact": "Multiplicative"; also PAGE Tenet_Plinx L52 "Galvanized Shot is multiplicative to base damage sources on direct hits from alt-fire."; also checklist L662 tested "Multiplicative", whole-weapon entry |
| Tenet Plinx | Alt-Fire AoE | explosion of Alt-Fire (projectile) | none | stated S2 | G1 |  |
| Tenet Spirex | Slug Impact | projectile | multiplicative | tested T1 | CAT L505 "Slug Impact": Multiplying, 120 -> 120 (100%) | also SHEET rev 2611450 (2024-03-24) "Slug Impact": "Multiplicative"; also checklist L664 tested "Multiplicative"; also PAGE Tenet_Spirex L44 "Galvanized Shot is multiplicative to base damage sources on direct hits." |
| Tenet Spirex | Explosion | explosion of Slug Impact (projectile) | none | stated S2 | G1 |  |
| Tombfinger (Secondary) | Normal Attack | projectile | multiplicative | tested T1 | CAT L507 "Normal Attack": Multiplying, 18 -> 18 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Multiplicative"; also checklist L1231 tested "Multiplicative"; also PAGE Tombfinger L80 "Galvanized Aptitude and Galvanized Shot are multiplicative to base damage sources on direct hits." |
| Tombfinger (Secondary) | Explosion | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Twin Grakatas | Normal Attack | hit-scan | additive | tested T5 | checklist L666 tested "Additive" |  |
| Twin Gremlins | Normal Attack | projectile | additive | tested T3 | SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works" | also checklist L668 tested "Additive" |
| Twin Kohmak | Single Pellet | hit-scan | additive | assumed A | checklist L670 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Twin Kohmak | Fully Spooled | hit-scan | additive | assumed A | checklist L670 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Twin Rogga | Normal Attack | hit-scan | additive | tested T5 | checklist L672 tested "Additive" |  |
| Twin Vipers | Normal Attack | hit-scan | additive | tested T5 | checklist L674 tested "Additive" |  |
| Twin Vipers Wraith | Normal Attack | hit-scan | additive | tested T5 | checklist L676 tested "Additive" |  |
| Tysis | Normal Attack | projectile | additive | tested T1 | CAT L509 "Normal Attack": Adding, 49 -> 49 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L678 tested "Additive" |
| Tysis | Corrosive DoT | lingering damage of Normal Attack | none | assumed A | lingering damage, no entry; Tysis row note "Does not affect DoT" |  |
| Vasto | Normal Attack | hit-scan | additive | assumed A | checklist L680 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Vasto | Incarnon Form | hit-scan | additive | assumed A | checklist L680 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Vasto Prime | Normal Attack | hit-scan | additive | assumed A | checklist L682 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Vasto Prime | Incarnon Form | hit-scan | additive, 100% or 74% | tested T1 | CAT L511 "Incarnon Form": Adding, 420 or 564 (with Evolution II Perk 2) -> 420 (100% or 74%) | also checklist L682 tested "Additive", whole-weapon entry; the CO page types this attack "projectile", the data module "Hit-Scan" |
| Vaykor Marelok | Normal Attack | hit-scan | additive | tested T5 | checklist L684 tested "Additive" |  |
| Velox | Normal Attack | hit-scan | additive | tested T5 | checklist L686 tested "Additive" |  |
| Velox Prime | Normal Attack | hit-scan | additive | tested T5 | checklist L688 tested "Additive" |  |
| Vermisplicer (Secondary) | Normal Attack | beam | additive | tested T5 | checklist L1235 tested "Additive" |  |
| Vesper 77 | Normal Attack | hit-scan | additive | assumed A | checklist L690 not tested "Likely Additive" |  |
| Viper | Normal Attack | hit-scan | additive | tested T5 | checklist L692 tested "Additive" |  |
| Viper Wraith | Normal Attack | hit-scan | additive | tested T5 | checklist L694 tested "Additive" |  |
| Zakti | Dart Impact | projectile | multiplicative | tested T1 | CAT L513 "Dart Impact": Multiplying, 30 -> 30 (100%) | also SHEET rev 2611450 (2024-03-24) "Dart Impact": "Multiplicative"; also checklist L696 tested "Multiplicative"; also PAGE Zakti L64 "Galvanized Shot is multiplicative to base damage sources on direct hits." |
| Zakti | Gas Cloud | explosion of Dart Impact (projectile) | none | stated S2 | G1 |  |
| Zakti Prime | Normal Attack | projectile | multiplicative | tested T1 | CAT L515 "Normal Attack": Multiplying, 30 -> 30 (100%) | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Multiplicative"; also checklist L698 tested "Multiplicative" |
| Zakti Prime | Gas Cloud | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Zylok | Normal Attack | hit-scan | additive | assumed A | checklist L700 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Zylok | Incarnon Form | hit-scan | additive | assumed A | checklist L700 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Zylok | Incarnon Form Radial Attack | explosion of Incarnon Form (hit-scan) | additive, 90% | tested T1 | CAT L517 "Incarnon Form Radial Attack": Adding, 776 -> 700 (90%) | row values are of another variant or contain a perk (data: 600); also checklist L700 tested "Additive", whole-weapon entry |
| Zylok Prime | Normal Attack | hit-scan | additive | assumed A | checklist L702 tested "Additive"; whole-weapon entry, 3 candidate attacks |  |
| Zylok Prime | Incarnon Form | hit-scan | additive, 100% or 94% | tested T1 | CAT L519 "Incarnon Form": Adding, 500 or 530 (with Evolution II) -> 500 (100% or 94%) | also checklist L702 tested "Additive", whole-weapon entry; the CO page types this attack "projectile", the data module "Hit-Scan" |
| Zylok Prime | Incarnon Form Radial Attack | explosion of Incarnon Form (hit-scan) | additive, 90% | tested T1 | CAT L517 "Incarnon Form Radial Attack": Adding, 776 -> 700 (90%) | row values are of another variant or contain a perk (data: 700); also checklist L702 tested "Additive", whole-weapon entry |
| Zymos | Normal Attack | projectile | additive | tested T2 | OLD-CAT rev 2717940 (2025-12-23) "Normal Attack": Adding, 23 -> 23 (100%); dropped as "normal" | also SHEET rev 2611450 (2024-03-24) "Normal Attack": "Works"; also checklist L704 tested "Additive, spores are Multiplicative" (wording names this mode) |
| Zymos | Radial Attack | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Zymos | Headshot Explosion | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Zymos | Homing Spore Contact | projectile, child of Headshot Explosion | multiplicative | tested T1 | CAT L521 "Homing Spore Contact": Multiplying, 23 -> 23 (100%) | also SHEET rev 2611450 (2024-03-24) "Homing Spore Contact": "Multiplicative"; also checklist L704 tested "Additive, spores are Multiplicative" (wording names this mode) |
| Zymos | Homing Spore Explosion | explosion of Homing Spore Contact (projectile) | none | stated S2 | G1 |  |

### 2.3 Arch-guns ("(Atmosphere)" is the record used outside Archwing missions)

102 rows.

| Weapon | Attack | Kind | CO result | Evidence | Source | Note |
|---|---|---|---|---|---|---|
| Arbucep | 1st Attack | projectile | multiplicative | assumed A | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Arbucep | 1st Attack Radial Attack | explosion of 1st Attack (projectile) | none | stated S2 | G1 | also atmosphere record: CAT row Arbucep, note "Does not apply to the 228 damage AoE" |
| Arbucep | 2nd Attack | projectile | multiplicative | assumed A | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Arbucep | 2nd Attack Radial Attack | explosion of 2nd Attack (projectile) | none | stated S2 | G1 | also atmosphere record: CAT row Arbucep, note "Does not apply to the 228 damage AoE" |
| Arbucep | 3rd Attack | projectile | multiplicative | assumed A | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Arbucep | 3rd Attack Radial Attack | explosion of 3rd Attack (projectile) | none | stated S2 | G1 | also atmosphere record: CAT row Arbucep, note "Does not apply to the 228 damage AoE" |
| Arbucep | 4th Attack | projectile | multiplicative | assumed A | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Arbucep | 4th Attack Radial Attack | explosion of 4th Attack (projectile) | none | stated S2 | G1 | also atmosphere record: CAT row Arbucep, note "Does not apply to the 228 damage AoE" |
| Arbucep | 5th Attack | projectile | multiplicative | assumed A | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Arbucep | 5th Attack Radial Attack | explosion of 5th Attack (projectile) | none | stated S2 | G1 | also atmosphere record: CAT row Arbucep, note "Does not apply to the 228 damage AoE" |
| Arbucep | 6th Attack | projectile | multiplicative | assumed A | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Arbucep | 6th Attack Radial Attack | explosion of 6th Attack (projectile) | none | stated S2 | G1 | also atmosphere record: CAT row Arbucep, note "Does not apply to the 228 damage AoE" |
| Arbucep (Atmosphere) | 1st Attack | projectile | multiplicative | tested T1 | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%) | also checklist L1167 tested "Multiplicative", whole-weapon entry |
| Arbucep (Atmosphere) | 1st Attack Radial Attack | explosion of 1st Attack (projectile) | none | tested T1 | CAT row Arbucep, note "Does not apply to the 228 damage AoE" |  |
| Arbucep (Atmosphere) | 2nd Attack | projectile | multiplicative | tested T1 | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%) | also checklist L1167 tested "Multiplicative", whole-weapon entry |
| Arbucep (Atmosphere) | 2nd Attack Radial Attack | explosion of 2nd Attack (projectile) | none | tested T1 | CAT row Arbucep, note "Does not apply to the 228 damage AoE" |  |
| Arbucep (Atmosphere) | 3rd Attack | projectile | multiplicative | tested T1 | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%) | also checklist L1167 tested "Multiplicative", whole-weapon entry |
| Arbucep (Atmosphere) | 3rd Attack Radial Attack | explosion of 3rd Attack (projectile) | none | tested T1 | CAT row Arbucep, note "Does not apply to the 228 damage AoE" |  |
| Arbucep (Atmosphere) | 4th Attack | projectile | multiplicative | tested T1 | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%) | also checklist L1167 tested "Multiplicative", whole-weapon entry |
| Arbucep (Atmosphere) | 4th Attack Radial Attack | explosion of 4th Attack (projectile) | none | tested T1 | CAT row Arbucep, note "Does not apply to the 228 damage AoE" |  |
| Arbucep (Atmosphere) | 5th Attack | projectile | multiplicative | tested T1 | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%) | also checklist L1167 tested "Multiplicative", whole-weapon entry |
| Arbucep (Atmosphere) | 5th Attack Radial Attack | explosion of 5th Attack (projectile) | none | tested T1 | CAT row Arbucep, note "Does not apply to the 228 damage AoE" |  |
| Arbucep (Atmosphere) | 6th Attack | projectile | multiplicative | tested T1 | CAT L737 "Direct Hit": Multiplying, no damage numbers (100%) | also checklist L1167 tested "Multiplicative", whole-weapon entry |
| Arbucep (Atmosphere) | 6th Attack Radial Attack | explosion of 6th Attack (projectile) | none | tested T1 | CAT row Arbucep, note "Does not apply to the 228 damage AoE" |  |
| Arquebex | Normal Attack | projectile | additive | assumed A | G4 |  |
| Arquebex | Radial Attack | explosion of Normal Attack (projectile) | none | stated S2 | G1 |  |
| Cortege | Held | beam | additive | assumed A | atmosphere record: checklist L1169 not tested "Likely Additive, alt-fire Multiplicative" |  |
| Cortege | Grenade Impact | projectile (no ShotType in data) | multiplicative | assumed A | atmosphere record: checklist L1169 not tested "Likely Additive, alt-fire Multiplicative" |  |
| Cortege | Radial Attack | explosion of Grenade Impact (projectile) | none | stated S2 | G1 | also atmosphere record: CO page, "Attacks That Don't Apply CO": "Projectile Explosion Radius" |
| Cortege (Atmosphere) | Held | beam | additive | assumed A | checklist L1169 not tested "Likely Additive, alt-fire Multiplicative" |  |
| Cortege (Atmosphere) | Grenade Impact | projectile (no ShotType in data) | multiplicative | assumed A | checklist L1169 not tested "Likely Additive, alt-fire Multiplicative" |  |
| Cortege (Atmosphere) | Radial Attack | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Corvas | Uncharged Shot | projectile | additive | assumed A | CAT L741 "Normal attack": Adding, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named | kind differs from the atmosphere record (hit-scan) |
| Corvas | Charged Shot | projectile | additive | assumed A | CAT L741 "Normal attack": Adding, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named | kind differs from the atmosphere record (hit-scan) |
| Corvas (Atmosphere) | Uncharged Shot | hit-scan | additive | tested T1 | CAT L741 "Normal attack": Adding, no damage numbers (100%) | also checklist L1171 tested "Additive", whole-weapon entry |
| Corvas (Atmosphere) | Charged Shot | hit-scan | additive | tested T1 | CAT L741 "Normal attack": Adding, no damage numbers (100%) | also checklist L1171 tested "Additive", whole-weapon entry |
| Corvas Prime | Uncharged Shot | projectile | multiplicative | assumed A | CAT L743 "Uncharged Shot": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Corvas Prime | Charged Shot | projectile | multiplicative | assumed A | CAT L745 "Charged Shot": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Corvas Prime (Atmosphere) | Uncharged Shot | projectile | multiplicative | tested T1 | CAT L743 "Uncharged Shot": Multiplying, no damage numbers (100%) | also checklist L1173 tested "Multiplicative", whole-weapon entry |
| Corvas Prime (Atmosphere) | Charged Shot | projectile | multiplicative | tested T1 | CAT L745 "Charged Shot": Multiplying, no damage numbers (100%) | also checklist L1173 tested "Multiplicative", whole-weapon entry |
| Cyngas | Normal Attack | projectile | additive | assumed A | G4 | kind differs from the atmosphere record (hit-scan) |
| Cyngas (Atmosphere) | Normal Attack | hit-scan | additive | tested T5 | checklist L1175 tested "Additive" |  |
| Dual Decurion | Normal Attack | projectile | additive | assumed A | G4 | kind differs from the atmosphere record (hit-scan) |
| Dual Decurion (Atmosphere) | Normal Attack | hit-scan | additive | tested T5 | checklist L1177 tested "Additive" |  |
| Fluctus | Normal Attack | projectile | additive | assumed A | CAT L747 "Normal Attack": Adding, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Fluctus (Atmosphere) | Normal Attack | projectile | additive | tested T1 | CAT L747 "Normal Attack": Adding, no damage numbers (100%) | also checklist L1179 tested "Additive" |
| Grattler | Projectile Impact | projectile | multiplicative | assumed A | CAT L749 "Projectile Impact": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Grattler | Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 | also atmosphere record: CO page, "Attacks That Don't Apply CO": "Projectile Explosion Radius" |
| Grattler (Atmosphere) | Projectile Impact | projectile | multiplicative | tested T1 | CAT L749 "Projectile Impact": Multiplying, no damage numbers (100%) | also checklist L1181 tested "Multiplicative" |
| Grattler (Atmosphere) | Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Imperator | Normal Attack | projectile | additive | assumed A | G4 | kind differs from the atmosphere record (hit-scan) |
| Imperator (Atmosphere) | Normal Attack | hit-scan | additive | tested T5 | checklist L1183 tested "Additive" |  |
| Imperator Vandal | Normal Attack | projectile | additive | assumed A | G4 | kind differs from the atmosphere record (hit-scan) |
| Imperator Vandal (Atmosphere) | Normal Attack | hit-scan | additive | tested T5 | checklist L1185 tested "Additive" |  |
| Kuva Ayanga | Grenade Impact | projectile | multiplicative | assumed A | CAT L739 "Grenade Impact": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Kuva Ayanga | Explosion | explosion of Grenade Impact (projectile) | none | stated S2 | G1 | also atmosphere record: CO page, "Attacks That Don't Apply CO": "Projectile Explosion Radius" |
| Kuva Ayanga (Atmosphere) | Grenade Impact | projectile | multiplicative | tested T1 | CAT L739 "Grenade Impact": Multiplying, no damage numbers (100%) | also checklist L1187 tested "Multiplicative" |
| Kuva Ayanga (Atmosphere) | Explosion | explosion of Grenade Impact (projectile) | none | stated S2 | G1 |  |
| Kuva Grattler | Projectile Impact | projectile | multiplicative | assumed A | atmosphere record: checklist L1189 not tested "Likely Multiplicative" |  |
| Kuva Grattler | Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 | also atmosphere record: CO page, "Attacks That Don't Apply CO": "Projectile Explosion Radius" |
| Kuva Grattler (Atmosphere) | Projectile Impact | projectile | multiplicative | assumed A | checklist L1189 not tested "Likely Multiplicative" |  |
| Kuva Grattler (Atmosphere) | Explosion | explosion of Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Larkspur | Normal Attack | beam | additive | assumed A | atmosphere record: checklist L1191 not tested "Likely Multiplicative" |  |
| Larkspur | Alt-Fire Projectile Impact | projectile | multiplicative | assumed A | atmosphere record: checklist L1191 not tested "Likely Multiplicative" |  |
| Larkspur | Explosion | explosion of Alt-Fire Projectile Impact (projectile) | none | stated S2 | G1 | also atmosphere record: CO page, "Attacks That Don't Apply CO": "Projectile Explosion Radius" |
| Larkspur (Atmosphere) | Normal Attack | beam | additive | assumed A | checklist L1191 not tested "Likely Multiplicative" |  |
| Larkspur (Atmosphere) | Alt-Fire Projectile Impact | projectile | multiplicative | assumed A | checklist L1191 not tested "Likely Multiplicative" |  |
| Larkspur (Atmosphere) | Explosion | explosion of Alt-Fire Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Larkspur Prime | Normal Attack | beam | additive | assumed A | atmosphere record: checklist L1193 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks |  |
| Larkspur Prime | Alt-Fire Projectile Impact | projectile | multiplicative | assumed A | CAT L751 "Alt-Fire Projectile Impact": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Larkspur Prime | Explosion | explosion of Alt-Fire Projectile Impact (projectile) | none | stated S2 | G1 | also atmosphere record: CO page, "Attacks That Don't Apply CO": "Projectile Explosion Radius" |
| Larkspur Prime (Atmosphere) | Normal Attack | beam | additive | assumed A | checklist L1193 tested "Multiplicative"; whole-weapon entry, 2 candidate attacks |  |
| Larkspur Prime (Atmosphere) | Alt-Fire Projectile Impact | projectile | multiplicative | tested T1 | CAT L751 "Alt-Fire Projectile Impact": Multiplying, no damage numbers (100%) | also checklist L1193 tested "Multiplicative", whole-weapon entry |
| Larkspur Prime (Atmosphere) | Explosion | explosion of Alt-Fire Projectile Impact (projectile) | none | stated S2 | G1 |  |
| Mandonel | Horizontal Spread | projectile | multiplicative | assumed A | CAT L753 "Horizontal Spread": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Mandonel | Charge | hit-scan | additive | assumed A | CAT L755 "Charge": Adding, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Mandonel (Atmosphere) | Horizontal Spread | projectile | multiplicative | tested T1 | CAT L753 "Horizontal Spread": Multiplying, no damage numbers (100%) | also checklist L1195 tested "Multiplicative, charged attack Additive" (wording names this mode) |
| Mandonel (Atmosphere) | Charge | hit-scan | additive | tested T1 | CAT L755 "Charge": Adding, no damage numbers (100%) | also checklist L1195 tested "Multiplicative, charged attack Additive" (wording names this mode) |
| Mausolon | Auto | hit-scan | additive | assumed A | atmosphere record: checklist L1197 tested "Multiplicative"; whole-weapon entry, 4 candidate attacks |  |
| Mausolon | Auto Radial Attack | explosion of Auto (hit-scan) | additive, direct target only; 250% if it uses the parent base (computed) | stated S2 | G2 | also CAT L757 "Auto Radial Attack": Adding, no damage numbers (250%); checklist section is "Archgun (Atmosphere)", space record not named |
| Mausolon | Charged Shot Laser | hit-scan | additive | assumed A | atmosphere record: checklist L1197 tested "Multiplicative"; whole-weapon entry, 4 candidate attacks |  |
| Mausolon | Charged Shot Explosion | explosion of Charged Shot Laser (hit-scan) | additive, direct target only; 33% if it uses the parent base (computed) | stated S2 | G2 | also CAT L759 "Charged Shot Explosion": Adding, no damage numbers (33%); checklist section is "Archgun (Atmosphere)", space record not named |
| Mausolon (Atmosphere) | Auto | hit-scan | additive | assumed A | checklist L1197 tested "Multiplicative"; whole-weapon entry, 4 candidate attacks |  |
| Mausolon (Atmosphere) | Auto Radial Attack | explosion of Auto (hit-scan) | additive, 250% | tested T1 | CAT L757 "Auto Radial Attack": Adding, no damage numbers (250%) | also checklist L1197 tested "Multiplicative", whole-weapon entry; DISPUTED: checklist L1197 tested "Multiplicative" |
| Mausolon (Atmosphere) | Charged Shot Laser | hit-scan | additive | assumed A | checklist L1197 tested "Multiplicative"; whole-weapon entry, 4 candidate attacks |  |
| Mausolon (Atmosphere) | Charged Shot Explosion | explosion of Charged Shot Laser (hit-scan) | additive, 33% | tested T1 | CAT L759 "Charged Shot Explosion": Adding, no damage numbers (33%) | also checklist L1197 tested "Multiplicative", whole-weapon entry; DISPUTED: checklist L1197 tested "Multiplicative" |
| Morgha | Auto-Burst | projectile | additive | assumed A | atmosphere record: checklist L1199 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Morgha | Auto Burst Explosion | explosion of Auto-Burst (projectile) | none | stated S2 | G1 |  |
| Morgha | Charged Shot | projectile (no ShotType in data) | additive | assumed A | atmosphere record: checklist L1199 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Morgha | Charged Shot Explosion | explosion of Charged Shot (projectile) | none | stated S2 | G1 | also atmosphere record: CO page, "Attacks That Don't Apply CO": "Projectile Explosion Radius" |
| Morgha (Atmosphere) | Auto-Burst | projectile | additive | assumed A | checklist L1199 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Morgha (Atmosphere) | Radial Attack | explosion of Auto-Burst (projectile) | none | stated S2 | G1 |  |
| Morgha (Atmosphere) | Charged Shot | projectile (no ShotType in data) | additive | assumed A | checklist L1199 tested "Additive"; whole-weapon entry, 2 candidate attacks |  |
| Morgha (Atmosphere) | Charged Shot Explosion | explosion of Charged Shot (projectile) | none | stated S2 | G1 |  |
| Phaedra | Normal Attack | projectile | additive | assumed A | G4 | kind differs from the atmosphere record (hit-scan) |
| Phaedra (Atmosphere) | Normal Attack | hit-scan | additive | tested T5 | checklist L1201 tested "Additive" |  |
| Prisma Dual Decurions | Normal Attack | projectile | additive | assumed A | G4 | kind differs from the atmosphere record (hit-scan) |
| Prisma Dual Decurions (Atmosphere) | Normal Attack | hit-scan | additive | tested T5 | checklist L1203 tested "Additive" |  |
| Velocitus | Uncharged Shot | projectile | multiplicative | assumed A | CAT L761 "Uncharged Shot": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Velocitus | Charged Shot | projectile | multiplicative | assumed A | CAT L763 "Charged Shot": Multiplying, no damage numbers (100%); checklist section is "Archgun (Atmosphere)", space record not named |  |
| Velocitus (Atmosphere) | Uncharged Shot | projectile | multiplicative | tested T1 | CAT L761 "Uncharged Shot": Multiplying, no damage numbers (100%) | also checklist L1205 tested "Multiplicative", whole-weapon entry |
| Velocitus (Atmosphere) | Charged Shot | projectile | multiplicative | tested T1 | CAT L763 "Charged Shot": Multiplying, no damage numbers (100%) | also checklist L1205 tested "Multiplicative", whole-weapon entry |

## 3. The reckoning

Counted once per attack, on the 811 module attacks that remain when the arch-guns' space records are left out (they duplicate the atmosphere records) and the 6 extra rows are left out.

### 3.1 By kind of hit

| Kind | Evidence used | Additive | Multiplicative | None | Mixed | Total |
|---|---|---|---|---|---|---|
| Direct projectile hit | catalogue rows, today's or deleted (T1, T2) | 58 | 92 | 4 | 0 | 154 |
| Direct projectile hit | tested per attack (T1 to T4) | 87 | 95 | 6 | 0 | 188 |
| Direct projectile hit | **all tested** (T1 to T5) | **112** | **95** | **6** | 0 | 213 |
| Direct projectile hit | all rows (8 more are open) | 195 | 110 | 10 | 0 | 323 |
| Hitscan | catalogue rows with a measured ratio (T1) | 8 | 0 | 0 | 0 | 8 |
| Hitscan | all tested (86 of them on a tick alone) | 98 | 0 | 0 | 0 | 98 |
| Hitscan | all rows | 237 | 0 | 0 | 0 | 237 |
| Beam | all tested (16 of them on a tick alone) | 19 | 0 | 0 | 0 | 19 |
| Beam | all rows | 48 | 0 | 0 | 0 | 48 |
| Explosion of a projectile | all tested | 0 | 0 | 17 | 0 | 17 |
| Explosion of a projectile | all rows | 0 | 0 | 148 | 0 | 148 |
| Explosion of a hitscan shot (directly hit enemy only) | all tested | 16 | 0 | 0 | 0 | 16 |
| Explosion of a hitscan shot or beam | all rows | 22 | 0 | 0 | 0 | 22 |
| Cloud left by a projectile | all tested | 1 (Pox) | 1 (Torid) | 0 | 1 (Mutalist Cernos) | 3 |
| Area attack without a direct hit, and children of such attacks | all tested | 0 | 0 | 14 | 0 | 14 |

**Read the projectile rows with care: the four totals answer different questions.** The catalogue lists "only discrepant attacks", so it over-counts multiplicative ones. The checklist entries behind T5 lean the other way (section 4). The least biased sample is the copy of the testers' spreadsheet for secondaries in revision 2611450, which listed projectile secondaries whether they were normal or not: 47 "Works" and 3 "Uses Quick Shot" (additive) against 20 "Multiplicative", 2 "Exception Case", 2 "Doesn't Work" and 8 "?". There, 20 of 70 attacks with a clear additive or multiplicative result multiply (29 %; by weapon 16 of 51, 31 %, with Tenet Diplos and Zymos in both groups). No such list exists for primaries.

**The hitscan rows need the same care (added by verifier).** 86 of the 98 tested hitscan attacks rest on the same tick and word as the doubtful primaries. Measured ratios exist for only 8: the Incarnon forms of Bronco Prime, Dual Toxocyst, Lato Vandal, Vasto Prime and Zylok Prime, and the atmospheric Corvas (2) and Mandonel charge. What makes "hitscan adds" solid is other evidence: no hitscan attack is listed as multiplying in the catalogue, the 16 measured explosions of hitscan shots all add, the page says "Most, if not all, hitscan weapons/attacks" behave normally, and the developers' U31.1.6 note says the bonus was too high on "shotguns or beam weapons", so it does work there.

**Counted by weapon instead of attack (added by verifier):** 91 weapons have a tested projectile hit that adds, 76 one that multiplies, 15 both. For primaries it is 47, 46 and 7. Arbucep alone gives 6 of the 95 multiplying attacks, the two Hystrix 8 of the 112 additive ones.

- Verification of 3.1: corrected (2026-12-28): all counts rebuilt with an own script (Lua interpreter for the modules, own table parser). The original counts were reproduced exactly from the original rows; the changes come from 13 corrected rows (12 uncharged shots, Scyotid) and 8 rows set to open.

### 3.2 By weapon class, trigger and age (tested projectile hits that add or multiply, 207 attacks)

Arch-guns are counted in the class the data module gives them (rifle, shotgun, launcher).

| Property | Value | Additive | Multiplicative | Share that multiplies |
|---|---|---|---|---|
| Slot | Primary | 50 | 54 | 52 % |
| | Secondary | 61 | 27 | 31 % |
| | Arch-gun | 1 | 14 | 93 % |
| Class | Bow | 15 | 11 | 42 % |
| | Crossbow | 9 | 1 | 10 % |
| | Rifle | 14 | 25 | 64 % |
| | Shotgun | 4 | 18 | 82 % |
| | Launcher | 9 | 11 | 55 % |
| | Speargun | 0 | 3 | 100 % |
| | Sniper rifle | 4 | 0 | 0 % |
| | Pistol | 25 | 19 | 43 % |
| | Dual pistols | 8 | 3 | 27 % |
| | Shotgun sidearm | 5 | 0 | 0 % |
| | Thrown | 14 | 3 | 18 % |
| | Exalted | 5 | 1 | 17 % |
| Trigger | Semi-auto | 33 | 29 | 47 % |
| | Auto | 38 | 25 | 40 % |
| | Charge | 29 | 19 | 40 % |
| | Burst, Auto-burst, Mag burst | 4 | 12 | 75 % |
| | Active (detonated by hand) | 5 | 1 | 17 % |
| | Other | 3 | 9 | 75 % |
| Released | before Update 21 (without Incarnon forms: 55 and 9, 14 %) | 59 | 20 | 25 % |
| | U21 to U25 | 19 | 17 | 47 % |
| | U26 to U30.4 | 10 | 22 | 69 % |
| | U30.5 (Galvanized mods) to U31.0 | 7 | 7 | 50 % |
| | U31.1 (developer fix for projectiles) and later | 17 | 29 | 63 % |
| Mode | Incarnon form | 5 | 14 | 74 % |
| | other | 107 | 81 | 43 % |

**Does one property separate them? No.** I tried 15 properties from the data module (slot, class, trigger, release period, explosion child, Incarnon form, first attack or not, child projectile, multishot above 1, punch through, range limit, faction, forced proc, falloff, projectile speed) and every combination of up to three, always predicting a weapon family from the other families. Always guessing "additive" is right for 112 of 207 (54 %). The best single property the verifier could rebuild, the slot, reaches 129 (62 %). The best of 575 combinations reaches 147 (71 %; slot, release period and Incarnon form), and picking the best of so many overstates it. Within the list:

- Bolt weapons (crossbows, Boltor, Bolto, Hikou, Spira) mostly add, but Ballistica Prime's Incarnon form multiplies.
- Launchers split: Ogris, Penta, Tonkor and Kulstar are listed as adding, Tenet Envoy, Torid, Javlok and arch-gun launchers multiply.
- Charge is no guide: charged bow shots add with their uncharged damage, but Cinta, Nataruk, Epitaph and Velocitus multiply.
- **The only strong predictor is the weapon's own family:** in 56 of 57 pairs of tested relatives with the same attack name the behaviour is the same. The exception is Sporelacer (primary multiplies, secondary adds).
- Age is the clearest trend and it points the owner's way: old projectile weapons mostly add, most of those released since Update 26 multiply. A player who uses newer weapons will mostly meet multiplying ones.
- Verification of 3.2: corrected (2026-12-28): the table and the family rule were rebuilt with an own script. On the original rows it gives the original table, 157 as the best of 575 and 61 of 62 pairs; the numbers above are for the corrected rows. The original "faction, 145" could not be reproduced, because the file does not say how faction was read from the module, and is dropped.

The CO page's sub-page Trivia offers a cause, marked as speculation: projectile weapons store two damage records internally, and the bonus reads one or the other. That record is not in any public data module, so no rule over public data can be complete.

### 3.3 Three candidate rules against the 380 tested attacks

| Rule | Projectile (213) | Hitscan (98) | Beam (19) | Area (50) | All (380) | Catalogue rows only (204) |
|---|---|---|---|---|---|---|
| Owner: projectile direct hit multiplies, explosions get nothing, hitscan adds | 95 | 98 | 19 | 31 | **243 (64 %)** | 123 (60 %) |
| Wiki default: unlisted means additive (explosions of projectiles excluded) | 112 | 98 | 19 | 47 | **276 (73 %)** | 105 (51 %) |
| Spec D2 to D6, the defaults without the catalogue | 112 | 98 | 19 | 47 | **276 (73 %)** | 105 (51 %) |
| Spec D1 to D6, as written (catalogue rows first) | 193 | 97 | 19 | 49 | **358 (94 %)** | 188 (92 %) |

Which of the first two rules looks better depends on the evidence demanded: on all tested rows the additive default wins, on catalogue rows the owner's rule wins. Both differences come from how the two wiki lists were made, not from the game. By slot the owner's rule is right for 54 of 107 tested primary projectile hits (the additive default for 50), 27 of 91 secondary ones and 14 of 15 arch-gun ones. D1 to D6 scores high because D1 *is* the catalogue; it says nothing about attacks nobody listed.

- Verification: corrected (2026-12-28): scored again with an own reader of the 04 §2.14 rows (every row that names a gun attack resolves). The original numbers (243, 288, 370 of 392; 123, 105, 188 of 204) come out exactly on the original rows; the numbers above are for the corrected rows. The 22 misses of D1 to D6 are the same.

Marks in the lists: no mark = catalogue row (T1, T2); ° = tested per attack without numbers (T3, T4); † = tick only (T5).

**Misses of the owner's rule, projectile hits that add, primaries (50):** Acceltra: Rocket Impact; Acceltra Prime: Rocket Impact†; Artemis Bow: Base Uncharged Shot, Base Charged Shot; Astilla: Slug Impact†; Astilla Prime: Slug Impact†; Attica: Normal Attack†; Carmine Penta: Grenade Impact†; Cernos: Charged Shot; Cernos Prime: Charged Horizontal/Vertical Shot; Coda Sporothrix: Normal Attack†; Daikyu: Charged Shot°; Daikyu Prime: Charged Shot; Drakgoon: Charged Shot; Dread: Charged Shot; Evensong: Quick Shot°, Charged Shot; Harpak: Normal Attack°; Komorex: Normal Attack†; Kuva Chakkhurr: Normal Attack†; Kuva Drakgoon: Charged Shot; Kuva Tonkor: Grenade Impact†; Kuva Zarr: Cannon Mode Cluster Bomb Contact; Lanka: Charged Shot; Lenz: Charged Shot†; Miter: Charged Shot; Mk1-Paris: Charged Shot; Mutalist Cernos: Charged Shot; Ogris: Rocket Impact†; Paris: Charged Shot; Paris Prime: Charged Shot; Penta: Grenade Impact†; Prisma Lenz: Charged Shot†; Prisma Tetra: Normal Attack†; Proboscis Cernos: Charged Shot°; Purgator 1: Normal Attack†; Rakta Cernos: Charged Shot; Secura Penta: Grenade Impact†; Simulor: Orb Launch†; Sporothrix: Normal Attack†; Supra: Fully Spooled†; Supra Vandal: Fully Spooled†; Synoid Simulor: Orb Launch†; Tenet Tetra: Normal Attack°, Grenade Impact°; Tetra: Normal Attack†; Tonkor: Grenade Impact†; Zarr: Cannon Mode Cluster Bomb Contact; Zhuge: Normal Attack†; Zhuge Prime: Arrow Impact.

**The same, secondaries and arch-guns (62):** Acrid: Normal Attack; Akbolto: Normal Attack°; Akbolto Prime: Normal Attack°; Angstrum: Single Rocket Impact; Atomos: Incarnon Form; Ballistica: Burst Shot, Charged Shot; Ballistica Prime: Normal Shot, Charged Shot; Bolto: Normal Attack°; Cantare: Normal Attack†; Cestra: Normal Attack, Incarnon Form; Corecracker: Normal Attack; Despair: Normal Attack, Incarnon Form; Detron: Normal Attack; Dual Cestra: Normal Attack°; Euphona Prime: Slug; Fusilai: Full Auto Mode°, Semi-Auto Mode°; Hikou: Normal Attack°; Hikou Prime: Normal Attack°; Hystrix: Poison Quill°, Fire Quill°, Electric Quill°, Ice Quill°; Hystrix Prime: Poison Quill°, Fire Quill°, Electric Quill°, Ice Quill°; Kompressa: Normal Attack°; Kulstar: Rocket Impact, Cluster Bombs; Kunai: Normal Attack; Laetum: Normal Attack, Incarnon Form; Lex Prime: Incarnon Form; Mara Detron: Normal Attack; Mk1-Kunai: Normal Attack; Noctua: Normal Attack, Active Attack; Pox: Spore Impact; Prisma Angstrum: Single Rocket Impact; Prisma Twin Gremlins: Normal Attack°; Rakta Ballistica: Burst Shot, Charged Shot; Secura Dual Cestra: Normal Attack°; Spira: Normal Attack°; Spira Prime: Normal Attack°; Staticor: Uncharged Projectile, Fully Charged Projectile; Telos Akbolto: Normal Attack°; Tenet Detron: Normal Attack, Burst Shot; Tenet Diplos: Normal Attack; Twin Gremlins: Normal Attack°; Tysis: Normal Attack; Zymos: Normal Attack; Fluctus (atm.): Normal Attack; Sporelacer (Secondary): Normal Attack, Bomblet Impact.

**Projectile hits that get nothing (6), missed by the owner's rule, the wiki default and D2 to D6:** Artemis Bow: Concentrated Arrow Uncharged Shot°, Concentrated Arrow Charged Shot°; Coda Bassocyst: Alt-Fire; Castanas: Mid-Flight Detonation; Sancti Castanas: Mid-Flight Detonation; Sonicor: Projectile Impact. (Castanas and Sancti Castanas are typed Projectile in the data; the catalogue calls them AoE, and the checklist ticks both weapons as "Additive", so these two are disputed.)

**Area attacks that do get CO (19), missed by the owner's rule:** Ambassador: Charged AoE; Braton: Incarnon Form AoE; Braton Prime: Incarnon Form AoE; Braton Vandal: Incarnon Form AoE; Burston: Incarnon Form Radial Attack; Burston Prime: Incarnon Form Radial Attack; Ferrox: Radial Attack; Mk1-Braton: Incarnon Form AoE; Mutalist Cernos: Toxin Cloud; Opticor: Charged Shot AoE; Opticor Vandal: Charged Shot AoE; Tenet Ferrox: Radial Attack; Torid: Poison Cloud; Trumna: Auto AoE; Pox: Poison Cloud; Zylok: Incarnon Form Radial Attack; Zylok Prime: Incarnon Form Radial Attack; Mausolon (atm.): Auto Radial Attack, Charged Shot Explosion. Most of these count only on the enemy the shot hit directly.

**Misses of the wiki default and of D2 to D6, projectile hits that multiply (95):** Aeolak: Normal Attack, Alt-Fire; Alternox: Normal Attack; Alternox Prime: Normal Attack; Arca Plasmor: Normal Attack; Basmu: Auto; Battacor: Normal Attack; Bubonico: Auto, Burst; Buzlok: Normal Attack, Beacon; Cedo: Alt-Fire Glaive; Cedo Prime: Alt-Fire Glaive; Cinta: Quick Shot, Charged Shot, Perfect Shot; Coda Bassocyst: Normal Attack; Coda Hema: Normal Attack; Dread: Incarnon Form Charged Shot; Exergis: Normal Attack; Felarx: Normal Attack, Incarnon Form; Fulmin: Semi-Auto Mode; Harpak: Harpoon; Hema: Normal Attack; Javlok: Projectile Impact; Latron: Incarnon Form; Latron Prime: Incarnon Form; Latron Wraith: Incarnon Form°; Miter: Incarnon Form; Mk1-Paris: Incarnon Form Charged Shot°; Mutalist Cernos: Uncharged Shot; Nataruk: Charged Shot, Perfect Shot; Nunchasa: Alt-Fire; Paracyst: Infested Harpoon; Paris: Incarnon Form Charged Shot; Paris Prime: Incarnon Form Charged Shot; Phantasma: Cluster Bombs Impact; Phantasma Prime: Cluster Bombs Impact; Quellor: Alt-Fire; Scourge: Spear Throw Impact; Scourge Prime: Spear Throw; Shedu: Normal Attack; Stahlta: Auto, Alt-Fire; Steflos: Normal Attack; Tenet Arca Plasmor: Normal Attack; Tenet Envoy: Grenade Impact; Torid: Grenade Impact; Trumna: Grenade Impact; Aegrit: Direct Hit; Akarius: Rocket Impact°; Akarius Prime: Rocket Impact; Angstrum: Incarnon Form; Ballistica Prime: Incarnon Form; Catabolyst: Partial Reload Impact, Reload From Empty Impact; Corecracker: Alt-Fire; Cyanex: Projectile Impact, Burst Mode; Epitaph: Charged Shot, Uncharged Direct Hit; Kunai: Incarnon Form; Kuva Seer: Projectile Impact; Mk1-Kunai: Incarnon Form; Prisma Angstrum: Incarnon Form; Seer: Normal Attack; Sepulcrum: Primary-Fire, Lock-On Mode; Tenet Diplos: Lock-on Mode; Tenet Plinx: Alt-Fire; Tenet Spirex: Slug Impact; Zakti: Dart Impact; Zakti Prime: Normal Attack; Zymos: Homing Spore Contact; Arbucep (atm.): 1st Attack, 2nd Attack, 3rd Attack, 4th Attack, 5th Attack, 6th Attack; Corvas Prime (atm.): Uncharged Shot, Charged Shot; Grattler (atm.): Projectile Impact; Kuva Ayanga (atm.): Grenade Impact; Larkspur Prime (atm.): Alt-Fire Projectile Impact; Mandonel (atm.): Horizontal Spread; Velocitus (atm.): Uncharged Shot, Charged Shot; Catchmoon (Secondary): Normal Attack; Catchmoon (Primary): Normal Attack; Sporelacer (Primary): Normal Attack; Tombfinger (Secondary): Normal Attack; Tombfinger (Primary): Normal Attack. Both also miss three clouds: Torid (multiplies), Pox (adds) and Mutalist Cernos (mixed).

**Misses of D1 to D6 (22):**

- Arch-gun records "(Atmosphere)" that no row matches (14 attacks): Arbucep (6), Corvas Prime (2), Velocitus (2), Grattler, Kuva Ayanga, Larkspur Prime, Mandonel. Known: AC-63.
- Variants and new weapons without a row (4): Latron Wraith Incarnon, Mk1-Paris Incarnon, Akarius rocket impact (AC-61), Corecracker alt-fire (AC-68).
- Vadarya Prime's main shot is set to none (AC-62). Artemis Bow's two Concentrated Arrow shots are set to additive (AC-68).
- Mutalist Cernos "Toxin Cloud" is counted as a miss only because my scoring takes one result per attack. Rows 27 and 28 split it by parent, so the spec is right.

## 4. The contradiction on the wiki

### 4.1 What the pages say

| Statement | Place |
|---|---|
| "**Most projectile-based weapons/attacks**" stand as the example of multiplicative stacking (behaviour 1) | CO page, §Application Behaviors |
| "Projectile-based attacks tend to have CO-bonuses apply to them multiplicatively instead of additively." | CO page, §Attack Catalog, "A pattern to note" |
| Behaviour 1 "is the least common way on how CO-like effects stack with damage bonuses"; adding "is the most common way" | CO page, §Math |
| "Listing only discrepant attacks. Anything not listed should be assumed to be Additive with +100% bonus" | CO page, §Primaries and §Secondaries |
| Boltor, Attica, Supra, Tetra, Penta, Acceltra, Phenmor, Nagantaka and others: "✅ Additive" | checklist |
| "Despite being listed as a projectile-based weapon, Galvanized Aptitude is additive to base damage increments" | `Supra_Vandal` L41, 2026-11-07 |
| "The damage increase is usually additive with other damage mods like Serration, with exceptions where it is multiplicative" | `Galvanized_Aptitude` §Notes |

The CO page therefore contradicts itself (§Application Behaviors against §Math), not only the checklist.

- Verification: confirmed (2026-12-28): all seven quotes read in the cached pages.

### 4.2 When each was written, and by what kind of edit

| Date | Revision, editor | What changed | Does the comment mention testing? |
|---|---|---|---|
| 2023-05-18 and 2023-05-25 | Doomelf, weapon pages | "Galvanized Aptitude is multiplicative ..." on Javlok, Scourge, Scourge Prime (18th) and Stahlta (25th) | no comment |
| 2023-07-29 | 2594349, RainyAura | first version of the CO page, "Porting info" from the spreadsheets. Contains the "only discrepant attacks" rule and the table of primaries, with Acceltra "Red Rocket" 28 / 28 multiplies and "Blue Rocket" 35 / 28 adds, and Telos Boltor Incarnon 64 / 60 adds | the page cites the testers' lists |
| 2024-03-24 | 2611448, Cephalon Scientia | per-attack list of secondaries, "Persisted some details from" the Prof_Blocks_007 spreadsheet | source is the test sheet |
| 2024-05-31 | 2618087 and 2618091, Cephalon Scientia | adds "A pattern to note ..." and "Most projectile-based weapons/attacks" | **no**; comments are the sentence itself and "examples". Written while reformatting the discrepancy list |
| 2025-05-22 | 2682162, ArbitraryMary (author of the first test list) | replaces the two Acceltra rockets by one row, 35 / 26 adding; adds Daikyu Prime | empty comment |
| 2025-07-05 and 2025-07-11 | 2688544 (anonymous), 2688883 and 2688884, Arkanos | (added by verifier) Evensong quick shot added as 325 -> 650 "Multiplying", six days later changed to "Adding" and then dropped | "Fixed Evensong wrong behavior with Uncharged Attack"; "Removed ... due to Expected behavior"; no test mentioned |
| 2025-12-26 | 2718500, Egnrse | deletes 15 additive rows with numbers, all secondaries (the next edits, to 2718507, only merge rows) | "remove normal-adding wepon-attacks" |
| 2026-05-15 | 2776749, Cephalon Scientia | first checklist: 298 primaries and secondaries ticked, **no result column** | "Initial commit" |
| 2026-10-15 and 2026-11-16 | 2818677 and 2824573 | ticks for three Coda weapons and Tenet Tetra | the Coda ones "based on their notes page"; Tetra "as having been tested", with the finding in edit 2824572 |
| **2026-12-22 23:30** | **2837066, Cephalon Scientia** | **adds the result column for all 190 primaries at once.** 14 of them get tick and result together: Coda Sporothrix, Coda Synapse, Kuva Bramma, Chakkhurr, Drakgoon, Hek, Hind, Karak, Kohm, Tonkor and Zarr, Tenet Arca Plasmor, Envoy and Ferrox | **no**: "Add GunCo Interaction column for Primaries" |
| 2026-12-23 | 2837135 and later | same for secondaries; then "Added more notes from main page and the testing spreadsheets" (2837252), which changed 24 entries of the evening before, for example Latron, Harpak and Battacor. Hema went from "Additive" to "Multiplicative" in 2837098 (added by verifier) | refers to spreadsheets, not to new tests |

- Verification of 4.2: confirmed with corrections (2026-12-28): all 253 revisions of the two pages were fetched again and the named ones compared with their predecessors; the counts 298, 190, 14 and 24 are right, and so are the dates of the notes on Javlok, Scourge, Scourge Prime, Stahlta, Opticor and Supra Vandal.

**Most recent:** the checklist (2026-12-22 to 27). The "most projectiles" prose dates from 2024-05-31 and has not changed in substance. The "unlisted means additive" rule is the oldest and comes from the author closest to the original tests.

### 4.3 What this does and does not show

- It does not show that the checklist is wrong. The editor worked with the testers' spreadsheets, which we cannot open, and some independent statements agree with it (Supra Vandal's page, Tenet Tetra's edit, the deleted secondary rows with numbers).
- It does show that, for a primary, "✅ Additive" proves less than it appears to. A tick without a listed discrepancy and the page's default rule produce the same word. On the talk page (2025-12-26) an editor states the problem himself: "there's currently no distinction between 'untested' and 'tested, but 100% additive'". The checklist was the answer to that.
- In numbers: of the 112 tested additive projectile hits, 58 are catalogue rows, 29 have a result per attack without numbers, and 25 rest on the tick alone (24 primaries and Cantare). Another 65 additive projectile attacks (58 on primaries) belong to ticked weapons with several possible attacks and are "assumed" in the table, among them Boltor, Phenmor, Nagantaka, Panthera, Strun and Gorgon Incarnon. Eight more are "open", because their weapon's entry says "Multiplicative".
- **The checklist may not have looked at some projectile forms at all (added by verifier).** Its own column "Projectile Types" calls Gorgon, Strun, Vectis, Dera, Lex, Gammacor and others plain "Hitscan", although one of their attacks, usually the Incarnon form, is a projectile in the data module. For 15 attacks on ticked weapons and 3 on unticked ones the word "Additive" may therefore describe only the hitscan attack. Eleven of the 18 are Incarnon forms, the group where 14 of 19 tested projectile forms multiply. Treat them as unknown, not as probably additive.
- Of the 20 additive primary projectile rows in the catalogue, 14 are charged shots (bonus from the uncharged damage), 2 are bomblets, 2 are Artemis Bow. Only **Acceltra** (74 %) and **Zhuge Prime** (100 %) are ordinary direct hits. A third number was removed on 2025-01-07: Telos Boltor Incarnon, 64 -> 60, "Adds", at the time inflated by a bug (removed as "co bug was fixed a while ago").
- Verification: corrected (2026-12-28): the 62 included 8 attacks whose checklist entry says "Multiplicative", the opposite of the result shown. The 12 uncharged shots moved from "per attack" to "assumed", except Paris, which the CO page names. The split 14, 2, 2, 1, 1 of the 20 catalogue rows is right.

I do not decide between the two. Tests T-A and T-10 (section 6) are the cheapest way to find out whether the tick-only group is right: Boltor Prime or Attica, five minutes, one number.

## 5. The wiki's sources

Each spreadsheet was tried once as a CSV export today. All four were refused by this environment's network policy: "CONNECT tunnel failed, response 403", reported by the proxy as "docs.google.com:443 - connect_rejected ... this session's network settings don't allow this host". No other route was tried.

| List (name on the CO page) | Spreadsheet id | Result |
|---|---|---|
| Prof_Blocks_007's list (also the source of the stance table) | `1FJ_RIEG2mlFGBQ__szeGoFM6azj23n0CqelBFO_MGGw` | refused |
| Rainy's list | `1ryemX4Y2vWy9LjuJ355bWVNuBhzLaHTTFqPeTNto9RA` | refused |
| Arbitrary Mary's original list (2022, "outdated") | `1jFIcb4W_KeZ5glapDLgFasmcOt8tp_lcpId82UQSv2c` | refused |
| WFCD maintained list | `1VsEoCYhZmmPNgfqQksMnZFSFiTWaXDavulsghO-_QNE` | refused |

**If the owner allows `docs.google.com` (and the host it redirects exports to), this is the most useful single step after an in-game test.** The sheets should show which primaries were measured, with what numbers, and so settle most of section 4 without playing. A partial substitute exists: revision 2611450 holds a copy of the secondary results of the first list. Compared with today's catalogue, 48 attacks appear in both and none differs in behaviour. The two come from different lists: the per-attack results from Prof_Blocks_007's, the catalogue's numbers from Rainy's (comment of revision 2618348, 2024-06-02); whether the two lists share tests is not known (added by verifier). The changes of substance to listed guns since the first import are Acceltra, Artemis Bow (from none to adding after a game fix, U36), Telos Boltor's Incarnon form (removed after a game fix, U34), Torid's Incarnon beam area (listed 102 -> 51 "Adding" until 2025-09-19, removed as incorrect), Regulators (listed 215 -> 53.75 "Adding" until 2025-08-31, removed) and Noctua's alternate fire (from none to adding on 2026-04-25).

- Verification: corrected (2026-12-28): the sentence on changes since the first import named only Acceltra. The 48 matching attacks were recounted (24 "Works", 19 "Multiplicative", 3 "Uses Quick Shot", 2 "Doesn't Work"). The refusal by the proxy was not tried again.

## 6. The tests

**Setup for all tests.** Simulacrum, "Pause AI" on, one *Deimos Runner* at level 100, body shots, read the white (non-critical) number. The enemy has no armor or shields in the enemy module (health 100, head 3x), and its faction, Infested Deimos, is neutral to every damage type used here (05 table 5.1: only Blast, Gas and Viral differ), so the expected numbers are what the screen should show, rounded. Whether this unit can be spawned must be checked: enemies must have been scanned before (`Simulacrum` §Mechanics), and the level is limited to 5 x Mastery Rank + 30, so level 100 needs rank 14 (added by verifier). With another unarmored enemy use the ratio column, which does not depend on the enemy.

1. Mods: maxed Serration, Primed Point Blank or Hornet Strike as named, and the maxed Galvanized mod. Nothing else: no multishot, elemental, faction or critical mods, no arcane, no damage buff.
2. Kill three weak enemies with the weapon to get full Galvanized stacks (20 s for primaries, 14 s for pistols; at least 2 stacks on primaries and 3 on pistols).
3. **Reference shot** at a fresh target without statuses.
4. **Test shot** at a target with exactly **two** different statuses, applied by another weapon. Good choices are Impact, Puncture, Slash, Toxin or Electricity. Avoid Viral, Magnetic, Cold and Corrosive, which change damage. Prefer the types the tested weapon itself inflicts, so that no third status appears between pellets.
5. Only the first hit counts: "The damage increase is not applied on the hit that procs a new status effect, it is only applied on following hits" (`Galvanized_Aptitude` §Notes). Use a fresh target for each shot.
6. Watch for hidden statuses (added by verifier): "Although knockdown does not cause any icon on the enemy, it still counts as a status" (`Galvanized_Aptitude` §Notes), and the Vectis Prime page says the same of its forced Stagger. The weapon that applies the two statuses must not knock the target down. One hidden third status raises the ratio from 2.60 to 3.40 (multiplicative) or from 1.60 to 1.91 (additive) on a primary.

Formulas (B = quantized base damage, rounding of `Damage/Calculation` §Quantization; it reproduces the page's 48.4375 for Zhuge Prime): additive `B(1 + A) + r·B·C`, multiplicative `B(1 + A)(1 + C)`. Primaries A = 1.65, C = 2 × 0.4 × 2 = 1.6. Secondaries A = 2.2, C = 3 × 0.4 × 2 = 2.4. All numbers computed with python3 from the module's damage values.

**The ratio test shot / reference shot decides alone:** 2.60 on a primary (3.40 on a secondary) is multiplicative; 1.60 (1.75) is additive at 100 %; less is additive with a smaller base; 1.00 is no effect. A flat Incarnon damage perk leaves the multiplicative ratio unchanged and only lowers the additive one.

| Test | Weapon, attack | Mods | Base per projectile | Reference | If additive | If multiplicative | Why this weapon |
|---|---|---|---|---|---|---|---|
| **T-A** | **Acceltra, rocket impact** (stand within 7 m: the rocket does not explode there) | Serration, Galvanized Aptitude | 35 | 92.8 | **134.4** at 74.3 % (today's wiki row); 148.8 at 100 % | **241.2** | named by the owner; the wiki changed its mind |
| T-A, second part | Acceltra Prime, rocket impact, within 7 m | same | 44 | 116.6 | 168.9 at 74.3 %; 187.0 at 100 % | 303.2 | ratio never published |
| **T-B** | **Stahlta, primary fire** | same | 52 (50.4 quantized) | 133.5 | 214.1 | **347.1** | named by the owner |
| T-B, second part | Stahlta, alt-fire direct hit | same | 600 | 1,590 | 2,550 | **4,134** | same |
| T-1 | Rakta Ballistica, Incarnon form | Hornet Strike, Galvanized Shot | 744 (734 + 10 from Evolution II) | 2,381 | 4,142 | 8,095 | no evidence of its own; Ballistica Prime multiplies |
| T-2 | Purgator 1 | Serration, Galvanized Aptitude | 781 | 2,070 | 3,319 | 5,381 | tick only |
| T-3 | Zarr, Barrage mode (10 pellets, read the lowest number) | same | 80 | 212 | 340 | 551 | whole-weapon tick; the entry may mean only the cannonball |
| T-4 | Vondar, primary fire (6 pellets) | Primed Point Blank, Galvanized Savvy | 128 | 339 | 544 | 882 | listed on the checklist without a tick or a result |
| T-5 | Daikyu, charged shot | Serration, Galvanized Aptitude | 700 (721.9 quantized) | 1,913 | 2,490 at 50 % (checklist); 3,068 at 100 % (weapon page) | 4,974 | two pages disagree on the base |
| T-6 | Opticor, fully charged, the direct (Puncture) number | same | 1,000 | 2,650 | 3,450 at 50 % (weapon page); 4,250 at 100 % (spec) | 6,890 | a statement the spec does not know |
| T-7 | Sporothrix | same | 371 | 983 | 1,577 | 2,556 | tick only |
| T-8 | Phenmor, normal and Incarnon form | same; no Devouring Attrition | 140 | 371 | 595 | 965 | whole-weapon tick, Incarnon |
| T-9 | Scourge Prime, primary fire (not the throw) | same | 80 | 212 | 340 | 551 | weapon page against catalogue |
| T-10 | Boltor Prime, normal and Incarnon form | same; Evolution II "Crimson Overture" (adds no damage on the Prime) | 46; 24 in Incarnon form | 121.9; 63.6 | 195.5; 102.0 | 316.9; 165.4 | the page's example of a normal projectile; stands for the whole tick-only group |

Notes:

- **T-A.** The 7 m rule: "they will not explode if they make contact with objects or enemies within that range" (`Acceltra` §Notes). Rockets force an Impact proc, so make Impact one of the two statuses. Fire at least six single rockets and write down each number. If the 2023 rows still hold, two values alternate: 192.9 (28 base, multiplicative) and 137.6 (35 base, bonus from 28), and the reference shots alternate between 74.2 and 92.8. Then fire one rocket from 10 m with the same two statuses: the explosion should read 116.6, unchanged by CO. If it read 187.0 or 303.2, explosions would get the bonus after all.
- **T-B.** The alt-fire explosion comes 0.36 s after the hit as a second number. Without CO it reads 3,180; with CO it would be 5,100 or 8,268.
- **T-1.** Evolution II adds 10 base damage on the Rakta whichever perk is chosen (`Ballistica_Incarnon_Genesis`). The additive number leaves those 10 out of the bonus, as the catalogue notes for other Incarnon forms (744 × 3.2 + 734 × 2.4); the multiplicative one includes them.
- **T-3 and T-4.** Pellets hit one after the other. A third status raises later pellets, so take the lowest number (T-3) or use Impact and Puncture as the two statuses (T-4, whose damage has only these types).
- **How the ten were chosen.** All projectile attacks whose evidence is T5 or A, or whose sources conflict, sorted by base damage × multishot × (multiplicative minus additive). Skipped: exalted weapons, weapons whose damage depends on a progenitor bonus (Kuva Chakkhurr, Coda Sporothrix), second attacks of the same weapon, and Lex Incarnon (its Prime is measured, additive). Afentis Prime's throw, Nataruk's quick shot and Nunchasa's charged shot rank above Sporothrix by this measure and were left for later; Sporothrix stands for the tick-only group. Opticor is hitscan, chosen for the 800-point difference between two pages. Boltor Prime and Phenmor were placed for what they represent, not for size.
- **Next in line:** Attica 340 / 551, Nagantaka Prime 735 / 1,192, Supra Vandal 170 / 276, Afentis Prime throw 2,338 / 3,790, Nataruk quick shot 1,913 / 3,101, Nunchasa charged shot 1,700 / 2,756.
- **Overlap** with `research/test-cases/in-game-tests-2026-12.md`: IGT-02 (untested projectiles in general), IGT-03 (Scourge), IGT-59 (Ballistica), IGT-61 (Acceltra Prime ratio). T-1, T-9 and the second part of T-A should be merged with them. The others are new.
- **Worth adding (added by verifier):** one gun from the group in section 4.3 whose Incarnon form the checklist may have overlooked. Lex, Incarnon form is not the best choice, because Lex Prime's is measured as additive. Strun Prime or Gorgon Wraith, Incarnon form, direct hit: with the setup above the ratio alone decides, 1.60 or 2.60.
- Verification of the tests: confirmed (2026-12-28), one number corrected: every base damage was read from the data module with a Lua interpreter and all reference, additive and multiplicative numbers in the table, the notes and the "next in line" list recomputed with python3. Only Daikyu at 50 % was off (1,912.97 + 577.50 = 2,490.47, so 2,490 and not 2,491). The formulas are those of the CO page §Math; the quantization reproduces the page's 48.4375.

## 7. What this changes

### 7.1 Findings

| # | Severity | Finding |
|---|---|---|
| R2-CO-01 | major | **A checklist tick is not a measurement.** 10 §3.2 gives a Testing-page entry the level `stated` with no mark in the UI, and AC-114 wants to import a `tested` flag per weapon. With that, 25 tick-only and 65 whole-weapon projectile attacks would look settled although no page shows a number for them, and an error means a factor of about 1.6. For 15 of the 65 the checklist does not even list the projectile form (section 4.3). Give them an own level with a visible warning until T-10 or the spreadsheets confirm the group |
| R2-CO-02 | major | **Opticor and Opticor Vandal, charged direct hit:** both weapon pages say "Galvanized Aptitude scales from the quick shot damage even if using the charged shot" (added 2023-08-23 on Opticor). That is ratio 0.5, as on bows. Neither the spec nor the register mentions it; D6 gives 1.0. The catalogue points the other way, because the bonus of the charged explosion equals the full charged 1,000. Mark as `conflict`; test T-6 |
| R2-CO-03 | major | **"Wrong for one gun projectile in three" (AUD-CO-11, AC-60, 10 rule R7) is not a sound estimate.** It counted 182 additive, 89 multiplicative and 4 none (34 % not additive) by spreading weapon entries over attacks. Without spreading, and without arch-guns, it is 111, 81 and 6 (44 %). The share that multiplies is 29 % in the one unselected list (secondaries), 52 % of tested primaries, and unknown for primaries with numbers, because additive ones were never listed. The UI text should not quote "1 in 3" |
| R2-CO-04 | major | **Acceltra (row 1):** the row is today's wiki value, but its history shows a multiplying rocket for 22 months, and the change has no comment. Mark row 1 as `conflict` (alternatives: multiplicative at 1.0, additive at 1.0), and Acceltra Prime with the ratio unknown. Test T-A |
| R2-CO-05 | minor | 39 secondary attacks and 3 primary attacks have a test result per attack that the spec treats as untested (`co_tested = false`): T2 (15, with numbers) and T3 in the table. Evensong's quick shot is one of the three and was listed as multiplying for six days (section 4.2). All but Akarius agree with the defaults, so only the evidence level changes |
| R2-CO-06 | minor | The page's "Projectile Type" column cannot be used as data: it calls Bronco Prime, Dual Toxocyst, Furis, Lato Vandal, Vasto Prime and Zylok Prime Incarnon forms "Projectile", the module says Hit-Scan. An importer or a rule must take the kind from the module |
| R2-CO-07 | minor | Rows that name several variants carry the numbers of one of them: Steflos Prime (row 74) was never measured, its checklist entry says "Likely Multiplicative" without a tick, and 320 is Steflos' damage (module: 480). The behaviour is probably right; the level should be `inferred` |
| R2-CO-08 | minor | **Daikyu:** AC-61 sets ratio 0.5 from the checklist. The weapon page (2023) says it "acts the same as damage mods like Serration", which is ratio 1.0. Mark as `conflict`; test T-5 |

| R2-CO-09 | major | (added by verifier) **The checklist's own "Projectile Types" column misses the projectile form of 15 attacks on ticked guns** (Gorgon, Strun, Vectis and Gammacor families and Lex, Incarnon forms; Dera, Dera Vandal; Ferrox and Tenet Ferrox throw). An importer that copies "Additive" onto them would present an entry that may never have looked at the attack as evidence. Give them the level `guess`, and compare the type column with the module's `ShotType` before importing an entry |

- R2-CO-01 Verification: confirmed, counts corrected (2026-12-28): 10 §3.2 and AC-114 read; 62 is now 65.
- R2-CO-02 Verification: confirmed (2026-12-28): both page notes read, first added on 2023-08-23 by the same editor within ten minutes, so they count as one source; no line of docs/mechanics/ or the register mentions them; D6 gives ratio 1.0.
- R2-CO-03 Verification: confirmed, counts corrected (2026-12-28): the direction matters: without spreading, the additive default misses **more** often than one in three, not less.
- R2-CO-04 Verification: confirmed (2026-12-28): both states read in the diff of revision 2682162.
- R2-CO-05 Verification: confirmed (2026-12-28): 15 and 27 rows rebuilt from revisions 2717940 and 2611450 and the edit comments; 39 and 3 recounted.
- R2-CO-06 Verification: confirmed (2026-12-28): the six are the only guns the catalogue calls "Projectile" and the module Hit-Scan. The checklist's type column errs the other way (R2-CO-09).
- R2-CO-07 Verification: confirmed (2026-12-28): 320 is Steflos in the module, 480 Steflos Prime.
- R2-CO-08 Verification: confirmed (2026-12-28): the weapon page says "reportedly", so it is a report, not a test.
- R2-CO-09 Verification: found by the verifier; the list comes from comparing the column with the module by script.

### 7.2 Spec 04 §2

- **§2.5 D1:** row 1 to `conflict`; new rows for Opticor and Opticor Vandal "Charged Shot" (additive, ratio 0.5 or 1.0, `conflict`) and Daikyu "Charged Shot" (0.5 or 1.0, `conflict`); row 74 split into Steflos (measured) and Steflos Prime (inferred).
- **§2.5 D3, D4:** confirmed. All 17 tested projectile explosions get nothing, all 16 tested hitscan explosions add.
- **§2.5 D5:** all three tested clouds behave differently from each other, so the cloud default can only be a guess (confirms AC-113; Coda Pox depends on it).
- **§2.5 D6:** keep "additive" for unlisted hitscan (98 of 98 tested) as reliable (for the reasons in section 3.1, not because of the ticks). For unlisted projectiles keep it as a placeholder with a visible warning. On the evidence here neither default is proven better for primaries.
- **§2.5, last paragraph:** it says that the page's "projectiles tend to multiply" is not a default. True, but it should add that the page contradicts itself and give the counts of section 3.
- **§2.5 family rule** (R2 of the CO audit): confirmed, 56 of 57 pairs. It should come before D6.
- **§2.9, §2.10:** no change beyond the open clusters.
- Verification of 7.2: confirmed with corrected counts (2026-12-28): D1 to D6, rows 1, 27, 28, 74 and 82 and §2.7 read in the current spec. The advice on row numbers and `conflict` marks is a proposal, not a sourced statement.

### 7.3 Register clusters

| Cluster | Result here |
|---|---|
| AC-59 (per-attack override with evidence level) | confirmed and more important than before: with this evidence the user must be able to switch any projectile attack |
| AC-60 (defaults wrong for one projectile in three) | direction confirmed, **number contradicted** (R2-CO-03) |
| AC-61 (missing multiplicative variants) | confirmed for all its attacks. Daikyu's ratio is disputed (R2-CO-08) |
| AC-62 (Vadarya Prime main shot) | confirmed; the edit that added the lightning row says "normal shots work as expected" (2695340) |
| AC-63 (atmospheric arch-guns) | confirmed: 14 of the 22 misses of D1 to D6 |
| AC-65 (Incarnon radial ratios) | consistent: module damage and row damage differ on Braton, Burston and Zylok |
| AC-68 (stated attacks without a row) | confirmed; Concentrated Arrow has a ticked checklist entry "No Effect" |
| AC-69 (pages that contradict each other) | confirmed; add Acceltra, Opticor, Opticor Vandal and Daikyu. New detail on Scourge: the primary-fire note was added on the same day by the same editor as Javlok's, where the catalogue agrees with it |
| AC-113 (cloud rule) | confirmed |
| AC-114 (import the checklist) | **contradicted in part**: import it, but not as "tested" in the sense of measured (R2-CO-01) |
| AC-115 (page labels) | confirmed; all but 12 catalogue labels match the module's attack names |
| AC-72 (Scyotid's alternate fire is not a child of its primary) | (added by verifier) consistent: the page describes it as a separate thrown snare; the row in section 2.2 now says so |

- Verification of 7.3: confirmed (2026-12-28): each cluster read in the register; the 14 atmospheric misses, the 12 labels and the edit comment of 2695340 checked.

## 8. The owner's claims

| Claim | What the sources say | Verdict |
|---|---|---|
| "primary condition overload should apply to pretty much every gun that is a projectile" | it applies to 207 of 213 tested projectile direct hits. Exceptions: Sonicor, Coda Bassocyst alt-fire, Artemis Bow with Concentrated Arrow (two shots), and Castanas and Sancti Castanas, where the checklist disagrees ("Additive"). Thrown or embedded attacks that the data module types as area attacks and that get nothing: Stug, Balefire Charger, Scyotid's alternate fire. Stated without a test: Vondar alt-fire, Grimoire alt-fire | supported |
| the same, read as "multiplies" | tested: 95 multiply, 112 add. Secondaries: contradicted by published numbers (27 against 61). Primaries: 54 against 50; only 20 of the 50 have numbers (14 of them charged shots) and 24 rest on a tick alone | contradicted for secondaries, **unsettled for primaries** |
| "and not hitscan" | read as "does not apply": contradicted. The CO page lists hitscan and beams under "Attacks That Apply CO", the developers' U31.1.6 note says the bonus was too high on "shotguns or beam weapons", 8 hitscan attacks have measured ratios, and 90 more plus 18 beams are ticked. Read as "does not multiply": supported, none of them multiplies | supported in the second reading |
| "not affecting explosive damage" | 17 of 17 tested projectile explosions get nothing. Exceptions: Torid, Pox and Mutalist Cernos clouds, and hitscan explosions (Opticor, Trumna, Ferrox, Braton Incarnon and others) on the directly hit enemy | supported, with named exceptions |
| "does on direct hits for guns like the acceltra" | applies: yes. Multiplies: listed so for one of its two rockets until May 2025, additive at 74 % today | applies: supported; multiplies: unsettled, T-A |
| Incarnons belong in the calculation | 19 tested Incarnon projectile forms: 14 multiply, 5 add (Atomos, Cestra, Despair, Laetum, Lex Prime). The behaviour often differs from the normal form of the same gun | supported |
| "There should be ... entire tables of the guns that things apply to" | they exist (catalogue and checklist), and are weaker than they look | supported |
| Stahlta uses odd multipliers | for CO: both direct hits multiply; catalogue, checklist and weapon page agree. That the 1,200 explosion gets nothing follows from the page's general rule for projectile explosions; no page tests it for Stahlta, and T-B shows it | supported for CO |

- Verification of section 8: corrected (2026-12-28): each line re-read against its sources; the first four and the last changed as shown. The 14 and 5 Incarnon forms were recounted and are right, and the quotes from the owner's messages match them.

## 9. The script

Six files in one directory, run with `python3 -I gen.py out.md` (the table) and `python3 -I spec.py` (the rule scores). They read only the cached wiki files named in section 1. The hand-made parts are the dictionaries `PAR` and `NOST` (parents and kinds the data lacks), `CM` (catalogue names that differ from the module), `X` (what a checklist wording names), `WN` and `SPECIAL` (which attack a weapon-page note means) and `MAN` (notes). A reviewer should check those first.

**The scripts below produce the first version of the table.** The verifier corrected the table by hand-listed edits (section "Verification"); running the scripts again would undo them.

<details><summary>lua.py (reads the data modules)</summary>

```python
import re
TOK=re.compile(r'''--\[\[.*?\]\]|--[^\n]*|\s+|"((?:\\.|[^"\\])*)"|'((?:\\.|[^'\\])*)'|(-?\d+\.?\d*(?:[eE][+-]?\d+)?|-?\.\d+)|([A-Za-z_][\w.]*)|([{}\[\]=,;()+*/-]|\.\.)''',re.S)
def toks(s):
    i=0
    while i<len(s):
        m=TOK.match(s,i)
        if not m: raise ValueError(repr(s[i:i+60]))
        i=m.end()
        if m.group(1) is not None: yield('s',m.group(1).replace('\\"','"').replace("\\'","'"))
        elif m.group(2) is not None: yield('s',m.group(2).replace("\\'","'"))
        elif m.group(3) is not None: yield('n',float(m.group(3)))
        elif m.group(4) is not None: yield('i',m.group(4))
        elif m.group(5) is not None: yield('p',m.group(5))
def parse(s):
    i=re.search(r'^\s*return\s*\{',s,re.M); s=s[i.end()-1:]
    T=list(toks(s)); p=0
    def val():
        nonlocal p
        k,v=T[p]
        if (k,v)==('p','{'):
            p+=1; d={}; arr=0
            while T[p]!=('p','}'):
                if T[p]==('p','['):
                    p+=1; key=val(); assert T[p]==('p',']'); p+=2; d[key]=val()
                elif T[p][0]=='i' and T[p+1]==('p','='):
                    key=T[p][1]; p+=2; d[key]=val()
                else:
                    arr+=1; d[arr]=val()
                if T[p] in(('p',','),('p',';')): p+=1
            p+=1; return d
        p+=1
        r={'true':True,'false':False,'nil':None}.get(v,v) if k=='i' else v
        while T[p][0]=='p' and T[p][1] in '+*/-' :  # arithmetic, left to right
            op=T[p][1]; p+=1; k2,v2=T[p]; p+=1
            r={'+':r+v2,'-':r-v2,'*':r*v2,'/':r/v2}[op]
        return r
    return val()
```
</details>

<details><summary>load.py</summary>

```python
import sys,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from lua import parse
R='/home/user/warframe-dps/research/external/cache/wiki-modules/raw/Module_Weapons_data_%s.lua'
def load(names=('primary','secondary','archwing','modular')):
    o={}
    for n in names:
        for k,w in parse(open(R%n,encoding='utf8').read()).items():
            w['_mod']=n; o[(n,k)]=w
    return o
```
</details>

<details><summary>cat.py (reads the catalogue)</summary>

```python
import re,sys,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from load import load
D='/home/user/warframe-dps/research/external/cache/wiki/'
GUN=('Primary','Secondary','Archgun','Archgun (Atmosphere)')
def guns(): return {n:w for (m,n),w in load().items() if w.get('Slot') in GUN}
def clean(c):
    c=re.sub(r'<ref.*?</ref>','',c); c=re.sub(r"\{\{\w+\|([^}|]*)[^}]*\}\}",r'\1',c); return c.strip(" '\t")
def catalogue():
    s=open(D+'Condition_Overload_(Mechanic).wiki',encoding='utf8').read().split('\n'); sec=None; out=[]
    for i,l in enumerate(s,1):
        m=re.match(r'^(==+)\s*(.*?)\s*==+\s*$',l)
        if m: sec=m.group(2)
        if sec in('Primaries','Secondaries','Archguns','Exalted / Pseudo-Exalted Weapons') and l.startswith('|') and '||' in l:
            raw=l.lstrip('|').split('||'); c=[clean(x) for x in raw]
            # weapon names (a cell may name several, {{Weapon|Mk1-Braton|Mk1}} style)
            names=re.findall(r"\{\{Weapon\|([^}|]*)",raw[0]) or [c[0]]
            if sec=='Archguns': d=dict(weapons=names,label=c[0],attack=c[1],kind=c[2],beh=c[3],base='',co='',ratio=c[4],note=c[5] if len(c)>5 else '')
            else: d=dict(weapons=names,label=c[0],attack=c[1],kind=c[2],beh=c[3],base=c[4],co=c[5],ratio=c[6],note=c[7] if len(c)>7 else '')
            d.update(sec=sec,line=i); out.append(d)
    return out
```
</details>

<details><summary>build.py (collects the evidence per attack)</summary>

```python
import re,sys,os,json; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from cat import *
G=guns(); C=catalogue()
revs={r:open(D+'Condition_Overload_(Mechanic)@%d.wiki'%r,encoding='utf8').read() for r in (2611450,2717940)}
# ---------- parents and kinds (06 E-6.23) ----------
PAR={('Phantasma','Cluster Bombs Impact'):'Plasma Bomb Impact',('Phantasma Prime','Cluster Bombs Impact'):'Plasma Bomb Impact',
 ('Kuva Bramma','Cluster Bomb Contact'):'Charged Shot',('Kulstar','Cluster Bombs'):'Rocket Impact',('Zarr','Cannon Mode Cluster Bomb Contact'):'Cannon Mode Projectile',
 ('Kuva Zarr','Cannon Mode Cluster Bomb Contact'):'Cannon Mode Projectile',('Zymos','Homing Spore Contact'):'Headshot Explosion',('Paracyst','Infested Harpoon Contact'):'Infested Harpoon',
 ('Battacor','Secondary Fire AoE'):'Secondary Fire',('Onos','Incarnon Form Charge Radial Attack'):'Incarnon Form Charge Attack',('Stug','Blob Explosion'):'Blob Embed',
 ('Stug','Incarnon Form Blob Explosion'):'Incarnon Form Blob Embed',('Stug','Incarnon Form Bounce Explosion'):'Incarnon Form Blob Embed',('Komorex','3.5x Zoom Radial Attack'):'Normal Attack',
 ('Sporelacer (Secondary)','Bomblet Impact'):'Normal Attack'}
NOST={'Hind|Semi-Auto Mode':'hit-scan','Pandero Prime|Alt-Fire':'hit-scan','Trumna|Grenade Impact':'projectile','Trumna Prime|Grenade Impact':'projectile',
 'Cortege|Grenade Impact':'projectile','Cortege (Atmosphere)|Grenade Impact':'projectile','Morgha|Charged Shot':'projectile','Morgha (Atmosphere)|Charged Shot':'projectile',
 'Paracyst|Infested Harpoon Contact':'lingering','Komorex|3.5x Zoom Radial Attack':'area','Gaze (Primary)|Area of Effect':'area','Azima|Turret Expiry':'area'}
def attacks(n):
    w=G[n]; L=list(w['Attacks'].values()); byidx={a.get('AttackIndex',i+1):a for i,a in enumerate(L)}; out=[]
    for i,a in enumerate(L):
        nm=a['AttackName']; st=a.get('ShotType'); tr=a.get('Trigger') or w.get('Trigger') or ''; k=None; src=''
        if st=='Hit-Scan': k='beam' if 'Held' in tr else 'hit-scan'
        elif st=='Projectile': k='projectile'
        elif st=='AoE': k='area'
        elif st=='DoT': k='lingering'
        else:
            k=NOST.get(n+'|'+nm) or ('lingering' if 'Damage over Time' in nm else 'area'); src=' (no ShotType in data)'
        p=PAR.get((n,nm))
        if p is None and 'AttackParentIndex' in a: p=byidx[a['AttackParentIndex']]['AttackName']
        if p is None and k=='area' and 'AmmoCost' not in a and st=='AoE':
            for b in reversed(L[:i]):
                if b.get('ShotType')!='AoE': p=b['AttackName']; break
        if p==nm: p=None
        out.append(dict(w=n,a=nm,k=k,src=src,p=p,tr=tr,dmg=round(sum(a['Damage'].values()),2)*1,ms=a.get('Multishot') or 1,cloud='EffectDuration' in a,raw=a))
    K={o['a']:o for o in out}
    for o in out:
        q=K.get(o['p']) if o['p'] else None
        o['pk']=q['k'] if q else None
        while q is not None and q['k']=='area' and q['p']: q=K[q['p']]
        o['rk']=q['k'] if q else None
        if o['k']=='area': o['kind']=('cloud of ' if o['cloud'] else 'explosion of ')+'%s (%s)'%(o['p'],o['pk']) if o['p'] else 'area, no parent'
        elif o['k']=='projectile' and o['p']: o['kind']='projectile, child of '+o['p']
        elif o['k']=='lingering': o['kind']='lingering damage'+(' of '+o['p'] if o['p'] else '')
        else: o['kind']=o['k']
        o['kind']+=o['src']; o['cls']={'projectile':'projectile','hit-scan':'hit-scan','beam':'beam'}.get(o['k'],'area')
    return out
AT={n:attacks(n) for n in G}
EXTRA=[('Glaxion Vandal','Normal Attack Hitscan AoE','beam AoE','area'),('Vadarya Prime','Primary Fire Lightning Strikes','area','area'),('Zenith','Alt-fire Disk Bonk','projectile','projectile'),
 ('Azima','Alt-Fire Turret Bullets','hit-scan','hit-scan'),('Noctua','Final Verse Wordwarden','projectile','projectile'),('Embolist','Vile Discharge projectile (mod)','projectile','projectile')]
for n,a,k,c in EXTRA: AT[n].append(dict(w=n,a=a,k=k,kind=k+' (not in data module)',cls=c,p=None,pk=None,rk=None,cloud=False,dmg=None,ms=1,tr='',extra=True))
IDX={(n,o['a']):o for n in AT for o in AT[n]}
for o in IDX.values(): o['ev']=[]
def add(n,a,rank,kind,res,ratio,txt): IDX[(n,a)]['ev'].append((rank,kind,res,ratio,txt))
def beh(s):
    s=s.lower(); return 'multiplicative' if 'multipl' in s else 'additive' if 'adding' in s else 'none'
# ---------- T1 current catalogue ----------
CM={('Castanas','Normal Attack'):['Mid-Flight Detonation','Embedded Detonation'],('Sonicor','Projectile Wave'):['Projectile Impact'],('Arbucep','Direct Hit'):['%s Attack'%x for x in('1st','2nd','3rd','4th','5th','6th')],
 ('Corvas','Normal attack'):['Uncharged Shot','Charged Shot'],('Corecracker','Alt-Fire Direct Hit'):['Alt-Fire']}
for d in C:
    if d['sec'].startswith('Exalted') and 'Umbra' in d['label']: continue
    for w in d['weapons']:
        names=CM.get((w,d['attack']),[d['attack']]); b=beh(d['beh'])
        num=('%s -> %s'%(d['base'],d['co']) if d['base'] else 'no damage numbers')
        txt='CAT L%d "%s": %s, %s (%s)'%(d['line'],d['attack'],d['beh'],num,d['ratio'])
        if (w,d['attack'])==('Mutalist Cernos','Uncharged AoE Toxin Cloud') or (w,d['attack'])==('Mutalist Cernos','Charged AoE Toxin Cloud'):
            add(w,'Toxin Cloud',1,'tested','mixed','100% / 4100%',txt); continue
        for a in names:
            if d['sec']=='Archguns':
                if 'Atmosphere' in d['label']: add(w+' (Atmosphere)',a,1,'tested',b,d['ratio'],txt)
                else: add(w+' (Atmosphere)',a,1,'tested',b,d['ratio'],txt); add(w,a,6,'assumed',b,d['ratio'],txt+'; checklist section is "Archgun (Atmosphere)", space record not named')
            else:
                if w=='Steflos Prime': add(w,a,5.5,'stated',b,d['ratio'],txt); continue
                add(w,a,1,'tested',b,d['ratio'],txt); o=IDX[(w,a)]
                m=re.match(r'[\d.]+',d['base']); full=(o['dmg'] or 0)*o['ms']
                if len(d['weapons'])>1 and m and o['dmg'] and abs(float(m.group())-full)>.6: o['var']='row values are of another variant or contain a perk (data: %g)'%full
for n in('Latron','Latron Prime'): add(n,'Incarnon Form AoE',1,'tested','none','0%','CAT row Latron/Latron Prime, note "CO does not apply for Latron\'s AoE in any way"')
for i in range(1,7): add('Arbucep (Atmosphere)',['1st','2nd','3rd','4th','5th','6th'][i-1]+' Attack Radial Attack',1,'tested','none','0%','CAT row Arbucep, note "Does not apply to the 228 damage AoE"')
# ---------- T2 dropped rows with numbers (rev 2717940, 2025-12-23) ----------
def sect(s,name):
    i=s.index('=== Secondaries' if '=== Secondaries' in s else '===Secondaries'); j=s.index('Melees',i); return s[i:j]
from_old=[]
for l in sect(revs[2717940],'Secondaries').split('\n'):
    if l.startswith('|') and '||' in l:
        c=[clean(x) for x in l.lstrip('|').split('||')]; w,a=c[0],c[1]
        if len(c)>6 and (w,a) in IDX and not any(e[0]==1 for e in IDX[(w,a)]['ev']):
            add(w,a,2,'tested',beh(c[6]),c[5],'OLD-CAT rev 2717940 (2025-12-23) "%s": %s, %s -> %s (%s); dropped as "normal"'%(a,c[6].strip('|'),c[3],c[4],c[5])); from_old.append((w,a))
# ---------- T3 per-attack results copied from the test spreadsheet (rev 2611450, 2024-03-24) ----------
MAPW={'Works':'additive','Multiplicative':'multiplicative','Uses Quick Shot':'additive',"Doesn't Work":'none'}
chk=[]
for l in sect(revs[2611450],'Secondaries').split('\n'):
    if l.startswith('|') and '||' in l:
        c=[clean(x) for x in l.lstrip('|').split('||')]; w=c[0].replace('MK1','Mk1'); a={'DoT Cloud':'Poison Cloud','Alt Fire Impact':'Alt-Fire','Blob Impact':'Blob Embed'}.get(c[1],c[1])
        if (w,a) not in IDX: print('T3 unresolved',w,a); continue
        if c[2] in MAPW:
            t=[e for e in IDX[(w,a)]['ev'] if e[0]<=2]
            if t: chk.append((w,a,c[2],t[0][2],t[0][3]))
            add(w,a,3,'tested',MAPW[c[2]],'',('SHEET rev 2611450 (2024-03-24) "%s": "%s"'%(c[1],c[2])))
bad=[x for x in chk if MAPW[x[2]]!=x[3]]; print('T3 vs numbers: agree',len(chk)-len(bad),'disagree',bad); print('"Works" with a numeric ratio:',[(x[0],x[1],x[4]) for x in chk if x[2]=='Works' and not x[4].startswith('100')])
for w,a,t in (('Tenet Tetra','Normal Attack','CO page edit 2824572 (2026-11-16): "Main-fire and Alt-fire impact follow expected 100% adding formulas"'),
 ('Tenet Tetra','Grenade Impact','CO page edit 2824572 (2026-11-16): "Main-fire and Alt-fire impact follow expected 100% adding formulas"'),
 ('Evensong','Quick Shot','CO page edit 2688884 (2025-07-11): "Removed Evensong Uncharged Attack due to Expected behavior"')): add(w,a,3,'tested',"additive",'100%',t)
# ---------- checklist ----------
def checklist():
    s=open(D+'Condition_Overload_(Mechanic)__Testing.wiki',encoding='utf8').read().split('\n'); sec='';o={}
    for i,l in enumerate(s,1):
        m=re.match(r'^==+\s*(.*?)\s*==+',l)
        if m: sec=m.group(1)
        if sec in('Primary','Secondary','Archgun (Atmosphere)','Kitgun') and l.startswith('| {{') and '||' in l:
            c=[x.strip() for x in l.lstrip('|').split('||')]
            if c[0].startswith('{{WF'):
                names=[y for x in re.findall(r'\{\{Weapon\|([^}|]*)',c[2]) for y in [x]]; c=c[2:]
            else:
                n=re.search(r'\{\{Weapon\|([^}|]*)',c[0]).group(1); names=[n]
                if sec=='Kitgun': names=[n+(' (Primary)' if 'rimary' in s[i-2] else ' (Secondary)')]
                if sec.startswith('Archgun'): names=[n+' (Atmosphere)']
            c+=['']*(4-len(c))
            for n in names: o[n]=dict(tick='✅' in c[2],txt=re.sub(r"\{\{\w+\|([^}|]*)[^}]*\}\}",r'\1',c[3]),line=i,types=c[1])
    return o
M,N0,AD='multiplicative','none','additive'
WN={'Aeolak':{'Normal Attack':M,'Alt-Fire':M},'Alternox':{'Normal Attack':M},'Alternox Prime':{'Normal Attack':M},'Arca Plasmor':{'Normal Attack':M},'Basmu':{'Auto':M},'Battacor':{'Normal Attack':M},'Bubonico':{'Auto':M,'Burst':M},
'Cedo':{'Normal Attack':AD,'Alt-Fire Glaive':M},'Cedo Prime':{'Normal Attack':AD,'Alt-Fire Glaive':M},'Cinta':{'Quick Shot':M,'Charged Shot':M,'Perfect Shot':M},'Coda Bassocyst':{'Normal Attack':M,'Alt-Fire':N0},'Coda Bubonico':{'Auto':M,'Burst':M},'Coda Hema':{'Normal Attack':M},
'Daikyu':{'Charged Shot':AD},'Exergis':{'Normal Attack':M},'Felarx':{'Normal Attack':M,'Incarnon Form':M},'Fulmin':{'Semi-Auto Mode':M},'Fulmin Prime':{'Semi-Auto Mode':M},'Harpak':{'Harpoon':M},'Hema':{'Normal Attack':M},'Javlok':{'Projectile Impact':M},
'Mutalist Cernos':{'Uncharged Shot':M},'Nataruk':{'Charged Shot':M,'Perfect Shot':M},'Opticor':{'Charged Shot':AD},'Opticor Vandal':{'Charged Shot':AD},'Paracyst':{'Infested Harpoon':M},'Phantasma':{'Cluster Bombs Impact':M},'Phantasma Prime':{'Cluster Bombs Impact':M},
'Proboscis Cernos':{'Appendages':N0,'Charged Shot Explosion':N0},'Quellor':{'Alt-Fire':M},'Scourge':{'Projectile Impact':M},'Scourge Prime':{'Projectile Impact':M},'Shedu':{'Normal Attack':M},'Stahlta':{'Auto':M,'Alt-Fire':M},'Steflos':{'Normal Attack':M},'Supra Vandal':{'Fully Spooled':AD},
'Tenet Arca Plasmor':{'Normal Attack':M},'Tenet Envoy':{'Grenade Impact':M},'Torid':{'Grenade Impact':M,'Poison Cloud':M},'Trumna':{'Grenade Impact':M},'Trumna Prime':{'Grenade Impact':M},'Vadarya Prime':{'Primary Fire Lightning Strikes':N0},'Vondar':{'Alternate Fire':N0},'Zenith':{'Alt-fire Disk Bonk':M},
'Aegrit':{'Direct Hit':M},'Akarius':{'Rocket Impact':M},'Catabolyst':{'Partial Reload Impact':M,'Reload From Empty Impact':M},'Corecracker':{'Alt-Fire':M},'Cyanex':{'Projectile Impact':M,'Burst Mode':M},'Embolist':{'Vile Discharge projectile (mod)':M},'Epitaph':{'Charged Shot':M,'Uncharged Direct Hit':M},'Epitaph Prime':{'Charged Shot':M,'Uncharged Direct Hit':M},
'Glory':{'Normal Attack':N0,'Alternate Fire':N0},'Grimoire':{'Normal Attack':AD,'Normal Radial Attack':N0,'Active Attack':N0,'Active Radial Attack':N0},'Kuva Seer':{'Projectile Impact':M},'Onos':{'Normal Attack':M},'Seer':{'Normal Attack':M},'Sepulcrum':{'Primary-Fire':M,'Lock-On Mode':M},'Tenet Diplos':{'Lock-on Mode':M},'Tenet Plinx':{'Alt-Fire':M},'Tenet Spirex':{'Slug Impact':M},'Zakti':{'Dart Impact':M},
'Catchmoon (Primary)':{'Normal Attack':M},'Catchmoon (Secondary)':{'Normal Attack':M},'Tombfinger (Primary)':{'Normal Attack':M},'Tombfinger (Secondary)':{'Normal Attack':M},'Dual Toxocyst':{'Incarnon Form':AD}}
L=checklist(); L['Vinquibus (Primary)']=L.pop('Vinquibus'); print('checklist entries',len(L),'not in data',[n for n in L if n not in G]); NOL=[n for n in G if n not in L and not(n+' (Atmosphere)' in L)]; print('guns without entry',NOL)
M,N0,AD='multiplicative','none','additive'
X={ # entry wording that names an attack or mode -> attacks
'Basmu':{'Auto':M,'Held':AD},'Battacor':{'Normal Attack':M,'Secondary Fire':AD},'Coda Bassocyst':{'Normal Attack':M,'Alt-Fire':N0},'Harpak':{'Normal Attack':AD,'Harpoon':M},
'Mutalist Cernos':{'Uncharged Shot':M,'Charged Shot':AD},'Proboscis Cernos':{'Charged Shot':AD},'Latron':{'Normal Attack':AD,'Incarnon Form':M},'Latron Prime':{'Normal Attack':AD,'Incarnon Form':M},'Latron Wraith':{'Normal Attack':AD,'Incarnon Form':M},
'Angstrum':{'Single Rocket Impact':AD,'Incarnon Form':M},'Prisma Angstrum':{'Single Rocket Impact':AD,'Incarnon Form':M},'Kunai':{'Normal Attack':AD,'Incarnon Form':M},'Mk1-Kunai':{'Normal Attack':AD,'Incarnon Form':M},
'Zymos':{'Normal Attack':AD,'Homing Spore Contact':M},'Embolist':{'Normal Attack':AD,'Vile Discharge projectile (mod)':M},'Mandonel (Atmosphere)':{'Horizontal Spread':M,'Charge':AD}}
for n,e in L.items():
    if n in G and 'uncharged (base)' in e['txt'] and n not in X:
        X[n]={o['a']:AD for o in AT[n] if o['k']=='projectile' and 'Incarnon' not in o['a']}
        if 'Multiplicative on Incarnon' in e['txt']: X[n].update({o['a']:M for o in AT[n] if o['k']=='projectile' and 'Incarnon' in o['a']})
def cand(n): # attacks that the CO page says can take the bonus
    return [o for o in AT[n] if not o.get('extra') and (o['cls']!='area' or (o['k']=='area' and o['rk'] in('hit-scan','beam')))]
for n,e in L.items():
    if n not in G: continue
    q='checklist L%d %s "%s"'%(e['line'],'tested' if e['tick'] else 'not tested',e['txt']); e['q']=q
    if not e['txt']: continue
    base=N0 if e['txt'].startswith('No Effect') else M if re.match('(Likely )?Multipl',e['txt']) else AD
    if n in X and e['tick']:
        for a,r in X[n].items():
            rt='' 
            if 'uncharged (base)' in e['txt'] or n=='Mutalist Cernos':
                if a.startswith('Charged'):
                    u=[o for o in AT[n] if o['a'].replace('Partially Charged','Uncharged').startswith(('Uncharged','Quick','Burst Shot','Normal Shot'))]
                    rt='%d%% (uncharged/charged damage from data)'%round(100*u[0]['dmg']/IDX[(n,a)]['dmg']) if u and r==AD else 'uncharged base, value not given' if r==AD else ''
            add(n,a,4,'tested',r,rt,q+' (wording names this mode)')
        rest=[o for o in cand(n) if o['a'] not in X[n]]
        for o in rest: add(n,o['a'],7,'assumed',base if o['cls']=='projectile' and base!=M else AD,'',q+'; entry does not mention this attack')
        continue
    cs=cand(n)
    if e['tick'] and len(cs)==1: add(n,cs[0]['a'],5,'tested',base,'',q+' (only attack that can take the bonus)'); continue
    if e['tick'] and not cs:
        for o in AT[n]:
            if o.get('extra'): continue
            if base==N0: add(n,o['a'],5,'tested',base,'',q)
            else: add(n,o['a'],7,'assumed',base,'',q+'; both attacks of the weapon are explosions in the data, which the CO page excludes')
        continue
    known={o['a']:min(o['ev'])[2] for o in AT[n] if o['ev']}
    for o in cs:
        if not e['tick']:
            r=base
            if base==M and o['cls']!='projectile': r=AD
            if n.startswith('Cortege'): r=M if o['cls']=='projectile' else AD
            add(n,o['a'],8,'assumed',r,'',q)
        else:
            r=base
            if base==M and (o['cls']!='projectile' or M in known.values() or M in WN.get(n,{}).values()): r=AD
            add(n,o['a'],7,'assumed',r,'',q+'; entry is for the whole weapon, which has %d attacks that can take the bonus'%len(cs)+('; result here from the CO page default, because the catalogue or the weapon page names another attack as the multiplicative one' if r!=base and o['cls']=='projectile' else ''))
for n in('Artemis Bow','Artemis Bow Prime'):
    for a in('Concentrated Arrow Uncharged Shot','Concentrated Arrow Charged Shot'):
        add(n,a,4 if n=='Artemis Bow' else 6.9,'tested' if n=='Artemis Bow' else 'assumed',N0,'0%','checklist, Modding: Concentrated Arrow tested "No Effect"; CAT Artemis Bow note "Does not work while Concentrated Arrow is equipped"')
# ---------- weapon page notes ----------
SPECIAL={('Daikyu','Charged Shot'):'gun CO',('Vadarya Prime','Primary Fire Lightning Strikes'):r'not.*Galvanized',('Vondar','Alternate Fire'):'doesnt work',('Grimoire','Normal Attack'):'works at the expected value',('Grimoire','Active Attack'):'Alt-Fire and the radial',('Grimoire','Active Radial Attack'):'Alt-Fire and the radial',('Grimoire','Normal Radial Attack'):'Alt-Fire and the radial',
('Cedo','Normal Attack'):'On the Primary Fire',('Cedo Prime','Normal Attack'):'On the Primary Fire',('Felarx','Normal Attack'):'In both regular',('Felarx','Incarnon Form'):'In both regular',('Opticor','Charged Shot'):'quick shot damage',('Opticor Vandal','Charged Shot'):'quick shot damage',('Proboscis Cernos','Appendages'):'do not benefit',('Proboscis Cernos','Charged Shot Explosion'):'do not benefit',('Glory','Normal Attack'):'no effect',('Glory','Alternate Fire'):'no effect',('Supra Vandal','Fully Spooled'):'is additive',('Dual Toxocyst','Incarnon Form'):'Like all additive'}
def page(n):
    if n=='Dual Toxocyst': return 'Dual_Toxocyst_Incarnon_Genesis'
    return G[n].get('Link',n).split('#')[0].replace(' ','_').replace('/','__')
for n,m in WN.items():
    ls=open(D+page(n)+'.wiki',encoding='utf8').read().split('\n')
    for a,r in m.items():
        rx=SPECIAL.get((n,a),r'(is|are) multiplicative'); hit=[(i,l) for i,l in enumerate(ls,1) if re.search(rx,l) and (rx!=r'(is|are) multiplicative' or 'alvanized' in l)]
        if not hit: print('NOTE NOT FOUND',n,a); continue
        i,l=hit[0]; t=re.sub(r"\{\{\w+\|([^}|]*)[^}]*\}\}",r'\1',l); t=re.sub(r'\[\[([^]|]*\|)?([^]]*)\]\]',r'\2',t).strip("* ").replace("'''",'').replace('<u>','').replace('</u>','')
        rt={'Opticor':'50% (quick/charged damage from data)','Opticor Vandal':'50% (quick/charged damage from data)'}.get(n,'')
        add(n,a,5.5,'stated',r,rt,'PAGE %s L%d "%s"'%(page(n),i,t[:170]))
add('Paris','Uncharged Shot',5.6,'stated',AD,'100%','CO page, Application Behaviors #3: "Paris\'s Uncharged Shot"')
add('Braton','Normal Attack',5.6,'stated',AD,'100%','CO page, Application Behaviors #3: "Braton\'s Normal Attack"'); add('Braton','Incarnon Form',5.6,'stated',AD,'100%','CO page, Application Behaviors #3: "Braton\'s Incarnon Mode"')
add('Kuva Bramma','Cluster Bomb Contact',5.6,'stated',AD,'parent base, 187/49 = 382% (computed)','CO page, Application Behaviors #2: "Kuva Bramma\'s Cluster Bomb Contact"')
# PIG = Paris Incarnon page
for n in('Mk1-Paris','Paris','Paris Prime'): add(n,'Incarnon Form Charged Shot',5.5,'stated',M,'','PAGE Paris_Incarnon_Genesis L120 "Galvanized Aptitude is multiplicative to base damage sources on Incarnon Form direct hits."')
# ---------- general statements and defaults ----------
for n in AT:
    for o in AT[n]:
        if o.get('extra'): continue
        if o['k']=='area' and o['rk'] in('projectile','area',None):
            if o['cloud'] and o['p']:
                if o['a']=='Attraction Field': o['ev'].append((5.7,'stated',N0,'0%','CO page, "Attacks That Should Work With CO But Don\'t": Ferrox family embedded Alt-Fire'))
                else: o['ev'].append((5.8,'stated',AD,'','CO page, "Attacks That Apply CO": "Embedded Cloud, only on directly-embedded target" (Pox)'))
            elif o['p'] or o['rk']: o['ev'].append((5.8,'stated',N0,'0%','CO page, "Attacks That Don\'t Apply CO": "Projectile Explosion Radius"'))
            else: o['ev'].append((9,'assumed',N0,'0%','standalone area attack, no entry'))
        elif o['k']=='area': 
            pr=IDX[(n,o['p'])]; r=pr['dmg']/o['dmg'] if o['dmg'] else None
            o['ev'].append((5.8,'stated',AD,('direct target only; %d%% if it uses the parent base (computed)'%round(100*r)) if r else '','CO page, "Attacks That Apply CO": "Hitscan Explosion, only on directly-hit target"'))
        elif o['k']=='lingering': o['ev'].append((9,'assumed',N0,'0%','lingering damage, no entry; Tysis row note "Does not affect DoT"' if 'Tysis' in n else 'lingering damage, no entry'))
        else: o['ev'].append((10,'assumed',AD,'','no entry: CO page default "Anything not listed should be assumed to be Additive"'))
# copy atmosphere evidence to space records as assumed
for n in G:
    if n+' (Atmosphere)' in G:
        for o in AT[n]:
            t=IDX.get((n+' (Atmosphere)',o['a']))
            if t and t['k']==o['k'] and not any(e[0]==6 for e in o['ev']):
                b=min(t['ev']); 
                if b[0]<9: o['ev'].append((6.5,'assumed',b[2],b[3],'atmosphere record: '+b[4]))
            elif t and t['k']!=o['k']: o['shift']='kind differs from the atmosphere record (%s)'%t['kind']
ORDER={1:'T1',2:'T2',3:'T3',4:'T4',5:'T5',5.5:'S1',5.6:'S1',5.7:'S2',5.8:'S2',6:'A',6.5:'A',6.9:'A',7:'A',8:'A',9:'A',10:'A'}
def final(o):
    ev=sorted(o['ev'],key=lambda e:e[0]); b=ev[0]; o['res'],o['ek'],o['code'],o['ratio'],o['srcs']=b[2],b[1],ORDER[b[0]],b[3],b[4]
    if not o['ratio']:
        for e in ev[1:]:
            if e[2]==b[2] and e[3] and e[0]<7: o['ratio']=e[3]; break
    strong=[e for e in ev if e[0]<=5.7]
    o['conf']=sorted({e[2] for e in strong}) if len({e[2] for e in strong if e[2]!='mixed'})>1 else None
    o['others']=[e for e in ev[1:] if e[0]<9]
for o in IDX.values(): final(o)
# whole-weapon contradictions
WC={}
for n,e in L.items():
    if n in G and e['tick'] and n not in X:
        b=N0 if e['txt'].startswith('No Effect') else M if e['txt'].startswith('Multipl') else AD
        rs={o['res'] for o in AT[n] if o['code'] in('T1','T2','T3','S1')}
        cs=(cand(n) or AT[n])+[o for o in AT[n] if o.get('extra')]
        if b not in {o['res'] for o in cs}: WC[n]=(b,rs); 
print('checklist contradicts every attack:',{n:(L[n]['txt'],WC[n][1]) for n in WC})
print('conflicts:',[(o['w'],o['a'],[(e[0],e[2],e[4][:70]) for e in o['ev'] if e[0]<=5.7]) for o in IDX.values() if o['conf']])
if __name__=='__main__':
    from collections import Counter
    print(len(IDX)); c=Counter((o['cls'],o['ek'],o['res']) for o in IDX.values()); 
    for k in sorted(c): print(k,c[k])
    c=Counter((o['cls'],o['code'],o['res']) for o in IDX.values()); 
    for k in sorted(c): print(k,c[k])
```
</details>

<details><summary>gen.py (writes the table)</summary>

```python
import sys,os,io,contextlib,re; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
with contextlib.redirect_stdout(io.StringIO()): from build import *
GEN={'CO page, "Attacks That Don\'t Apply CO": "Projectile Explosion Radius"':'G1','CO page, "Attacks That Apply CO": "Hitscan Explosion, only on directly-hit target"':'G2','CO page, "Attacks That Apply CO": "Embedded Cloud, only on directly-embedded target" (Pox)':'G3','no entry: CO page default "Anything not listed should be assumed to be Additive"':'G4','CO page, "Attacks That Should Work With CO But Don\'t": Ferrox family embedded Alt-Fire':'G5'}
MAN={('Acceltra','Rocket Impact'):'DISPUTED by history: until 2025-05-22 the page listed a "Red Rocket" (28 -> 28, multiplying) and a "Blue Rocket" (35 -> 28, adding); test T-A',('Acceltra Prime','Rocket Impact'):'ratio unknown: 74.3% if it behaves like Acceltra; test T-A',
('Scourge','Projectile Impact'):'DISPUTED: the catalogue lists only the throw and calls unlisted attacks additive; test T-9',('Scourge Prime','Projectile Impact'):'DISPUTED: the catalogue lists only the throw and calls unlisted attacks additive; test T-9',
('Daikyu','Charged Shot'):'ratio DISPUTED: checklist says uncharged base (50% on Daikyu Prime), weapon page says it acts like Serration (100%); test T-5',
('Opticor','Charged Shot'):'ratio DISPUTED: the catalogue row of its AoE uses the full charged 1000; test T-6',('Opticor Vandal','Charged Shot'):'ratio DISPUTED: the catalogue row of its AoE uses the full charged 400; test T-6',
('Telos Boltor','Incarnon Form'):'former catalogue row (2023-07-29 to 2025-01-07): 64 -> 60, "Adds, Multiplies with Magazine Size"; removed as a fixed bug',('Stahlta','Auto'):'test T-B',('Stahlta','Alt-Fire'):'test T-B',
('Steflos Prime','Normal Attack'):'not measured: edit 2825275 says it "retains multiplicative characteristics of CO that base Steflos has", damage values are those of Steflos; checklist L314 not tested "Likely Multiplicative"'}
CK={}
for d in C:
    for w in d['weapons']:
        k=d['kind'].lower().replace('hitscan','hit-scan'); CK[(w,d['attack'])]={'projectile':'projectile','homing projectile':'projectile','aoe':'area','hit-scan':'hit-scan'}.get(k)
CK={k:v for k,v in CK.items() if k in IDX and not IDX[k].get('extra') and v and not(v=='hit-scan' and IDX[k]['k']=='beam') and IDX[k]['raw'].get('ShotType')}
def sh(t):
    t=GEN.get(t,t)
    t=re.sub(r'; entry is for the whole weapon, which has (\d+) attacks that can take the bonus',r'; whole-weapon entry, \1 candidate attacks',t)
    t=t.replace('; result here from the CO page default, because the catalogue or the weapon page names another attack as the multiplicative one','; result from G4, another attack is named as the multiplicative one')
    return t.replace(' (only attack that can take the bonus)','').replace('|','/')
def row(o):
    n=o['w']; src=sh(o['srcs']); notes=[]
    if o.get('var'): notes.append(o['var'])
    if o.get('shift'): notes.append(o['shift'])
    seen={src}
    for e in o['others']:
        t=sh(e[4])
        if t in seen or t in('G1','G2','G3','G4') or e[0]>7: continue
        seen.add(t); dis=e[2]!=o['res'] and o['res']!='mixed'
        if e[0]==7: notes.append('also '+L[n]['q']+', whole-weapon entry'); continue
        notes.append(('DISPUTED, other source says %s: '%e[2] if dis else 'also ')+t)
    if n in WC and o['code'] in('T1','T2') and not any('DISPUTED' in x for x in notes): notes.append('DISPUTED: '+L[n]['q'])
    if (n,o['a']) in MAN: notes.insert(0,MAN[(n,o['a'])])
    ck=CK.get((n,o['a']))
    if ck and ck!=o['k']: notes.append('the CO page types this attack "%s", the data module "%s"'%(ck,o['raw'].get('ShotType')))
    c=o['res'] if o['res']!='mixed' else 'mixed (multiplicative from the uncharged shot, additive from the charged shot)'
    if o['ratio'] and o['ratio'] not in('100%','0%'): c+=', '+o['ratio']
    notes=[x for x in dict.fromkeys(notes)]
    return '| %s | %s | %s | %s | %s %s | %s | %s |'%(n,o['a'],o['kind'],c,o['ek'],o['code'],src,'; '.join(notes))
H='| Weapon | Attack | Kind | CO result | Evidence | Source | Note |\n|---|---|---|---|---|---|---|'
def table(slots):
    r=[o for n in sorted(AT,key=str.lower) if G[n]['Slot'] in slots for o in AT[n]]; return H+'\n'+'\n'.join(row(o) for o in r),len(r)
if __name__=='__main__':
    out=open(sys.argv[1],'w')
    for t,s in(('### 2.1 Primaries (with exalted primaries and primary kitguns)',('Primary',)),('### 2.2 Secondaries (with exalted secondaries and secondary kitguns)',('Secondary',)),('### 2.3 Arch-guns',('Archgun (Atmosphere)','Archgun'))):
        b,n=table(s); print(t,n); out.write(t+' (%d rows)\n\n'%n+b+'\n\n')
    out.close()
```
</details>

<details><summary>spec.py (scores the three rules)</summary>

```python
# predictions of the three rules, scored on the evidence table
import sys,os,io,contextlib,re; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
with contextlib.redirect_stdout(io.StringIO()): from build import *
from collections import Counter,defaultdict
SPEC='/home/user/warframe-dps/docs/mechanics/04-conditional-bonuses-and-buffs.md'
CO={'adding':AD,'multiplying':M,'none':N0}
ROW={}
for l in open(SPEC,encoding='utf8'):
    m=re.match(r'\| (\d+) \| (Primary|Secondary|Archgun|Exalted) \| ([^|]*) \| ([^|]*) \| ([^|]*) \| (\w+) \|([^|]*)\|([^|]*)\| ([^|]*) \|',l)
    if not m: continue
    i,cl,ws,att,da,b,_,_,rho=[x.strip() if x else x for x in m.groups()]
    if int(i)>202: continue
    ws=re.sub(r' \((Tremor|Brash)\)','',ws)
    toks=ws.split('/'); base=toks[0]; names=[]
    for t in toks:
        t=t.strip(); c=[t,base+' '+t,t+'-'+base,t+' '+base]; names+=[x for x in c if x in G][:1]
    da=re.sub(r'\(parent[^)]*\)|, parent_variant.*$','',da).strip().strip('=').strip()
    parts=[p.strip() for p in da.split(';')] if da else [att]
    if '1st Attack' in da: parts=[x+' Attack' for x in('1st','2nd','3rd','4th','5th','6th')]
    for p in parts:
        wn=names; a=p
        if ':' in p: w0,a=[x.strip() for x in p.split(':')]; wn=[w0]; a=a or '='
        if a in('=',''): a=att
        for w in wn:
            if (w,a) in IDX: ROW[(w,a)]=(CO.get(b),int(i),rho)
            elif da!='–': print('unresolved row',i,w,a)
def spec(o,d1=True):
    if d1 and (o['w'],o['a']) in ROW: return ROW[(o['w'],o['a'])][0]
    if o['cls']=='area':
        return AD if o['rk'] in('hit-scan','beam') and o['k']=='area' else N0
    return AD
owner=lambda o: M if o['cls']=='projectile' else N0 if o['cls']=='area' else AD
default=lambda o: AD if o['cls']!='area' else (AD if o['rk'] in('hit-scan','beam') and o['k']=='area' else N0)
R=[o for o in IDX.values() if G[o['w']]['Slot']!='Archgun' and not o.get('extra')]
def score(name,f,rows):
    ok=[o for o in rows if f(o)==o['res'] or (o['res']=='mixed' and False)]; bad=[o for o in rows if o not in ok]
    print('%s: %d of %d right (%.0f%%)'%(name,len(ok),len(rows),100*len(ok)/len(rows)),{k:'%d/%d'%(sum(f(o)==o['res'] for o in rows if o['cls']==k),sum(o['cls']==k for o in rows)) for k in('projectile','hit-scan','beam','area')})
    return bad
T=[o for o in R if o['ek']=='tested']; N=[o for o in T if o['code'] in('T1','T2')]
def names(b):
    d=defaultdict(list)
    for o in b: d[(o['cls'],o['res'])].append(o['w']+': '+o['a']+(' *' if o['code'] in('T1','T2') else ''))
    return d
if __name__=='__main__':
    print('spec rows resolved',len(ROW))
    for nm,rows in(('tested',T),('numbers only',N)):
        print('##',nm,len(rows))
        for r,f in(('owner',owner),('default',default),('spec D2-D6',lambda o:spec(o,False)),('spec D1-D6',spec)):
            b=score(r,f,rows)
            if nm=='tested':
                for k,v in names(b).items(): print('    MISS',k,len(v),v if r!='default' or 1 else '')
```
</details>

## Open points

0. (added by verifier) Do the projectile Incarnon forms of Gorgon, Strun, Vectis, Gammacor and Lex add or multiply? The checklist types these guns "Hitscan", so nothing shows that anyone looked.
1. Does the tick-only group of primaries really add? T-10 (Boltor Prime) first, then T-2, T-7 and T-8. One multiplicative result there would discredit the "Additive" column for all of them.
2. Acceltra: one kind of rocket or two, and where 26 comes from. No page explains the number, and the module has no 26.
3. Opticor and Daikyu: which base the bonus uses (T-5, T-6).
4. The spreadsheets are unread; access is the owner's decision.
5. Whether the arch-gun results, measured in atmosphere according to the checklist's heading, also hold in space. Seven arch-guns change from hitscan to projectile there.
6. Whether `Deimos Runner` can be spawned in the Simulacrum is not checked.
7. Why a given projectile multiplies is unknown. The only explanation on the wiki is marked as speculation, and it uses internal data that no public module contains.

## Refuted during verification

| Statement in the first version | Why it is wrong |
|---|---|
| "219 of the 225 tested projectile attacks"; "124 additive" | 12 uncharged or partially charged shots (Cernos, Cernos Prime, Daikyu Prime, Drakgoon, Dread, Kuva Drakgoon, Lanka, Miter, Mk1-Paris, Paris, Paris Prime, Rakta Cernos) were marked "tested, wording names this mode". The wording is "bonus only applies to uncharged (base) damage", which names the value the charged shot uses. Mutalist Cernos has the same wording for its charged shot, and its uncharged shot multiplies. By the file's own rule they are "assumed" (Paris: "stated") |
| "18 of 18 tested projectile explosions" | Scyotid's "Semi" is an alternate fire with its own trigger, not an explosion of its primary (AC-72; `Scyotid` L10). 17 remain |
| "additive" for Alternox and Alternox Prime alt-fire contact, Javlok throw, Nataruk quick shot, Nunchasa charged shot, Phantasma and Phantasma Prime plasma bomb, Onos held Incarnon fire | the only entry that covers them says "Multiplicative"; additive was the page default. Neither is shown for the attack, so the rows now say "open" |
| "another 62 additive projectile attacks belong to ticked weapons" (as support for additive) | 8 of the 62 were the attacks of the line above |
| "The one change of substance on the wiki since the first import is Acceltra" | Artemis Bow, Telos Boltor, Torid, Regulators and Noctua also changed (section 5) |
| Stahlta's "1,200 explosion gets nothing. Catalogue, checklist and weapon page agree" | the three agree on the two direct hits; the explosion rests on the general rule only |
| Daikyu at 50 %: 2,491 | 2,490 |
| "The best single property, faction, reaches 145" | could not be reproduced; the file does not define the property |

## Verification

Done on 2026-12-28 by a second agent, with own scripts and without running the researcher's.

**Rebuilt by script**

- Data modules, read with a real Lua interpreter: 412 guns, 861 attacks. The table has exactly these attacks once each, plus the 6 named extras. The kind of all 861 agrees with `ShotType` and `Trigger`; the 17 hand-set kinds and the 14 rows whose parent is not simply the data's `AttackParentIndex` were read one by one, and one parent was wrong (Scyotid).
- Catalogue: 174 rows parsed (2 of them the Exalted Umbra Blade, outside this topic). All 194 T1 rows, and Steflos Prime, compared on behaviour, numbers, ratio and line number: 0 differ.
- T2 (15 rows) and T3 (27 rows) rebuilt from revisions 2717940 and 2611450 and the edit comments: 0 differ. T5 and whole-weapon rows rebuilt from the 387 checklist entries: the 29 rows where the shown result is not simply the entry's word are all explained by the file's own rules; 8 of them are now "open".
- 92 weapon-page quotes and all checklist quotes compared with the cached line: 0 differ.
- All counts of sections 3.1 to 3.3, first on the original rows (every number reproduced except "faction, 145"), then on the corrected rows.
- All numbers of section 6 recomputed: 1 differs (Daikyu).
- The complete histories of both pages fetched again (210 and 43 revisions) and every change to a gun row listed; this gave the Evensong, Torid, Nataruk, Regulators and Noctua additions.

**Rows changed:** 21 of 867 in result, evidence level or kind (12 uncharged shots, 8 open, Scyotid). 31 more rows got only an added note.

**Checked by hand:** the CO page's prose, the seven quotes of section 4.1, the edits of section 4.2, the spec sections and register clusters of section 7, the notes of the tests, and the wording that maps checklist entries to modes.

**Not checked**

- The four spreadsheets (refused by the network policy) and the two videos.
- Whether a tick on the checklist means a measurement. Its lead sentence says "weapons that have been tested"; nothing on the page shows how.
- Whether the numbers are right in the game. No test result exists.
- The count of "twelve" weapon pages whose histories the researcher read; the verifier read the histories of eight.
