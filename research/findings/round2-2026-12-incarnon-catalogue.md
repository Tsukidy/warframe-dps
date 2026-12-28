Status: cross-checked (2026-12-28, one verifier pass)

# Round 2, 2026-12-28: Incarnon weapons, one record per weapon

## 1. Scope and method

**How to use this file.** Search for a weapon name. Section 2 lists every Incarnon weapon and shows, in one table for guns and one for melee, what the
form does to its damage and how Condition Overload type bonuses apply. Section 3 has the full record of each weapon: charge, attacks before and after the
change, every perk with the place it takes in the damage formula, bugs, and where our documents cover it. Section 5 lists what the spec or the register has
wrong or lacks, section 7 the tests that settle open points.

**What I read.** The 45 `W:<Weapon>_Incarnon_Genesis` pages, the 8 pages of the native Incarnon weapons, `W:Incarnon`, the pages of all 97 weapon variants (searched
for Incarnon notes), `W:Condition_Overload_(Mechanic)` with its Testing subpage, `W:Damage/Calculation`, and the Incarnon lines of `W:Multishot`, `W:Ammo`,
`W:Fire_Rate`, `W:Melee`, `W:Melee_Combo`, `W:Enemy_Body_Parts`, `W:Punch_Through`, `W:Damage_Falloff`, `W:Primary_Compression`, `W:Double_Tap`, `W:Extra_Hit`,
`W:Dual_Toxocyst`, `W:Stug`, `W:Miter`, `W:Latron_Prime` and the Update 44 and 45 pages. Numbers come from `Module:Weapons/data` (primary, secondary, melee).
In our documents: spec 01 §4.6, 02 §4.2 to 4.6, 04 §2, §3, §5.12, §5.13, 06 §6.6, 07 §9.10, 09 §13, the register, and the first-round audits. No other site was used.

**How the tables were built.** A script parsed the Lua modules and the evolution table of each of the 53 pages (509 cells: 53 form cells and 456 perks to
choose from) and wrote the attack and perk tables below, so effect texts and values are the page's, with the X and Y of each variant filled in. The columns
"Condition", "Bucket" and "In our documents" are mine: rules for the standard phrases and 176 hand entries for the rest. The notes were read by hand. I did not
start the game.

**Three kinds of evidence**, kept apart everywhere:

- **T, tested:** the wiki gives measured numbers for this attack (the CO attack catalogue), or its checklist says the weapon was tested.
- **S, stated:** a page says it, without a test.
- **A, assumed:** nothing says it; it follows from a default rule, a pattern or a missing entry.

**Words for the damage formula** ("bucket": the group of bonuses a perk is added to). Definitions are in the spec; the short form is:

| Code | Plain meaning | Spec |
|---|---|---|
| X | flat damage added to the weapon's base damage before mods ("Increase Base Damage by +N") | 01 §4.6 |
| A | percent damage, added to Serration, Hornet Strike, Pressure Point | 01 §4.8 |
| C | Condition Overload type bonus, added to Galvanized Aptitude, Savvy, Shot; n = distinct statuses on the target | 04 §2 |
| G | a multiplier of its own | 04 §3.2 |
| CC0+, CDM0+, SC0+, MS0+ | added to base crit chance, base crit multiplier, base status chance, base pellets, before mods | 02 §4.1 to 4.6 |
| ΣCC_rel, ΣCD_rel, ΣSC_rel, ΣMS | percent bonuses added to the mods of the same kind (ΣCC_WP: only on weak-point hits) | 02 |
| ΣCC_abs, ΣCD_abs, ΣSC_abs | added after mods | 02 |
| ΣHS, A_sd, E[TOX] | headshot damage bonus; status damage bonus; Toxin damage bonus | 02 §4.5, 03, 01 §4.10 |
| ΣFR, ΣAS, ΣRL, AE, Mag | fire rate, attack speed, reload speed, ammo efficiency, magazine | 06 §5, 07 §5 |
| ΣWU, ΣHAE, IC, p_acc | heavy wind-up speed, heavy attack efficiency, initial combo, extra combo chance | 07 §5.3, §6 |

"Basis" in the perk tables says where the bucket comes from: **text** (the effect text itself says "Base"), **note** (the page says what it adds to or multiplies
with), **rule** (only the spec's default rule, so assumed), **unstated** (no source says it).

**Not covered:** how fast Cestra's crit ramp rises, the weapon mods that change an Incarnon form (only Double Tap and Hata-Satya were read), Conclave values,
rivens, and the challenge texts. Slam and heavy slam attacks are left out of the melee tables; the form changes none of their data, only the bonuses.

## 2. Every Incarnon weapon

### 2.1 The list and why it is complete

There are **53 Incarnon lines with 97 weapon variants**: 45 lines through an Incarnon Genesis adapter (15 primary, 16 secondary, 14 melee; 89 variants) and 8 native
weapons (Felarx, Phenmor, Laetum, Onos, Praedos, Innodem, Ruvox, Thalys). By slot: 38 primary, 31 secondary and 28 melee variants. Four sources agree:

1. `W:Incarnon` §Incarnon Weapons: 8 native, 15 + 16 + 14 Genesis entries, each naming its variants.
2. The wiki category "Incarnon Geneses" (read through the API on 2026-12-28): 45 pages.
3. `Module:Weapons/data`: 97 records contain an Incarnon field, trait or attack; mapped to their line, they are exactly the variants of source 1.
4. The Circuit rotation in the Update 43 notes (`W:Incarnon` §Patch History): 9 weeks of 5 weapons = 45. The Update 44 and 45 pages add no Incarnon weapon.

| Slot | Genesis lines (4 evolutions) | Native (5 evolutions) |
|---|---|---|
| Primary | Boar (Boar Prime); Boltor (Telos Boltor, Boltor Prime); Braton (Mk1-Braton, Braton Vandal, Braton Prime); Burston (Burston Prime); Dera (Dera Vandal); Dread; Gorgon (Gorgon Wraith, Prisma Gorgon); Latron (Latron Wraith, Latron Prime); Miter; Paris (Mk1-Paris, Paris Prime); Soma (Soma Prime); Strun (Mk1-Strun, Strun Wraith, Strun Prime); Sybaris (Dex Sybaris, Sybaris Prime); Torid; Vectis (Vectis Prime) | Felarx, Phenmor |
| Secondary | Angstrum (Prisma Angstrum); Atomos; Ballistica (Rakta Ballistica, Ballistica Prime); Bronco (Bronco Prime); Cestra; Despair; Dual Toxocyst; Furis (Mk1-Furis); Gammacor (Synoid Gammacor); Kunai (Mk1-Kunai); Lato (Lato Vandal, Lato Prime); Lex (Lex Prime); Sicarus (Sicarus Prime); Stug; Vasto (Vasto Prime); Zylok (Zylok Prime) | Laetum, Onos |
| Melee | Ack & Brunt; Anku; Bo (Mk1-Bo, Bo Prime); Ceramic Dagger; Destreza (Destreza Prime); Dual Ichor; Furax (Mk1-Furax, Furax Wraith); Hate; Magistar (Sancti Magistar); Nami Solo; Obex (Prisma Obex); Okina (Okina Prime); Sibear; Skana (Prisma Skana, Skana Prime) | Praedos, Innodem, Ruvox, Thalys |

- Verification: confirmed (2026-12-28): my own parse of the modules finds the same 97 variants (38 / 31 / 28); the category query returns 45 pages; `W:Incarnon` lists the same lines and 9 weeks of 5.

Akimbo and dual versions are different weapons and take no adapter (`W:Incarnon`: "Akimbo and Dual weapons are not considered the same weapon under the Incarnon system").

### 2.2 Lookup table: guns

"Damage per shot" is a calculation from the module: direct hit plus explosion at distance 0, all pellets, crits averaged, no mods, no perks, no status. It shows the size
of the change, not a DPS value (crit multipliers rounded as the game does). "Largest flat" is the biggest Evolution II addition that needs no condition, and how many percent of the form's direct-hit base
damage it makes up once added. "CO" is any Condition Overload type bonus (Galvanized Aptitude, Savvy, Shot).

| Weapon | Direct hit of the form | Damage per shot, normal → form | Largest flat (share of form base) | CO, normal attack | CO, form's direct hit | Evidence for the form |
|---|---|---|---|---|---|---|
| Boar | hitscan | 185 → 23 (×0.12) | +16 (44 %) | adding | adding | tested on the weapon, form not named |
| Boar Prime | hitscan | 368 → 37 (×0.10) | +16 (35 %) | adding | adding | tested on the weapon, form not named |
| Boltor | projectile | 27 → 17 (×0.62) | +18 (82 %) | adding | adding | tested on the weapon, form not named |
| Telos Boltor | projectile | 43 → 108 (×2.53) | +4 (17 %) | adding | adding | tested on the weapon, form not named |
| Boltor Prime | projectile | 52 → 107 (×2.07) | +4 (14 %) | adding | adding | tested on the weapon, form not named |
| Braton | hitscan | 26 → 160 (×6.22) | +24 (32 %) | adding | adding | stated (CO page, table of behaviours) |
| Mk1-Braton | hitscan | 19 → 128 (×6.84) | +28 (36 %) | adding | adding | tested on the weapon, form not named |
| Braton Vandal | hitscan | 41 → 239 (×5.88) | +12 (16 %) | adding | adding | tested on the weapon, form not named |
| Braton Prime | hitscan | 39 → 224 (×5.71) | +4 (5 %) | adding | adding | stated |
| Burston | hitscan | 31 → 10 (×0.31) | +42 (93 %) | adding | adding | tested on the weapon, form not named |
| Burston Prime | hitscan | 53 → 41 (×0.77) | +42 (76 %) | adding | adding | tested on the weapon, form not named |
| Dera | hitscan | 31 → 475 (×15.11) | +8 (2 %) | adding | adding | tested on the weapon, form not named |
| Dera Vandal | hitscan | 35 → 592 (×17.13) | +6 (2 %) | adding | adding | tested on the weapon, form not named |
| Dread | projectile | 504 → 800 (×1.59) | +70 (15 %) | adding, uncharged base | **multiplying** | tested: numbers |
| Gorgon | projectile | 27 → 1,010 (×37.25) | +10 (9 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form's projectile |
| Gorgon Wraith | projectile | 31 → 1,058 (×34.54) | +5 (4 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form's projectile |
| Prisma Gorgon | projectile | 32 → 1,046 (×32.75) | +5 (6 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form's projectile |
| Latron | projectile | 62 → 213 (×3.46) | +48 (49 %) | adding | **multiplying** | tested: numbers |
| Latron Wraith | projectile | 91 → 323 (×3.55) | +12 (19 %) | adding | **multiplying** | checklist names the form, no numbers |
| Latron Prime | projectile | 126 → 391 (×3.11) | +6 (11 %) | adding | **multiplying** | tested: numbers |
| Miter | projectile | 550 → 204 (×0.37) | +77 (56 %) | adding, uncharged base | **multiplying** | tested: numbers |
| Paris | projectile | 416 → 828 (×1.99) | +40 (8 %) | adding, uncharged base | **multiplying** | tested: numbers |
| Mk1-Paris | projectile | 299 → 540 (×1.81) | +50 (14 %) | adding, uncharged base | **multiplying** | checklist names the form, no numbers |
| Paris Prime | projectile | 522 → 1,144 (×2.19) | +20 (4 %) | adding, uncharged base | **multiplying** | tested: numbers |
| Soma | hitscan | 19 → 77 (×4.00) | +12 (60 %) | adding | adding | tested on the weapon, form not named |
| Soma Prime | hitscan | 19 → 179 (×9.30) | +12 (40 %) | adding | adding | tested on the weapon, form not named |
| Strun | projectile | 311 → 484 (×1.55) | +54 (35 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form; Mk1-Strun is listed with its projectile, as additive |
| Mk1-Strun | projectile | 194 → 432 (×2.23) | +68 (40 %) | adding | adding | tested on the weapon, form not named |
| Strun Wraith | projectile | 487 → 703 (×1.44) | +24 (19 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form; Mk1-Strun is listed with its projectile, as additive |
| Strun Prime | projectile | 835 → 645 (×0.77) | +2 (2 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form; Mk1-Strun is listed with its projectile, as additive |
| Sybaris | hitscan | 100 → 126 (×1.26) | +20 (18 %) | adding | adding | tested on the weapon, form not named |
| Dex Sybaris | hitscan | 101 → 154 (×1.52) | +15 (14 %) | adding | adding | tested on the weapon, form not named |
| Sybaris Prime | hitscan | 114 → 165 (×1.44) | +15 (12 %) | adding | adding | tested on the weapon, form not named |
| Torid | hitscan | 115 → 82 (×0.71) | +51 (50 %) | multiplying | unsettled (wiki default: adding) | weak: the checklist says "Multiplicative" but names only "Projectile/AoE", not the form's beam; W:Torid limits "multiplicative" to the "regular form" |
| Vectis | projectile | 281 → 326 (×1.16) (body hit with the page's 150 + 3 × 25; the module holds placeholders) | +100 (40 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form's projectile |
| Vectis Prime | projectile | 455 → 383 (×0.84) (body hit: 150 + 3 orb ticks of 25; a head hit has 475 base before the head multiplier) | +200 (57 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form's projectile |
| Felarx | projectile | 912 → 840 (×0.92) | none | multiplying | **multiplying** | tested: numbers |
| Phenmor | projectile | 168 → 168 (×1.00) | none | adding | adding | tested on the weapon, form not named |
| Angstrum | projectile | 522 → 34 (×0.07) | +75 (71 %) | adding | **multiplying** | tested: numbers |
| Prisma Angstrum | projectile | 547 → 66 (×0.12) | +75 (60 %) | adding | **multiplying** | tested: numbers |
| Atomos | projectile | 32 → 748 (×23.33) | +24 (19 %) | adding | adding | tested: numbers |
| Ballistica | projectile | 108 → 768 (×7.14) | +30 (4 %) | adding, uncharged base | unsettled (the Prime multiplies) | weak: the checklist says "Additive" without a word on the form, but it says the same of the Prime, which was measured as multiplying |
| Rakta Ballistica | projectile | 330 → 955 (×2.89) | +10 (1 %) | adding, uncharged base | unsettled (the Prime multiplies) | weak: the checklist says "Additive" without a word on the form, but it says the same of the Prime, which was measured as multiplying |
| Ballistica Prime | projectile | 365 → 1,204 (×3.30) | +3 (0 %) | adding, uncharged base | **multiplying** | tested: numbers |
| Bronco | hitscan | 312 → 216 (×0.69) | +36 (62 %) | adding | adding | tested on the weapon, form not named |
| Bronco Prime | hitscan | 371 → 364 (×0.98) | +30 (47 %) | adding | adding | tested: numbers |
| Cestra | projectile | 27 → 100 (×3.71) | +10 (17 %) | adding | adding | tested: numbers |
| Despair | projectile | 64 → 352 (×5.54) | +60 (50 %) | adding | adding | tested: numbers |
| Dual Toxocyst | hitscan | 79 → 92 (×1.16) | +60 (44 %) | adding | adding | tested: numbers |
| Furis | hitscan | 21 → 162 (×7.73) | +28 (22 %) | adding | adding | tested: numbers |
| Mk1-Furis | hitscan | 14 → 84 (×6.15) | +34 (36 %) | adding | adding | tested on the weapon, form not named |
| Gammacor | projectile | 17 → 823 (×48.33) | +10 (11 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form's projectile |
| Synoid Gammacor | projectile | 25 → 1,080 (×42.86) | +10 (9 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form's projectile |
| Kunai | projectile | 48 → 94 (×1.96) | +80 (67 %) | adding | **multiplying** | tested: numbers |
| Mk1-Kunai | projectile | 42 → 55 (×1.30) | +80 (77 %) | adding | **multiplying** | tested: numbers |
| Lato | hitscan | 43 → 161 (×3.72) | +40 (38 %) | adding | adding | tested on the weapon, form not named |
| Lato Vandal | hitscan | 63 → 255 (×4.07) | +22 (22 %) | adding | adding | tested: numbers |
| Lato Prime | hitscan | 89 → 280 (×3.15) | +2 (2 %) | adding | adding | tested on the weapon, form not named |
| Lex | projectile | 156 → 1,600 (×10.26) | +80 (7 %) | adding | unsettled (wiki default: adding) | weak: the checklist says "Additive" but names only "Hitscan", not the form; the Prime was measured as adding |
| Lex Prime | projectile | 225 → 2,040 (×9.07) | +20 (2 %) | adding | adding | tested: numbers |
| Sicarus | hitscan | 35 → 56 (×1.61) | +50 (56 %) | adding | adding | tested on the weapon, form not named |
| Sicarus Prime | hitscan | 63 → 96 (×1.54) | +40 (40 %) | adding | adding | tested on the weapon, form not named |
| Stug | blob (radial data) | stacking blobs, see record | +300 (86 %) | none | none | tested: numbers |
| Vasto | hitscan | 104 → 277 (×2.66) | +66 (69 %) | adding | adding | tested on the weapon, form not named |
| Vasto Prime | hitscan | 144 → 698 (×4.85) | +24 (26 %) | adding | adding | tested: numbers |
| Zylok | hitscan | 151 → 1,200 (×7.94) | +76 (16 %) | adding | adding | tested on the weapon, form not named |
| Zylok Prime | hitscan | 245 → 1,636 (×6.67) | +30 (6 %) | adding | adding | tested: numbers |
| Laetum | projectile | 202 → 506 (×2.50) | none | adding | adding | tested: numbers |
| Onos | projectile | 300 → 6,064 (×20.21) (charged shot) | none | multiplying | **multiplying** (held beam); charged shot unsettled | checklist "Multiplicative" for "Projectile/AoE/Hitscan"; no numbers |

Reading the CO columns: "adding" means the bonus is added to Serration-type damage and skips the Evolution II flat; "multiplying" means it is a factor of its own and
includes the flat. The normal-attack column is the checklist's word for the weapon. Explosions: the blasts of Braton, Burston and Zylok take the bonus, but only on the enemy
the bullet hit (T); Latron's blast takes none (T). For the others the CO page gives a general rule (S, corrected by the verifier): "Projectile Explosion Radius" does not take CO, so nothing for
the blasts of Gorgon, Strun, Miter, Vectis, Atomos, Despair, Gammacor and Laetum; a hitscan explosion takes it "only on directly-hit target", which would cover Onos' charged shot.

- Verification: corrected (2026-12-28): all 69 rows recomputed by script from the module and the perk tables. The two Vectis rows differed (they counted only the direct hit, and plain Vectis used the placeholder);
  the flat column differed for plain Vectis only. The CO columns were compared with the catalogue and the checklist; 18 evidence cells were reworded, no "adding" or "multiplying" changed.

### 2.3 What the evidence says about projectiles and Condition Overload

The project owner's rule is: projectiles multiply, hitscan does not, explosions get nothing. For the direct hits of the 69 gun forms the sources give:

| Direct hit of the form (kind from the module) | Multiplying | Adding | Unsettled |
|---|---|---|---|
| Projectile, numbers for the form, or the form named in words | 14 variants: Dread, Felarx, Latron ×3, Miter, Paris ×3, Angstrum ×2, Ballistica Prime, Kunai ×2 (12 with numbers; Latron Wraith and Mk1-Paris by the checklist's "Multiplicative on Incarnon") | 5 variants, all with numbers: Atomos, Cestra, Despair, Laetum, Lex Prime | – |
| Projectile, checklist verdict for the weapon, and the checklist's shot type fits the form | Onos (held beam) | Boltor ×3, Phenmor, Mk1-Strun | – |
| Projectile, checklist verdict, but its shot type does not fit or the form is not mentioned | – | – | **13 variants: Gorgon ×3, Strun, Strun Prime, Strun Wraith, Vectis ×2, Gammacor ×2, Lex, Ballistica, Rakta Ballistica** |
| Hitscan | – | 29 variants (6 with numbers, 2 stated, 21 by the checklist's verdict on the weapon) | Torid (beam); Onos' charged shot |
| Stug | takes no CO at all | | |

- **Hitscan does not multiply:** holds for all 29 variants above. One possible exception: the module has Onos' charged shot as hitscan, and the checklist says "Multiplicative" for Onos with the shot types
  "Projectile/AoE/Hitscan"; no other Onos attack is hitscan. No page gives a number for it (IGT-68 can read it on the side).
- **Projectiles multiply:** holds for most forms whose own numbers are published (14 of 19 variants, 8 of 13 lines), but five have published numbers that add. If the weaker checklist verdicts are
  counted too, it is 15 to 10 variants and 9 to 8 lines, so the wiki does not show a clear rule for Incarnon projectiles. It says itself: "Projectile-based attacks tend to have CO-bonuses apply to them multiplicatively".
  Here the wiki and the owner disagree, and one measurement in the game decides (test R2-T2, control group).
- **The 13 projectile forms and the Torid beam are unsettled, not without any evidence** (corrected by the verifier). For adding speak: the checklist covers weapons "tested for multiplicative GunCO/CO interactions assuming
  Incarnon Form is unlocked" and says "Additive"; the CO page says "Anything not listed should be assumed to be Additive"; and for the three other forms with the same mismatch ("Hitscan" in the checklist, a
  projectile in the module) numbers exist and they add: Atomos, Cestra, Lex Prime. Against it: the checklist names a shot type these forms do not have, and for Ballistica Prime it says "Additive" without a remark although the
  catalogue measured its form as multiplying. Relatives help for six: Lex (the Prime adds), Strun ×3 (Mk1-Strun is listed as "Hitscan/Projectile/AoE", additive), the two Ballisticas (the Prime multiplies).
  Nothing helps for eight: Gorgon ×3, Vectis ×2, Gammacor ×2, Torid; for Torid there is the hint that `W:Torid` limits the multiplicative bonus to "direct hits and resulting clouds of regular form".
- Among normal attacks, Dera and Dera Vandal have the same mismatch: a projectile in the module, "Hitscan" in the checklist.
- The catalogue on the CO page labels the forms of Bronco Prime, Dual Toxocyst, Furis, Lato Vandal, Vasto Prime and Zylok Prime "Projectile". The weapon module has them as hitscan. Anyone who
  reads only that table sees six projectiles that add, which are not projectiles.
- **Explosions get nothing:** this is the wiki's general rule for projectile weapons (CO page: "Projectile Explosion Radius" under "Attacks That Don't Apply CO"; `W:Damage/Calculation`: "There are some bonuses that only affect
  direct hit and not AoE such as Condition Overload"). Latron's blast is the stated Incarnon case. The exception is the explosion of a hitscan shot, on the enemy the shot itself hit: Braton, Burston and Zylok, with numbers.

- Verification: corrected (2026-12-28): the CO page and every checklist row of the 69 variants read, counts redone by hand. The groups are as the researcher had them; "no evidence" for 14 forms, "without exception" for hitscan and the silence
  about explosions were wrong (see "Refuted during verification").

### 2.4 Lookup table: melee

All 14 Genesis lines get +100 % melee damage in the form, added to Pressure Point (`W:Skana_Incarnon_Genesis`), and 10 to 25 % sprint and parkour speed. The native four get other bonuses.

| Weapon | Base damage per hit | Form: base damage factor before mods | Form: other bonuses | Largest flat of Evolution II (share of base) | Does the flat work? | Damage besides the strikes |
|---|---|---|---|---|---|---|
| Ack & Brunt | 149 | ×2 (+100 %) | – | +150 (50 %) | strikes yes, axes no (S) | axe 149 + 303 Heat |
| Anku | 170 | ×2 (+100 %) | after a slide hit: +3 range, forced Slash, 6 s | +50 (23 %) | assumed yes (A) | – |
| Bo | 140 | ×2 (+100 %) | +4 range, +50 % heavy efficiency | +110 (44 %) | assumed yes (A) | – |
| Mk1-Bo | 90 | ×2 (+100 %) | +4 range, +50 % heavy efficiency | +90 (50 %) | assumed yes (A) | – |
| Bo Prime | 176 | ×2 (+100 %) | +4 range, +50 % heavy efficiency | +34 (16 %) | assumed yes (A) | – |
| Ceramic Dagger | 140 | ×2 (+100 %) | – | +120 (46 %) | strikes yes, daggers no, except the +80 (S) | 2 daggers per heavy: 350 + 350 Heat each |
| Destreza | 158 | ×2 (+100 %) | +10 % Puncture per heavy kill, up to +300 % | +50 (24 %) | **disputed** (page: no; patch note: yes) | 5 rapiers per heavy, 4.5 × base each |
| Destreza Prime | 170 | ×2 (+100 %) | +10 % Puncture per heavy kill, up to +300 % | +40 (19 %) | **disputed** (page: no; patch note: yes) | 5 rapiers per heavy, 4.5 × base each |
| Dual Ichor | 122 | ×2 (+100 %) | – | +90 (42 %) | clouds yes (S), strikes assumed yes (A) | cloud on kill: 350 Toxin, 7 s |
| Furax | 135 | ×2 (+100 %) | +90 % heavy slam efficiency | +110 (45 %) | assumed yes (A) | field after heavy slam: 50 Heat per second, 7 s |
| Mk1-Furax | 90 | ×2 (+100 %) | +90 % heavy slam efficiency | +100 (53 %) | assumed yes (A) | field after heavy slam: 50 Heat per second, 7 s |
| Furax Wraith | 139 | ×2 (+100 %) | +90 % heavy slam efficiency | +65 (32 %) | assumed yes (A) | field after heavy slam: 50 Heat per second, 7 s |
| Hate | 230 | ×2 (+100 %) | – | +30 (12 %) | strikes yes, blades no (S) | blade per combo strike: 130 + 130 Heat, × stance |
| Magistar | 210 | ×2 (+100 %) | +30 initial combo, +50 % wind-up speed | +100 (32 %) | assumed yes (A) | – |
| Sancti Magistar | 240 | ×2 (+100 %) | +30 initial combo, +50 % wind-up speed | +20 (8 %) | assumed yes (A) | – |
| Nami Solo | 172 | ×2 (+100 %) | +3 range | +80 (32 %) | assumed yes (A) | – |
| Obex | 120 | ×2 (+100 %) | – | +50 (29 %) | **no** (S) | finishers hit everyone within 12 m |
| Prisma Obex | 150 | ×2 (+100 %) | – | +10 (6 %) | **no** (S) | finishers hit everyone within 12 m |
| Okina | 140 | ×2 (+100 %) | – | +60 (30 %) | strikes **no**, daggers yes (S) | dagger on kill: base + base Cold, 11 Cold stacks |
| Okina Prime | 184 | ×2 (+100 %) | – | +20 (10 %) | strikes **no**, daggers yes (S) | dagger on kill: base + base Cold, 11 Cold stacks |
| Sibear | 270 | ×2 (+100 %) | +50 % wind-up speed | +20 (7 %) | assumed yes (A) | – |
| Skana | 120 | ×2 (+100 %) | – | +100 (45 %) | assumed yes (A) | – |
| Prisma Skana | 170 | ×2 (+100 %) | – | +100 (37 %) | assumed yes (A) | – |
| Skana Prime | 210 | ×2 (+100 %) | – | +10 (5 %) | assumed yes (A) | – |
| Praedos | 200 | ×1 | +3 range, +40 % attack speed | none | – | – |
| Innodem | 360 | ×1 | +3 range, +40 % attack speed | none | – | aim-glide dagger 360 Radiation |
| Ruvox | 170 | ×1 | +3 range, attack speed ×0.65, Impact becomes Puncture | none | – | – |
| Thalys | 300 | ×1 | +3 range, +40 % attack speed | none | – | shards: 225 on other enemies |

- Verification: confirmed (2026-12-28): 28 of 28 base values, flats and shares match my script; form bonuses read on the 18 pages. One cell reworded (Dual Ichor: the page states the flat for the clouds, not for the strikes).

## 3. Records

Bold attack names are Incarnon form attacks. † = the module has no such attack; the values are from the page. "Magazine" of a form is its number of rounds; * = from the page because
the module lacks it. Totals are per pellet, crit and status chance are per pellet, unmodded. "needs none" = the perk does not change damage on one target. The normal rules for every Genesis gun: the form is
entered with Alternate Fire at any gauge level, the switch takes as long as a reload, both switches refill the normal magazine, individual multishot pellets charge the gauge, and the gauge and the form
survive holstering but not death (the same text on each page).

- Verification: confirmed with small corrections (2026-12-28): 221 of 221 attack rows equal the module field by field (my own parser), the other 9 rows (†) equal the pages; 456 of 456 perk names, evolutions, texts and values
  equal the pages; gauge numbers, form durations and heavy / slide values equal the pages and the module. The notes, conditions and buckets were compared by hand with the page notes: no wrong bucket; corrected were one coverage label
  (Dual Toxocyst Ready Retaliation), the Dual Ichor cloud note, two references, and additions for Phenmor and Felarx.

### 3.1 Primary weapons

#### 3.1.1 Boar

- **Variants (column order of all values):** Boar, Boar Prime. Source: `W:Boar_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 3 rounds per hit, 50 hits fill 150 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 18.8 to 20 s (calculated).
- **Form:** Three short beams that lock on enemies within 10° of the reticle, 20 m, each chaining to 2 more enemies at 80 % of the previous hit; Shotgun Chipflip still works ("The extra beams produced help count towards the pellet requirement"). Whether all three beams hit one lone target is not stated (test R2-T8).
- **Flat damage of Evolution II reaches:** A: the form's beam is not named by the page.
- **Condition Overload type bonuses:** all: normal adding; form (hitscan) **adding** (tested on the weapon, form not named).
- **Bugs and notes:** The arsenal text gives +10 for the reload half of Reified Bane; the page says it is +14.
- **In our documents:** 06 §7.1 (beam ramp); R2-IN-09

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Boar | Normal Attack | hitscan, Auto | IMP 12.1, PUN 3.3, SLA 6.6 | 22 | 10 % | 1.5x | 7.5 % | 4.17 | 20 | 8 | falloff 100 % → 50 % (15–25 m) |
| Boar | **Incarnon Form** | hitscan, Held | HEA 20 | 20 | 18 % | 1.8x | 20 % | 7.5 | 150 | 1 | – |
| Boar Prime | Normal Attack | hitscan, Auto | IMP 26, PUN 6, SLA 8 | 40 | 15 % | 2x | 11.25 % | 4.67 | 20 | 8 | falloff 100 % → 30 % (18–25 m) |
| Boar Prime | **Incarnon Form** | hitscan, Held | HEA 30 | 30 | 20 % | 2.2x | 24 % | 8 | 150 | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Reified Bane | Increase Base Damage by +10. On Reload From Empty: Increase Base Damage by +14. | second half: on reload from empty; until a partial reload | X; X | note | AC-33 |
| 2 | Fortress Salvo | Increase Base Damage by +16. With Armor Over 450: +4 Punch Through. | with Armor Over 450 | X | text | rule of 01 §4.6 |
| 3 | Ready Retaliation | On Reload From Empty: +100% Reload Speed. | on Reload From Empty | ΣRL | note | AC-33 |
| 3 | Mercenary Chamber | Increase Base Ammo Capacity to 195. | – | none | – | needs none |
| 3 | Practiced Grip | Increase Accuracy by +50%. | – | none | – | needs none |
| 4 | Elemental Balance | Increase Base Status Chance by +12% per projectile. Increase Base Status Chance by +96% for Incarnon Form. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Critical Parallel | Increase Base Critical Chance by +20%. Increase Base Critical Damage Multiplier by +0.5x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +10%. Increase Base Status Chance by +6% per projectile. Increase Base Status Chance by +48% for Incarnon Form. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |

#### 3.1.2 Boltor

- **Variants (column order of all values):** Boltor, Telos Boltor, Boltor Prime. Source: `W:Boltor_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 8 rounds per hit, 20 hits fill 160 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 14.1 to 16 s (calculated).
- **Form:** Full-auto pseudo-shotgun, 3 base pellets.
- **Flat damage of Evolution II reaches:** A: per pellet of the form (pattern of Soma and Vasto). The flat is large here: base Boltor pellet 4, with Hunter's Mantra 22.
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **adding** (tested on the weapon, form not named).
- **Bugs and notes:** Patch (Galvanized Aptitude page): "Fixed triggering Galvanized Aptitude on the Telos Boltor Incarnon granting it far more direct hit damage (at times tenfold) than intended". Status perks on the 3-pellet form: page is silent on division (R2-IN-02, test R2-T3).
- **In our documents:** AC-33; R2-IN-02

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Boltor | Normal Attack | projectile, Auto | IMP 2.5, PUN 20, SLA 2.5 | 25 | 10 % | 1.8x | 14 % | 8.75 | 60 | 1 | – |
| Boltor | **Incarnon Form** | projectile, Auto | IMP 0.4, PUN 1.2, SLA 2.4 | 4 | 22 % | 2.8x | 9.33 % | 10 | 160 | 3 | punch-through 0.6 m |
| Telos Boltor | Normal Attack | projectile, Auto | IMP 3, PUN 27 | 30 | 30 % | 2.4x | 16 % | 9.33 | 90 | 1 | – |
| Telos Boltor | **Incarnon Form** | projectile, Auto | IMP 2, PUN 6, SLA 12 | 20 | 36 % | 3.2x | 10.67 % | 10.33 | 160 | 3 | punch-through 0.6 m |
| Boltor Prime | Normal Attack | projectile, Auto | IMP 4.6, PUN 41.4 | 46 | 12 % | 2x | 34 % | 10 | 60 | 1 | – |
| Boltor Prime | **Incarnon Form** | projectile, Auto | IMP 2.4, PUN 7.2, SLA 14.4 | 24 | 24 % | 3x | 20 % | 11.33 | 160 | 3 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Hunter's Mantra | Increase Base Damage by +18 / 4 / 4. With Channeled Ability active: Punch Through +4 and +40% Accuracy. | with Channeled Ability active | X | text | rule of 01 §4.6 |
| 2 | Crimson Overture | Increase Base Damage by +12 / 0 / 0. On Kill: +25% Ammo Efficiency for 5s. Stacks up to 3x. | on kill; 3 stacks; 5 s; not in the form | X; AE | rule | AC-33 |
| 3 | Swift Deliverance | +60% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Extended Volley | Increase Base Magazine Capacity by +20. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Rapid Reinforcement | +60% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 4 | Elemental Balance | Increase Base Status Chance by +20 / 20 / 18%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +8 / 4 / 10%. Increase Base Status Chance by +8 / 4 / 10%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +12 / 6 / 14%. | – | CC0+ | text | rule of 02 §4.2 |

#### 3.1.3 Braton

- **Variants (column order of all values):** Braton, Mk1-Braton, Braton Vandal, Braton Prime. Source: `W:Braton_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 10 rounds per hit, 20 hits fill 200 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 35.3 to 42.8 s (calculated).
- **Form:** Hitscan bullet plus a 3 m Heat blast, falloff 100 % to 90 %; with punch-through the blast happens at the first object only.
- **Flat damage of Evolution II reaches:** T: both form attacks. CO catalogue lists the blast at 74 = 70 + 4 (Braton Prime, Daring Reverie inactive).
- **Condition Overload type bonuses:** Braton, Mk1-Braton, Braton Vandal: normal adding; form (hitscan) **adding** (tested on the weapon; the CO page also names "Braton's Incarnon Mode"); Braton Prime: normal adding; form (hitscan) **adding** (stated).
- **Bugs and notes:** "Galvanized Aptitude's GunCO effect doesn't apply to the base damage bonuses from either Evolution II perk" (Braton Prime form).
- **In our documents:** 04 §2.14 row 11, §3.2 (Munitions Grit); AC-65

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Braton | Normal Attack | hitscan, Auto | IMP 7.92, PUN 7.92, SLA 8.16 | 24 | 12 % | 1.6x | 6 % | 8.75 | 45 | 1 | – |
| Braton | **Incarnon Form** | hitscan, Auto | IMP 20, PUN 2, SLA 28 | 50 | 30 % | 3x | 12 % | 5 | 200 | 1 | – |
| Braton | **Incarnon Form AoE** | radial | HEA 50 | 50 | 30 % | 3x | 12 % | 5 | – | 1 | radius 3 m; falloff 100 % → 90 % (0–3 m) |
| Mk1-Braton | Normal Attack | hitscan, Auto | IMP 4.5, PUN 4.5, SLA 9 | 18 | 8 % | 1.5x | 5 % | 7.5 | 60 | 1 | – |
| Mk1-Braton | **Incarnon Form** | hitscan, Auto | IMP 20, PUN 2, SLA 28 | 50 | 20 % | 2.4x | 10 % | 5 | 200 | 1 | – |
| Mk1-Braton | **Incarnon Form AoE** | radial | HEA 50 | 50 | 20 % | 2.4x | 10 % | 5 | – | 1 | radius 3 m; falloff 100 % → 90 % (0–3 m) |
| Braton Vandal | Normal Attack | hitscan, Auto | IMP 12.25, PUN 1.75, SLA 21 | 35 | 16 % | 2x | 16 % | 7.5 | 50 | 1 | – |
| Braton Vandal | **Incarnon Form** | hitscan, Auto | IMP 26, PUN 2.6, SLA 36.4 | 65 | 38 % | 3.2x | 22 % | 4.67 | 200 | 1 | – |
| Braton Vandal | **Incarnon Form AoE** | radial | HEA 65 | 65 | 38 % | 3.2x | 22 % | 4.67 | – | 1 | radius 3 m; falloff 100 % → 90 % (0–3 m) |
| Braton Prime | Normal Attack | hitscan, Auto | IMP 1.75, PUN 12.25, SLA 21 | 35 | 12 % | 2x | 26 % | 9.58 | 75 | 1 | – |
| Braton Prime | **Incarnon Form** | hitscan, Auto | IMP 28, PUN 2.8, SLA 39.2 | 70 | 30 % | 3x | 30 % | 5.67 | 200 | 1 | – |
| Braton Prime | **Incarnon Form AoE** | radial | HEA 70 | 70 | 30 % | 3x | 30 % | 5.67 | – | 1 | radius 3 m; falloff 100 % → 90 % (0–3 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Daring Reverie | Increase Base Damage by +24 / 28 / 12 / 4. With Channeled Ability active: Increase Base Damage by +30 / 22 / 34 / 38. +50% Ammo Efficiency. | second half: a channelled ability drains energy | X; X; AE (not in the form) | text | AC-33 |
| 2 | Munitions Grit | Increase Base Damage by +14 / 20 / 8 / 2. Multishot consumes ammo directly from Capacity and does +60 / 48 / 58 / 54% Damage. +20% Multishot. | pellets made by multishot | X; G (multiplies those pellets); ΣMS +0.20; ammo cost | note | 04 §3.2, §5.12 (multishot +20 % missing: AC-33) |
| 3 | Mercenary Chamber | Increase Base Ammo Capacity to 675 / 600 / 750 / 1125. | – | none | – | needs none |
| 3 | Void's Guidance | +60% Accuracy. -60% Recoil. | – | none | – | needs none |
| 3 | Gunsmoke Pick Up | On Punch Through Hit: 20% chance for 10% Ammo restored. | on punch-through hit, 20 %; not in the form | reserve ammo: no damage | – | needs none |
| 4 | Critical Parallel | Increase Base Critical Chance by +16 / 18 / 16 / 18%. Increase Base Critical Damage Multiplier by +0.4 / 0.5 / 0.4 / 0.2x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |
| 4 | Prelude of Might | With Critical Chance Below 50%: Increase Base Critical Damage Multiplier by +3.4 / 3.3 / 3.0 / 3.0x. | with Critical Chance Below 50% | CDM0+ | text | 02 §4.3 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +10 / 12 / 10 / 10%. Increase Base Status Chance by +12 / 12 / 12 / 14%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |

#### 3.1.4 Burston

- **Variants (column order of all values):** Burston, Burston Prime. Source: `W:Burston_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 30 rounds per hit, 20 hits fill 600 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 30 s (calculated).
- **Form:** Full auto, hitscan plus a 2 m Heat blast; the blast "does not benefit from Multishot bonuses", 1x headshots, stops at the first enemy.
- **Flat damage of Evolution II reaches:** T: both form attacks. CO catalogue lists the blast at 55 = 13 + 42 (Burston Prime). With base Burston the flat is 42 of 45 damage per hit.
- **Condition Overload type bonuses:** all: normal adding; form (hitscan) **adding** (tested on the weapon, form not named).
- **Bugs and notes:** Module gives the blast falloff 100 % to 100 % on Burston and 100 % to 0 % on Burston Prime; the page says 100 % to 0 % for both.
- **In our documents:** 04 §2.14 row 14; AC-34, AC-65

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Burston | Normal Attack | hitscan, Burst | IMP 10, PUN 10, SLA 10 | 30 | 6 % | 1.6x | 18 % | 5 | 45 | 1 | burst 3, 0.061 s |
| Burston | **Incarnon Form** | hitscan, Auto | HEA 3 | 3 | 30 % | 3x | 30 % | 20 | 600 | 1 | – |
| Burston | **Incarnon Form Radial Attack** | radial | HEA 3 | 3 | 30 % | 3x | 30 % | 20 | – | 1 | radius 2 m; falloff 100 % → 100 % (0–2 m) |
| Burston Prime | Normal Attack | hitscan, Burst | IMP 13.8, PUN 13.8, SLA 18.4 | 46 | 18 % | 1.8x | 30 % | 5 | 45 | 1 | burst 3, 0.04 s |
| Burston Prime | **Incarnon Form** | hitscan, Auto | HEA 13 | 13 | 28 % | 3x | 30 % | 20 | 600 | 1 | – |
| Burston Prime | **Incarnon Form Radial Attack** | radial | HEA 13 | 13 | 28 % | 3x | 30 % | 20 | – | 1 | radius 2 m; falloff 100 % → 0 % (0–2 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Forceful Finality | Increase Base Damage by +42. +5 Base Multishot on final magazine burst. | second half: last burst of the magazine; not in the form | X; MS0+ +5 | note | AC-33 |
| 2 | Fortress Salvo | Increase Base Damage by +42. With Armor Over 450: +2 Punch Through. | with Armor Over 450 | X | text | rule of 01 §4.6 |
| 3 | Extended Volley | Increase Base Magazine Capacity by +21. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Ready Retaliation | On Reload From Empty: +100% Reload Speed. | on Reload From Empty | ΣRL | rule | AC-33 |
| 3 | Kinetic Battle | -50% Weapon Recoil. | – | none | – | needs none |
| 4 | Reaver's Rapture | On Full Burst Hit: +20% Damage, resets on Reload. | every bullet of a burst hits; 5 stacks; reset on reload; not built in the form | A | note | AC-33 |
| 4 | Absolute Valor | Increase Base Critical Chance by +22%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Fatal Affliction | +40% Direct Damage per Status Type affecting the target. | – | C (0.40·n) | rule | AC-34 |

#### 3.1.5 Dera

- **Variants (column order of all values):** Dera, Dera Vandal. Source: `W:Dera_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 2 rounds per hit, 25 hits fill 50 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 25 s (calculated).
- **Form:** Semi-continuous hitscan shots with added Magnetic; "Despite the Incarnon form description saying it fires beams, it is not a Beam Weapon".
- **Flat damage of Evolution II reaches:** A: every attack of the form; no page says so.
- **Condition Overload type bonuses:** all: normal adding; form (hitscan) **adding** (tested on the weapon, form not named).
- **In our documents:** AC-33

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Dera | Normal Attack | projectile, Auto | IMP 6, PUN 22.5, SLA 1.5 | 30 | 8 % | 1.6x | 22 % | 11.25 | 45 | 1 | – |
| Dera | **Incarnon Form** | hitscan, Auto | IMP 40, MAG 80, PUN 130, SLA 80 | 330 | 22 % | 3x | 18 % | 2 | 50 | 1 | punch-through 3 m |
| Dera Vandal | Normal Attack | projectile, Auto | IMP 6.4, PUN 24, SLA 1.6 | 32 | 8 % | 2x | 30 % | 11.25 | 60 | 1 | – |
| Dera Vandal | **Incarnon Form** | hitscan, Auto | IMP 50, MAG 90, PUN 140, SLA 90 | 370 | 30 % | 3x | 22 % | 2 | 50 | 1 | punch-through 3 m |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Crimson Overture | Increase Base Damage by +8 / 6. On Kill: +25% Ammo Efficiency for 5s. Stacks up to 3x. | on kill; 3 stacks; 5 s; not in the form | X; AE | rule | AC-33 |
| 2 | Paragon Essence | Increase Base Damage by +6 / 4. On Status Effect: +5% Fire Rate for 5s. Stacks up to 6x. | on status proc; 6 stacks; 5 s | X; ΣFR +0.05 per stack | note | AC-33 |
| 3 | Swift Deliverance | +50% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Extended Volley | Increase Base Magazine Capacity by +22 / 30. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Evolved Autoloader | +50% Magazine Reloaded per second when Holstered. | – | none while the weapon is held | – | needs none |
| 4 | Deathtrap Trigger | Increase Base Critical Chance by +14%. Increase Base Critical Damage Multiplier by +0.6 / 0.4x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |
| 4 | High Ground | Increase Base Critical Chance by 25% of current Status Chance, up to 35%. | – | CC0+ = min(0.35, 0.25·SC) | text | AC-33 |
| 4 | Elemental Balance | Increase Base Status Chance by +18 / 14%. | – | SC0+ | text | rule of 02 §4.6 |

#### 3.1.6 Dread

- **Variants (column order of all values):** Dread. Source: `W:Dread_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 5 rounds per hit, 4 hits fill 20 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 25.3 s (calculated).
- **Form:** Wide projectile, infinite body punch-through, not silent, headshot multiplier 1x, no partial charge. "The Incarnon mode does not interact with the combo mechanic whatsoever" (the consecutive-hit ×2 / ×3 is frozen, W:Dread).
- **Flat damage of Evolution II reaches:** A for the form (the page says the second half of Hitman's Opportunity ignores it).
- **Condition Overload type bonuses:** all: normal adding, uncharged base; form (projectile) **multiplying** (tested: numbers).
- **In our documents:** 04 §5.12, §2.14 row 36, OQ-442; 02 §4.5 (1x list); AC-08

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Dread | Uncharged Shot | projectile, Semi-Auto | IMP 16.8, PUN 16.8, SLA 134.4 | 168 | 50 % | 2x | 20 % | 1 | 1 | 1 | – |
| Dread | Charged Shot | projectile, Charge | IMP 16.8, PUN 16.8, SLA 302.4 | 336 | 50 % | 2x | 20 % | 1 | 1 | 1 | charge 0.5 s; punch-through 2.5 m |
| Dread | **Incarnon Form Charged Shot** | projectile, Charge | HEA 200, IMP 100, SLA 100 | 400 | 50 % | 3x | 30 % | 1.5 | 20 | 1 | charge 0.6 s |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Hitman's Opportunity | Increase Base Damage by +70. +100% Damage to enemies below half Health. | second half: target below 50 % health | X; C +1.00 (ignores the flat) | note | 04 §2.1, §5.12 |
| 2 | Stalker's Resentment | Increase Base Damage by +50. With Hate and Despair Equipped: Hits increase Base Damage by +10 and Fire Rate by +10%, stacks up to 5x. Resets on missed shot. | Hate and Despair equipped, per hit; 5 stacks; reset on a missed shot | X; X per stack; ΣFR per stack | rule | AC-33 |
| 3 | Swift Deliverance | +30% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Marksman's Focus | -30% Zoom. | – | none | – | needs none |
| 3 | Hitman's Hoard | Increase Base Ammo Capacity to 144. | – | none | – | needs none |
| 4 | Survivor's Edge | Increase Base Critical Chance by +10%. Increase Base Status Chance by +10%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Elemental Balance | Increase Base Status Chance by +24%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Zeroed In | Increase Base Critical Damage Multiplier by +1x. | – | CDM0+ | text | rule of 02 §4.3 |

#### 3.1.7 Gorgon

- **Variants (column order of all values):** Gorgon, Gorgon Wraith, Prisma Gorgon. Source: `W:Gorgon_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 2/3 rounds per hit, 30 hits fill 20 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 17.1 to 24 s (calculated).
- **Form:** Projectile impact, then a 5 m Heat blast after 1.1 / 0.9 / 0.8 s with a forced Heat proc, falloff 100 % to 90 %. Holding fire keeps shooting (since the change of trigger to automatic).
- **Flat damage of Evolution II reaches:** A: neither the impact nor the blast is named.
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **unsettled** (wiki default: adding; the checklist says "Additive" but names only "Hitscan", see 2.3).
- **Bugs and notes:** Gauge gain is 2/3, stored as 0.66 (R2-IN-11).
- **In our documents:** AC-33; R2-IN-03

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Gorgon | Fully Spooled | hitscan, Auto-Spool | IMP 18.75, PUN 3.75, SLA 2.5 | 25 | 17 % | 1.5x | 9 % | 12.5 | 90 | 1 | – |
| Gorgon | **Incarnon Form** | projectile, Auto-Charge | IMP 20, PUN 60, SLA 20 | 100 | 21 % | 1.9x | 19 % | 0.833 | 20 | 1 | – |
| Gorgon | **Incarnon Form AoE** | radial | HEA 750 | 750 | 21 % | 1.9x | 19 % | 0.833 | – | 1 | forced Heat; delay 1.1 s; radius 5 m; falloff 100 % → 90 % (0–5 m) |
| Gorgon Wraith | Fully Spooled | hitscan, Auto-Spool | IMP 22.95, PUN 2.7, SLA 1.35 | 27 | 15 % | 1.9x | 21 % | 13.33 | 90 | 1 | – |
| Gorgon Wraith | **Incarnon Form** | projectile, Auto-Charge | IMP 25, PUN 75, SLA 25 | 125 | 19 % | 2.1x | 27 % | 1 | 20 | 1 | – |
| Gorgon Wraith | **Incarnon Form AoE** | radial | HEA 750 | 750 | 19 % | 2.1x | 27 % | 1 | – | 1 | forced Heat; delay 0.9 s; radius 5 m; falloff 100 % → 90 % (0–5 m) |
| Prisma Gorgon | Fully Spooled | hitscan, Auto-Spool | IMP 17.25, PUN 3.45, SLA 2.3 | 23 | 30 % | 2.3x | 15 % | 14.17 | 120 | 1 | – |
| Prisma Gorgon | **Incarnon Form** | projectile, Auto-Charge | IMP 15, PUN 45, SLA 15 | 75 | 27 % | 2.3x | 21 % | 1.167 | 20 | 1 | – |
| Prisma Gorgon | **Incarnon Form AoE** | radial | HEA 700 | 700 | 27 % | 2.3x | 21 % | 1.167 | – | 1 | forced Heat; delay 0.8 s; radius 5 m; falloff 100 % → 90 % (0–5 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Hunter's Mantra | Increase Base Damage by +10 / 5 / 5. With Channeled Ability Active: +3 Punch Through, +40% Accuracy. | with Channeled Ability Active | X | text | rule of 01 §4.6 |
| 2 | Hoplite Virtue | Increase Base Damage by +10 / 5 / 5. On Shield Break: Increase Base Damage by +13 / 8 / 8 for 8s. | second half: on Shield Break; 8 s | X; X | text | AC-33 |
| 3 | Resonant Restore | On Reload From Empty: Increase Base Magazine Capacity by +15. Stacks up to 3x. | on reload from empty; 3 stacks; not in the form | Mag (base) +15 per stack | rule | AC-170 |
| 3 | Rapid Reinforcement | +50% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 3 | Void's Guidance | -50% Weapon Recoil. | – | none | – | needs none |
| 4 | Survivor's Edge | Increase Base Critical Chance by +8 / 8 / 2%. Increase Base Status Chance by +9 / 6 / 6%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Elemental Balance | Increase Base Status Chance by +16 / 14 / 12%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Absolute Valor | Increase Base Critical Chance by +14 / 14 / 6%. | – | CC0+ | text | rule of 02 §4.2 |

#### 3.1.8 Latron

- **Variants (column order of all values):** Latron, Latron Wraith, Latron Prime. Source: `W:Latron_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 5 rounds per hit, 8 hits fill 40 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 10.9 to 12 s (calculated).
- **Form:** Slow bouncing projectile: Impact hit, then a 4 m Heat and Puncture blast, up to 6 explosions per shot; no punch-through; forced Impact proc on collision (page: all variants; module: Prime only).
- **Flat damage of Evolution II reaches:** A: every attack of the form; no page says so.
- **Condition Overload type bonuses:** Latron, Latron Prime: normal adding; form (projectile) **multiplying** (tested: numbers); Latron Wraith: normal adding; form (projectile) **multiplying** (stated).
- **Bugs and notes:** "Extra projectiles generated by multishot will always use the stats of the Latron even when using the Prime variant" (R2-IN-01). Double Tap: "Only the AoE benefits, not the direct damage" (R2-IN-06). CO "does not apply for Latron's AoE in any way".
- **In our documents:** 04 §2.14 row 49; NF-2; AC-34, AC-61; R2-IN-01, R2-IN-06, R2-IN-07

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Latron | Normal Attack | hitscan, Semi-Auto | IMP 8.25, PUN 38.5, SLA 8.25 | 55 | 12 % | 2x | 12 % | 4.17 | 15 | 1 | – |
| Latron | **Incarnon Form** | projectile, Semi-Auto | IMP 50 | 50 | 32 % | 3x | 24 % | 3.33 | 40 | 1 | – |
| Latron | **Incarnon Form AoE** | radial | HEA 40, PUN 40 | 80 | 32 % | 3x | 24 % | 3.33 | – | 1 | radius 4 m; falloff 100 % → 80 % (0–4 m) |
| Latron Wraith | Normal Attack | hitscan, Semi-Auto | IMP 15.5, PUN 43.4, SLA 3.1 | 62 | 26 % | 2.8x | 14 % | 5 | 15 | 1 | – |
| Latron Wraith | **Incarnon Form** | projectile, Semi-Auto | IMP 50 | 50 | 48 % | 3.4x | 28 % | 3.67 | 40 | 1 | – |
| Latron Wraith | **Incarnon Form AoE** | radial | HEA 50, PUN 50 | 100 | 48 % | 3.4x | 28 % | 3.67 | – | 1 | radius 4 m; falloff 100 % → 80 % (0–4 m) |
| Latron Prime | Normal Attack | hitscan, Semi-Auto | IMP 9, PUN 72, SLA 9 | 90 | 22 % | 2.8x | 26 % | 4.17 | 15 | 1 | – |
| Latron Prime | **Incarnon Form** | projectile, Semi-Auto | IMP 50 | 50 | 44 % | 3.4x | 30 % | 3.33 | 40 | 1 | forced Impact |
| Latron Prime | **Incarnon Form AoE** | radial | HEA 70, PUN 70 | 140 | 44 % | 3.4x | 30 % | 3.33 | – | 1 | radius 4 m; falloff 100 % → 80 % (0–4 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Riddled Target | Increase Base Damage by +48 / 12 / 6. On Puncture Status Effect: +25% Multishot for 8s. Stacks up to 4x. | second half: on Puncture proc; 4 stacks; 8 s | X; ΣMS +0.25 per stack | note | AC-33 |
| 2 | Swift Punishment | Increase Base Damage by +48 / 12 / 6. With Sprint Speed 1.2 or Higher: +30% Direct Damage per Status Type affecting the target. | second half: sprint speed ≥ 1.1 (the text says 1.2) | X; C +0.30·n | note | 04 §2.1 (speed condition: AC-34) |
| 3 | Marksman's Hand | -60% Weapon Recoil. | – | none | – | needs none |
| 3 | Extended Volley | Increase Base Magazine Capacity by +15. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Marksman's Focus | -30% Zoom. | – | none | – | needs none |
| 4 | Flensing Spikes | Remove 20% of enemy Armor per Puncture Status. | per Puncture stack on the target | armor strip 0.20 per stack (05 §9) | rule | AC-33 |
| 4 | Deadhead | +100% Headshot Damage. | – | ΣHS | note | AC-33 |
| 4 | Critical Parallel | Increase Base Critical Chance by +30 / 24 / 24%. Increase Base Critical Damage Multiplier by +0.6 / 0.2 / 0.2x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |

#### 3.1.9 Miter

- **Variants (column order of all values):** Miter. Source: `W:Miter_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 5 rounds per hit, 4 hits fill 20 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 6 s (calculated).
- **Form:** Full-auto homing saw blades; each explodes twice (3 m Heat, falloff 100 % to 80 %) and rebounds to other enemies.
- **Flat damage of Evolution II reaches:** A: every attack of the form; no page says so.
- **Condition Overload type bonuses:** all: normal adding, uncharged base; form (projectile) **multiplying** (tested: numbers).
- **Bugs and notes:** "The Incarnon Evolution III perk Ready Retaliation does not work, granting no reload speed" (W:Miter). Arsenal shows only form stats.
- **In our documents:** 06 §4.3 (magazine 20), §6.6; 04 §2.14 row 52; NF-2; R2-IN-12

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Miter | Uncharged Shot | projectile, Charge | IMP 20, PUN 10, SLA 70 | 100 | 5 % | 2x | 20 % | 2.5 | 20 | 1 | – |
| Miter | Charged Shot | projectile, Charge | IMP 25, PUN 25, SLA 450 | 500 | 10 % | 2x | 50 % | 2.5 | 20 | 1 | charge 0.75 s; punch-through 2.5 m |
| Miter | **Incarnon Form** | projectile, Auto | IMP 12, PUN 6, SLA 42 | 60 | 20 % | 3.3x | 56 % | 3.33 | 20* | 1 | – |
| Miter | **Incarnon Form Radial Attack** | radial | HEA 80 | 80 | 20 % | 3.3x | 56 % | 3.33 | – | 1 | radius 3 m; falloff 100 % → 80 % (0–3 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Swift Sawblades | Increase Base Damage by +77. With Channeled Ability active: +70% Fire Rate. | second half: with Channeled Ability active | X; ΣFR | text | AC-33 |
| 2 | Plentiful Mayhem | Increase Base Damage by +57. Multishot consumes ammo directly from Capacity and increases Damage by +20. | pellets made by multishot | X; flat +20 after base damage mods, no bucket in the spec; ammo cost | note | AC-33 |
| 3 | Swift Deliverance | +50% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Ready Retaliation | On Reload from Empty: +100% Reload Speed. | on reload from empty | ΣRL +1.00 by the text; W:Miter says it does not work | note | AC-33 |
| 3 | Mercenary Chamber | Increase Base Ammo Capacity to 160. | – | none | – | needs none |
| 4 | Sawblade Storm | Hold charged shot for 1s to increase area of effect. | charged shot held 1 s more; not in the form | extra 1400 Blast explosion per bounce, 5 m: a new attack, not a bucket | note | **not covered anywhere** |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +22%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Critical Parallel | Increase Base Critical Chance by +12%. Increase Base Status Chance by +12%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |

#### 3.1.10 Paris

- **Variants (column order of all values):** Paris, Mk1-Paris, Paris Prime. Source: `W:Paris_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 5 rounds per hit, 4 hits fill 20 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 36 s (calculated).
- **Form:** Wide projectile, infinite body punch-through, not silent, headshot multiplier 1x.
- **Flat damage of Evolution II reaches:** A: every attack of the form; no page says so.
- **Condition Overload type bonuses:** Paris, Paris Prime: normal adding, uncharged base; form (projectile) **multiplying** (tested: numbers); Mk1-Paris: normal adding, uncharged base; form (projectile) **multiplying** (stated).
- **Bugs and notes:** "Galvanized Aptitude is multiplicative to base damage sources on Incarnon Form direct hits". Sprint speed needed is 1.1, not the 1.2 in the text.
- **In our documents:** 04 §2.14 row 62; 02 §4.5 (1x list); AC-61

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Paris | Uncharged Shot | projectile, Semi-Auto | IMP 8, PUN 120, SLA 32 | 160 | 30 % | 2x | 10 % | 1 | 1 | 1 | – |
| Paris | Charged Shot | projectile, Charge | IMP 16, PUN 256, SLA 48 | 320 | 30 % | 2x | 10 % | 1 | 1 | 1 | charge 0.5 s; punch-through 2 m |
| Paris | **Incarnon Form Charged Shot** | projectile, Charge | HEA 365, IMP 95 | 460 | 40 % | 3x | 20 % | 1 | 20 | 1 | charge 0.8 s |
| Mk1-Paris | Uncharged Shot | projectile, Semi-Auto | IMP 5.75, PUN 86.25, SLA 23 | 115 | 30 % | 2x | 15 % | 1 | 1 | 1 | – |
| Mk1-Paris | Charged Shot | projectile, Charge | IMP 11.5, PUN 184, SLA 34.5 | 230 | 30 % | 2x | 15 % | 1 | 1 | 1 | charge 0.5 s; punch-through 2 m |
| Mk1-Paris | **Incarnon Form Charged Shot** | projectile, Charge | HEA 250, IMP 50 | 300 | 40 % | 3x | 20 % | 1 | 20 | 1 | charge 0.8 s |
| Paris Prime | Uncharged Shot | projectile, Semi-Auto | IMP 9, PUN 153, SLA 18 | 180 | 45 % | 2x | 20 % | 1 | 1 | 1 | – |
| Paris Prime | Charged Shot | projectile, Charge | IMP 9, PUN 288, SLA 63 | 360 | 45 % | 2x | 20 % | 1 | 1 | 1 | charge 0.5 s; punch-through 3 m |
| Paris Prime | **Incarnon Form Charged Shot** | projectile, Charge | HEA 420, IMP 100 | 520 | 50 % | 3.4x | 20 % | 1 | 20 | 1 | charge 0.8 s |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Deadly Pace | Increase Base Damage by +40 / 50 / 20. With Sprint Speed 1.2 or Higher: +80% Fire Rate. | second half: sprint speed ≥ 1.1 (the text says 1.2) | X; ΣFR +0.80, not doubled for bows | note | AC-33 |
| 2 | Guardian's Might | Increase Base Damage by +40 / 50 / 20. With Overshields: Increase Base Damage by +52 / 40 / 74. | second half: with Overshields | X; X | text | AC-33 |
| 3 | Ardent Trigger | On Punch Through Hit: +40% Fire Rate for 6s. | on punch-through hit; 6 s | ΣFR +0.40, not doubled for bows | note | AC-33 |
| 3 | Markman's Focus | -30% Zoom. | – | none | – | needs none |
| 3 | Swift Deliverance | +60% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 4 | Vicious Promise | Increase Base Critical Chance by +40% on undamaged enemies. Increase Base Critical Damage Multiplier by +2x on undamaged enemies. | target health and shield undamaged | CC0+; CDM0+ | text | AC-33 |
| 4 | Elemental Balance | Increase Base Status Chance by +60%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Striking Succession | On Hit: Increase Base Damage by +15 for 3s. Stacks up to 4x. | on hit; 4 stacks; 3 s, loses one at a time | X per stack | text | AC-33 |

#### 3.1.11 Soma

- **Variants (column order of all values):** Soma, Soma Prime. Source: `W:Soma_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 10 rounds per hit, 20 hits fill 200 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 28.6 s (calculated).
- **Form:** 8-pellet full-auto shotgun with tight spread, pellet status chance 2.5 % / 3 %.
- **Flat damage of Evolution II reaches:** S: "Damage increase is applied per pellet, giving Incarnon Form a total base damage increase of +96" (Fortress Salvo).
- **Condition Overload type bonuses:** all: normal adding; form (hitscan) **adding** (tested on the weapon, form not named).
- **Bugs and notes:** Hata-Satya works in the form (Soma Prime) and resets on switching.
- **In our documents:** 01 §4.6; AC-33

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Soma | Fully Spooled | hitscan, Auto-Spool | IMP 1.2, PUN 4.8, SLA 6 | 12 | 30 % | 3x | 7 % | 15 | 100 | 1 | – |
| Soma | **Incarnon Form** | hitscan, Auto-Spool | IMP 0.48, PUN 2.24, SLA 5.28 | 8 | 10 % | 3x | 2.5 % | 7 | 200 | 8 | punch-through 0.8 m |
| Soma Prime | Fully Spooled | hitscan, Auto-Spool | IMP 1.2, PUN 4.8, SLA 6 | 12 | 30 % | 3x | 10 % | 15 | 200 | 1 | – |
| Soma Prime | **Incarnon Form** | hitscan, Auto-Spool | IMP 1.08, PUN 5.04, SLA 11.88 | 18 | 10 % | 3.4x | 3 % | 7 | 200 | 8 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Fortress Salvo | Increase Base Damage by +12. With Armor Over 450: +4 Punch Through. | with Armor Over 450 | X | text | rule of 01 §4.6 |
| 2 | Fortifying Bloodshed | Increase Base Damage by +10. On Slash Status Kill: +100 Overshield. | on Slash status kill | X (per pellet); overshield: no damage | note | rule of 01 §4.6 |
| 3 | Kinetic Battle | -50% Weapon Recoil. | – | none | – | needs none |
| 3 | Practiced Grip | Increase Accuracy by +50%. | – | none | – | needs none |
| 3 | Rapid Reinforcement | +50% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 4 | Fresh Havoc | On Reload From Empty: Increase Base Damage by +6. Stacks up to 2x. | on reload from empty (entering the form counts); 2 stacks; until death | X per stack, per pellet | note | AC-33 |
| 4 | Fatal Affliction | +40% Direct Damage per Status Type affecting the target. | – | C (0.40·n) | rule | 04 §2.1 |
| 4 | Zeroed In | Increase Base Critical Damage Multiplier by +0.6x. | – | CDM0+ | text | rule of 02 §4.3 |

#### 3.1.12 Strun

- **Variants (column order of all values):** Strun, Mk1-Strun, Strun Wraith, Strun Prime. Source: `W:Strun_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 1 rounds per hit, 40 hits fill 40 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 16 to 26.7 s (calculated).
- **Form:** Single projectile with a forced Impact proc and a 4 m Blast, Puncture and Slash explosion (forced Impact), falloff 100 % to 80 %; no pellets.
- **Flat damage of Evolution II reaches:** S for the normal form ("Damage increase is per pellet"); A for the form's two attacks.
- **Condition Overload type bonuses:** Strun, Strun Wraith, Strun Prime: normal adding; form (projectile) **unsettled** (wiki default: adding; the checklist says "Additive" but names only "Hitscan", see 2.3); Mk1-Strun: normal adding; form (projectile) **adding** (tested on the weapon, form not named).
- **Bugs and notes:** The in-game "+5 Multishot" of Blazing Barrel is wrong: 0.05 base pellets per shot fired, 5 stacks.
- **In our documents:** 04 §5.12; 02 §4.6; R2-IN-03

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Strun | Normal Attack | hitscan, Semi-Auto | IMP 13.75, PUN 3.75, SLA 7.5 | 25 | 7.5 % | 1.5x | 5 % | 2.5 | 6 | 12 | falloff 100 % → 60 % (12–25 m) |
| Strun | **Incarnon Form** | projectile, Semi-Auto | IMP 100 | 100 | 44 % | 2.8x | 40 % | 2 | 40 | 1 | forced Impact |
| Strun | **Incarnon Form AoE** | radial | BLA 60, PUN 30, SLA 80 | 170 | 44 % | 2.8x | 40 % | 2 | – | 1 | forced Impact; radius 4 m; falloff 100 % → 80 % (0–4 m) |
| Mk1-Strun | Normal Attack | hitscan, Semi-Auto | IMP 9.9, PUN 2.7, SLA 5.4 | 18 | 7.5 % | 2x | 6 % | 2.08 | 6 | 10 | falloff 100 % → 50 % (15–25 m) |
| Mk1-Strun | **Incarnon Form** | projectile, Semi-Auto | IMP 100 | 100 | 44 % | 3x | 40 % | 1.5 | 40 | 1 | forced Impact |
| Mk1-Strun | **Incarnon Form AoE** | radial | BLA 45, PUN 25, SLA 60 | 130 | 44 % | 3x | 40 % | 1.5 | – | 1 | forced Impact; radius 4 m; falloff 100 % → 80 % (0–4 m) |
| Strun Wraith | Normal Attack | hitscan, Semi-Auto | IMP 26, PUN 6, SLA 8 | 40 | 18 % | 2.2x | 12 % | 2.5 | 10 | 10 | forced Stagger; falloff 100 % → 50 % (15–30 m) |
| Strun Wraith | **Incarnon Form** | projectile, Semi-Auto | IMP 100 | 100 | 56 % | 3.4x | 44 % | 2 | 40 | 1 | forced Impact |
| Strun Wraith | **Incarnon Form AoE** | radial | BLA 70, PUN 40, SLA 90 | 200 | 56 % | 3.4x | 44 % | 2 | – | 1 | forced Impact; radius 4 m; falloff 100 % → 80 % (0–4 m) |
| Strun Prime | Normal Attack | hitscan, Semi-Auto | IMP 24.3, PUN 8.1, SLA 21.6 | 54 | 24 % | 2.2x | 6.67 % | 3.33 | 10 | 12 | punch-through 0.8 m; falloff 100 % → 22 % (26–52 m) |
| Strun Prime | **Incarnon Form** | projectile, Semi-Auto | IMP 100 | 100 | 48 % | 3.4x | 46 % | 2.5 | 40 | 1 | forced Impact |
| Strun Prime | **Incarnon Form AoE** | radial | BLA 60, PUN 40, SLA 100 | 200 | 48 % | 3.4x | 46 % | 2.5 | – | 1 | forced Impact; radius 4 m; falloff 100 % → 80 % (0–4 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Tenno Targeting | Increase Base Damage by +54 / 68 / 24 / 2. With Channeled Ability Active: +4 Punch Through. | with Channeled Ability Active | X | text | rule of 01 §4.6 |
| 2 | Blazing Barrel | Increase Base Damage by +54 / 68 / 24 / 2. On Firing: +0.05 Base Multishot. Stacks up to 5x. | on firing; 5 stacks; reset on reload or on entering the form | X; MS0+ | note | 04 §5.12 |
| 3 | Rapid Reinforcement | +60% Reload Speed. | – | ΣRL | note | rule of 06 §5.7 |
| 3 | Galvanic Reload | On hitting a target affected with Electricity status, 40% chance to restore 1 round into magazine from ammo pool. | hit on a target with Electricity, 40 %; not in the form | refund of 1 round: no rule in 06 | unstated | **not covered anywhere** |
| 3 | Swift Deliverance | +30% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 4 | Elemental Balance | Increase Base Status Chance by +11 / 11 / 10 / 11.3%. Increase Base Status Chance by +132 / 110 / 100 / 136% for Incarnon Form. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +16 / 10 / 12 / 12%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Brutal Edge | Increase Base Critical Chance by +4 / 2 / 4 / 4%. Increase Base Status Chance by +4 / 2 / 4.8 / 4%. Increase Base Status Chance by +48 / 20 / 48 / 48% for Incarnon Form. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |

#### 3.1.13 Sybaris

- **Variants (column order of all values):** Sybaris, Dex Sybaris, Sybaris Prime. Source: `W:Sybaris_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 8 rounds per hit, 25 hits fill 200 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 24.3 to 30.2 s (calculated).
- **Form:** 4-round bursts, every bullet forces a Blast proc.
- **Flat damage of Evolution II reaches:** S by the page's own totals: Dex 111 = 96 + 15, Prime 125 = 110 + 15 in the form.
- **Condition Overload type bonuses:** all: normal adding; form (hitscan) **adding** (tested on the weapon, form not named).
- **Bugs and notes:** Elemental Dominance on Sybaris Prime gives +23 % in the form instead of +16 %.
- **In our documents:** AC-33; R2-IN-16

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Sybaris | Normal Attack | hitscan, Burst | IMP 26.4, PUN 26.4, SLA 27.2 | 80 | 25 % | 2x | 10 % | 3.33 | 10 | 1 | burst 2, 0.101 s |
| Sybaris | **Incarnon Form** | hitscan, Burst | IMP 29.7, PUN 29.7, SLA 30.6 | 90 | 20 % | 3x | 20 % | 3.33 | 200 | 1 | forced Blast; burst 4, 0.101 s |
| Dex Sybaris | Normal Attack | hitscan, Burst | IMP 22.5, PUN 18.75, SLA 33.75 | 75 | 35 % | 2x | 10 % | 3.33 | 14 | 1 | burst 2, 0.09 s |
| Dex Sybaris | **Incarnon Form** | hitscan, Burst | IMP 28.8, PUN 24, SLA 43.2 | 96 | 30 % | 3x | 20 % | 3.33 | 200 | 1 | forced Blast; burst 4, 0.09 s |
| Sybaris Prime | Normal Attack | hitscan, Burst | IMP 29.04, PUN 29.04, SLA 29.92 | 88 | 30 % | 2x | 25 % | 3.33 | 20 | 1 | burst 2, 0.062 s |
| Sybaris Prime | **Incarnon Form** | hitscan, Burst | IMP 36.3, PUN 36.3, SLA 37.4 | 110 | 25 % | 3x | 30 % | 3.33 | 200 | 1 | forced Blast; burst 4, 0.062 s |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Well Rehearsed | Increase Base Damage by +20 / 15 / 15. On Consecutive Weakpoint Hits: Increase Base Damage by +5. Stacks up to 3x. | consecutive weak-point hits; 3 stacks; reset by a body hit, a reload or a Blast detonation | X; X per stack | text | AC-33 |
| 2 | Blazing Barrel | Increase Base Damage by +20 / 15 / 15. On Firing: +5% Multishot. Stacks up to 10x. | on firing; 10 stacks; reset on reload | X; ΣMS | note | AC-33 |
| 3 | Extended Volley | Increase Base Magazine Capacity by +8 / 10 / 12. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Ready Retaliation | On Reload From Empty: +60% Reload Speed. | on Reload From Empty | ΣRL | rule | AC-33 |
| 3 | Marksman's Hand | -60% Weapon Recoil. | – | none | – | needs none |
| 4 | Elemental Dominance | Increase Base Status Chance by +15 / 15 / 8% Effect doubles in Incarnon Form. | doubles in the form | SC0+ | text | AC-33 |
| 4 | Reaver's Rapture | On Full Burst Hit: +20% Damage, resets on Reload. | every bullet of a burst hits; 4 stacks; reset on reload | A | note | AC-33 |
| 4 | Survivor's Edge | Increase Critical Chance by +5%. Increase Status Chance by +10%. | – | CC0+; SC0+ | rule | rule of 02 §4.2, 02 §4.6 |

#### 3.1.14 Torid

- **Variants (column order of all values):** Torid. Source: `W:Torid_Incarnon_Genesis`.
- **Charge and end:** direct hits: 34 rounds per hit, 5 hits fill 170 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 21.2 s (calculated).
- **Form:** Toxin beam, 37 m, 2.3 m damage radius that is not a separate hit, chains to 5 enemies at 75 % per jump. "the spherical damage radius does not benefit from Multishot".
- **Flat damage of Evolution II reaches:** A: every attack of the form; no page says so.
- **Condition Overload type bonuses:** all: normal multiplying; form (hitscan) **unsettled** (the checklist names only "Projectile/AoE"; `W:Torid` says multiplicative for the "regular form", which hints that the beam adds, see 2.3).
- **Bugs and notes:** Plentiful Mayhem in the form: "all multishot bonuses are increased by 60%" instead of the damage bonus.
- **In our documents:** 02 §4.1 (OQ-230), 04 §5.12, 06 §7.1; R2-IN-03

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Torid | Grenade Impact | projectile, Semi-Auto | TOX 100 | 100 | 15 % | 2x | 23 % | 1.5 | 5 | 1 | – |
| Torid | Poison Cloud | radial | TOX 40 | 40 | 15 % | 2x | 25 % | 1 | – | 1 | radius 3 m; lasts 10 s; falloff 100 % → 0 % (0–3 m) |
| Torid | **Incarnon Form** | hitscan, Held | TOX 51 | 51 | 29 % | 3.1x | 39 % | 8 | 170 | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Final Fusillade | Increase Base Damage by +51. +3 Multishot on last shot in magazine. | last shot of the magazine | X; MS +3 (base or final not stated) | unstated | 04 §5.12; 02 OQ-230 |
| 2 | Plentiful Mayhem | Increase Base Damage by +31. Multishot consumes ammo directly from Capacity and increases Damage by +60%. | pellets made by multishot | X; G ×1.60 in the normal form; ΣMS ×1.6 in the form; ammo cost | note | 04 §3.2; 02 §4.1 |
| 3 | Swift Deliverance | +50% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Renewed Horror | On Reload from Empty: Lingering damage field duration doubles on first shot. | first shot after a reload from empty | EffectDuration of the cloud ×2 (06 §9.4) | rule | **not covered anywhere** |
| 3 | Extended Volley | Increase Base Magazine Capacity by +9. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +20%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +15%. Increase Base Status Chance by +15%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Elemental Balance | Increase Base Status Chance by +34%. | – | SC0+ | text | rule of 02 §4.6 |

#### 3.1.15 Vectis

- **Variants (column order of all values):** Vectis, Vectis Prime. Source: `W:Vectis_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 10 rounds per hit, 5 hits fill 45 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 33.8 s (calculated).
- **Form:** Cold projectile that embeds an orb: body hit direct + 3 orb ticks; head hit direct + 1 orb tick + 2 blasts of 6.7 m after 0.4 s (falloff 70 % by the page, 0 by the module); each forces a Cold proc. Activate while unscoped.
- **Flat damage of Evolution II reaches:** S: "Direct hit, orb embed, and orb AoE explosion damage are all affected by EVO2's base damage increase".
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **unsettled** (wiki default: adding; the checklist says "Additive" but names only "Hitscan", see 2.3).
- **Bugs and notes:** The module holds 5 / 5 / 5 for the base Vectis form, plainly a placeholder; the page gives 150 / 25 / 150 without naming a variant. Orb hits use but do not raise the sniper combo. The blast triggers no Toxic Lash.
- **In our documents:** 06 §9.2, §9.3; AC-85

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Vectis | Normal Attack | hitscan, Semi-Auto | IMP 90, PUN 78.75, SLA 56.25 | 225 | 25 % | 2x | 30 % | 1.5 | 1 | 1 | punch-through 1 m; falloff 100 % → 50 % (400–600 m) |
| Vectis | **Incarnon Form** | projectile, Semi-Auto | COL 5 | 5 | 30 % | 2.5x | 30 % | 1.333 | 45 | 1 | forced Cold |
| Vectis | **Incarnon Form Headshot AoE** | radial | COL 5 | 5 | 30 % | 2.5x | 30 % | 1.33 | – | 1 | forced Cold; radius 6.7 m; falloff 100 % → 100 % (0–6.7 m) |
| Vectis | **Incarnon Form Embed AoE** | radial | COL 5 | 5 | 30 % | 2.5x | 30 % | 1.33 | – | 1 | forced Cold; radius 0.15 m; falloff 100 % → 100 % (0–0.15 m) |
| Vectis Prime | Normal Attack | hitscan, Semi-Auto | IMP 140, PUN 157.5, SLA 52.5 | 350 | 30 % | 2x | 30 % | 2.67 | 2 | 1 | forced Stagger; punch-through 1 m; falloff 100 % → 50 % (400–600 m) |
| Vectis Prime | **Incarnon Form** | projectile, Semi-Auto | COL 150 | 150 | 35 % | 3x | 30 % | 1.333 | 45 | 1 | forced Cold |
| Vectis Prime | **Incarnon Form Headshot AoE** | radial | COL 150 | 150 | 35 % | 3x | 30 % | 1.333 | – | 1 | forced Cold; radius 6.7 m; falloff 100 % → 100 % (0–6.7 m) |
| Vectis Prime | **Incarnon Form Embed AoE** | radial | COL 25 | 25 | 35 % | 3x | 30 % | 1.333 | – | 1 | forced Cold; radius 0.15 m; falloff 100 % → 100 % (0–0.15 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Inciting Incident | Increase Base Damage by +100 / 200. With Channeled Ability Active: +2 Punch Through. | with Channeled Ability Active | X | text | rule of 01 §4.6 |
| 2 | Lone Enforcer | Increase Base Damage by +75 / 150. +25% Multishot if no enemies are within 5m. | second half: no enemy within 5 m | X; ΣMS +0.25 | note | AC-33 |
| 3 | Rapid Reinforcement | +60% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 3 | Marksman's Hand | -60% Recoil. | – | none | – | needs none |
| 3 | Silent Running | Reduce the chance an enemy will hear gunfire by 100%. | – | none | – | needs none |
| 4 | Deadhead | +25% Headshot Damage. | – | ΣHS | note | AC-33 |
| 4 | Critical Parallel | Increase Base Critical Chance by +10 / 8%. Increase Base Critical Damage Multiplier by +0.5x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |
| 4 | Survivor's Edge | Increase Base Status Chance by 30% of current Critical Chance, up to 40%. | – | SC0+ = min(0.40, 0.30·CC); Primary Acuity not counted | note | AC-33 |

#### 3.1.16 Felarx

- **Variants (column order of all values):** Felarx. Source: `W:Felarx`.
- **Charge and end:** weak-point hits: 2 rounds per hit, 30 hits fill 60 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 40 s (calculated).
- **Form:** Two semi-auto pistols, one large projectile per shot, forced Impact proc, no radial damage "Despite the explosive visual effect". The page gives 0.5 m punch-through, and "innate Infinite Body Punch Through" for both forms; the module has neither (added by verifier).
- **Flat damage of Evolution II reaches:** No flat perk.
- **Condition Overload type bonuses:** all: normal multiplying; form (projectile) **multiplying** (tested: numbers).
- **Bugs and notes:** "In both regular and Incarnon form, Galvanized Savvy is multiplicative with base damage bonuses", so with Devastating Attrition three factors multiply. Agile Executor "activates inconsistently".
- **In our documents:** 04 §2.14 row 41, §3.2; NF-5; AC-33

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Felarx | Normal Attack | projectile, Auto | IMP 38, PUN 68.4, SLA 83.6 | 190 | 20 % | 2x | 5.5 % | 3 | 6 | 4 | falloff 100 % → 0.53 % (14–28 m) |
| Felarx | **Incarnon Form** | projectile, Semi-Auto | IMP 200, RAD 400 | 600 | 20 % | 3x | 20 % | 1.5 | 60 | 1 | forced Impact |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Attuned Accuracy | +40% Accuracy when Aiming. | – | none | – | needs none |
| 2 | Kinetic Baffle | -50% Weapon Recoil. | – | none | – | needs none |
| 2 | Frictionless Flight | +50% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Dual-Mode Chamber | Reload toggles the weapon between +100% Projectile Speed and +4m Punch Through. | toggles with each shell loaded | projectile speed or punch-through (no damage on one target) | – | needs none |
| 3 | Evolved Autoloader | +50% Magazine Reloaded/s when Holstered. | – | none while the weapon is held | – | needs none |
| 3 | Mounting Momentum | Reload increases Fire Rate by +10% per shell. Resets on reload. | per shell reloaded; 99 stacks; reset at the next reload; kept in the form | ΣFR +0.10 per shell | rule | AC-33 |
| 4 | Brutal Edge | +10% Critical Chance. +10% Status Chance. | – | ΣCC_abs +0.10; ΣSC_abs +0.10 ÷ pellets | note | AC-33 |
| 4 | Incarnon Catalyst | Headshots Build +50% more Incarnon Transmutation charge. | – | gauge gain ×1.5 (no rule in the spec) | note | **not covered anywhere** |
| 4 | Racking Wrath | +20% Status Chance. -10% Critical Chance. | – | ΣCC_abs −0.10; ΣSC_abs +0.20 ÷ pellets | note | AC-33 |
| 5 | Devastating Attrition | 50% chance to deal +2000% damage on non-critical hits. | non-critical hit, 50 % chance | G ×21 | note | AC-33 |
| 5 | Ruptured Plentitude | On Punch Through 3 enemies: +70% Ammo Efficiency for 20s. | punch through 3 enemies; 20 s; not in the form | AE +0.70 | rule | AC-170 |
| 5 | Agile Executor | Gain 50% Ammo Efficiency while Aim Gliding and Sliding. | aim gliding or sliding; not in the form | AE +0.50 | rule | AC-170 |

#### 3.1.17 Phenmor

- **Variants (column order of all values):** Phenmor. Source: `W:Phenmor`.
- **Charge and end:** weak-point hits: 34 rounds per hit, 12 hits fill 408 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 30.6 s (calculated); with the trigger held, the spool-down to 60 % stretches that to about 50 s. With the spool-down in one hold: 50 s.
- **Form:** Full auto; fire rate falls from 100 % to 60 % over 51 shots while the trigger is held.
- **Flat damage of Evolution II reaches:** No flat perk.
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **adding** (tested on the weapon, form not named).
- **In our documents:** 04 §5.12; AC-76; IGT-69

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Phenmor | Normal Attack | projectile, Semi-Auto | PUN 42, SLA 98 | 140 | 20 % | 2x | 20 % | 3 | 30 | 1 | – |
| Phenmor | **Incarnon Form** | projectile, Auto | RAD 60, SLA 80 | 140 | 20 % | 2x | 20 % | 13.33 | 408 | 1 | punch-through 3 m |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Void's Guidance | +50% Accuracy and +50% less Recoil while Aiming. | – | accuracy and recoil: no damage | – | needs none |
| 2 | Rapid Wrath | +20% Fire Rate. | – | ΣFR | rule | rule of 06 §5.1 |
| 2 | Swift Deliverance | +80% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Retribution's Vessel | +50% Magazine Capacity. | not in the form | ΣMag +0.50 | note | rule of 06 §5.5 |
| 3 | Ready Retaliation | On Reload from Empty: +100% Reload Speed for 6 seconds. | on reload from empty; 6 s; not in the form | ΣRL +1.00 | rule | AC-33 |
| 3 | Executioner's Fortune | On Headshot kill: 20% chance to instant Reload. | on headshot kill, 20 %; not in the form | instant reload: no rule in 06 | unstated | **not covered anywhere** |
| 4 | Survivor's Edge | +10% Critical Chance. +10% Status Chance. | – | ΣCC_abs +0.10; ΣSC_abs +0.10 | note | 02 §4.2, §4.6 |
| 4 | Incarnon Efficiency | Headshots Build +50% more Incarnon Transmutation charge. | – | gauge gain ×1.5 (no rule in the spec) | note | **not covered anywhere** |
| 4 | Elemental Excess | +20% Status Chance. -10% Critical Chance. | – | ΣSC_abs +0.20; ΣCC_abs −0.10 | note | 02 §4.2, §4.6 |
| 5 | Devouring Attrition | 50% chance to deal +2000% damage on non-critical hits. | non-critical hit, 50 % chance | G ×21 | note | 04 §3.2, §5.12 |
| 5 | Spiteful Defilement | Enemies suffering from fewer than 3 Status Effects will receive: +100% Critical Damage. | target with fewer than 3 distinct statuses | ΣCD_abs +1.0 | note | 04 §5.12; 02 §4.3 |
| 5 | Lingering Judgement | On 2 headshots within 2 seconds: +50% Headshot damage for 8 seconds. | 2 headshots within 2 s; 8 s | ΣHS +0.50 | note | 04 §5.12 |

### 3.2 Secondary weapons

#### 3.2.1 Angstrum

- **Variants (column order of all values):** Angstrum, Prisma Angstrum. Source: `W:Angstrum_Incarnon_Genesis`.
- **Charge and end:** direct hits: 40 rounds per hit, 3 hits fill 120 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 20 s (calculated).
- **Form:** Full-auto homing fireballs that bounce to one enemy within 20 m or off two surfaces.
- **Flat damage of Evolution II reaches:** A: every attack of the form; no page says so.
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **multiplying** (tested: numbers).
- **Bugs and notes:** Charged by direct hits; the module and page agree on 40 per hit.
- **In our documents:** 04 §2.14 row 93

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Angstrum | Single Rocket Impact | projectile, Charge | BLA 200 | 200 | 16 % | 2x | 22 % | 2 | 3 | 1 | charge 0.5 s |
| Angstrum | Single Rocket Explosion | radial | BLA 250 | 250 | 16 % | 2x | 22 % | 2 | – | 1 | charge 0.5 s; radius 3.6 m; falloff 100 % → 60 % (0–3.6 m) |
| Angstrum | **Incarnon Form** | projectile, Auto | HEA 30 | 30 | 18 % | 1.8x | 18 % | 6 | 120 | 1 | – |
| Prisma Angstrum | Single Rocket Impact | projectile, Charge | BLA 200 | 200 | 18 % | 2.2x | 26 % | 2 | 3 | 1 | charge 0.2 s |
| Prisma Angstrum | Single Rocket Explosion | radial | BLA 250 | 250 | 18 % | 2.2x | 26 % | 2 | – | 1 | charge 0.2 s; radius 3.6 m; falloff 100 % → 60 % (0–3.6 m) |
| Prisma Angstrum | **Incarnon Form** | projectile, Auto | HEA 50 | 50 | 26 % | 2.2x | 20 % | 6 | 120 | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Haven Foray | Increase Base Damage by +50. With Overshields: Increase Base Damage by +50. | second half: with Overshields | X; X | text | AC-33 |
| 2 | Paladin Virtue | Increase Base Damage by +75. With Energy Max Over 700: Increase Base Critical Damage Multiplier by +0.5x. | second half: with Energy Max Over 700 | X; CDM0+ | text | AC-33 |
| 3 | Swift Deliverance | +30% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Rapid Reinforcement | +50% Reload Speed. | – | ΣRL | note | rule of 06 §5.7 |
| 3 | Hitman's Hoard | Increase Base Ammo Capacity by +9. | – | none | – | needs none |
| 4 | Critical Parallel | Increase Base Critical Chance by +14 / 10%. Increase Base Critical Damage Multiplier by +0.2x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +9 / 6%. Increase Base Status Chance by +9 / 6%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Fatal Affliction | +40% Direct Damage per Status Type affecting the target. | – | C (0.40·n) | rule | 04 §2.1 |

#### 3.2.2 Atomos

- **Variants (column order of all values):** Atomos. Source: `W:Atomos_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 1 rounds per hit, 21 hits fill 21 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 14 s (calculated).
- **Form:** Semi-auto grenade: Impact on the direct hit, 7.9 m Blast, falloff 100 % to 20 %.
- **Flat damage of Evolution II reaches:** T for the direct hit (CO catalogue 124 = 100 + 24); A for the blast.
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **adding** (tested: numbers).
- **In our documents:** 04 §2.14 row 91; AC-33

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Atomos | Normal Attack | hitscan, Held | HEA 29 | 29 | 15 % | 1.7x | 21 % | 8 | 70 | 1 | – |
| Atomos | **Incarnon Form** | projectile, Semi-Auto | IMP 100 | 100 | 18 % | 3x | 41 % | 1.5 | 21 | 1 | – |
| Atomos | **Incarnon Form Radial Attack** | radial | BLA 450 | 450 | 18 % | 3x | 41 % | 1.5 | – | 1 | radius 7.9 m; falloff 100 % → 20 % (0–7.9 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Paladin Virtue | Increase Base Damage by +24. With Energy Max over 700: Increase Base Critical Damage Multiplier by +1x. | second half: with Energy Max over 700 | X; CDM0+ | text | AC-33 |
| 2 | Hoplite Virtue | Increase Base Damage by +24. On Shield Break: Increase Base Damage by +30 for 8s. | second half: on Shield Break; 8 s | X; X | text | AC-33 |
| 3 | Moonrise Velocity | +7 Range. | – | none on one target | – | needs none |
| 3 | Mercenary Chamber | Increase Base Ammo Capacity to 560. | – | none | – | needs none |
| 3 | Resonant Restore | On Reload From Empty: Increase Base Magazine Capacity by +5. Stacks up to 7x. | on reload from empty; 7 stacks; not in the form | Mag (base) +5 per stack | rule | AC-170 |
| 4 | Elemental Balance | Increase Base Status Chance by +20%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +19%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +10%. Increase Base Status Chance by +10%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |

#### 3.2.3 Ballistica

- **Variants (column order of all values):** Ballistica, Rakta Ballistica, Ballistica Prime. Source: `W:Ballistica_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 1.5 rounds per hit, 12 hits fill 18 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 12.6 s (calculated).
- **Form:** One wide Slash projectile with punch-through, auto-charged in 0.4 s, 80 m.
- **Flat damage of Evolution II reaches:** T: CO catalogue 833 = 830 + 3 (Ballistica Prime), and the CO bonus is 833 too, so the flat is inside the multiplied base (R2-IN-18).
- **Condition Overload type bonuses:** Ballistica, Rakta Ballistica: normal adding, uncharged base; form (projectile) **unsettled, the Prime multiplies** (no entry for this variant; the register's AC-69 already takes multiplying); Ballistica Prime: normal adding, uncharged base; form (projectile) **multiplying** (tested: numbers).
- **Bugs and notes:** Kills can raise ghosts (no damage model).
- **In our documents:** 04 §2.14 row 99; AC-69; IGT-59; R2-IN-18

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Ballistica | Burst Shot | projectile, Burst | IMP 6.25, PUN 12.5, SLA 6.25 | 25 | 2.5 % | 1.5x | 2.5 % | 6.67 | 16 | 1 | burst 4, 0.05 s |
| Ballistica | Charged Shot | projectile, Charge | IMP 10, PUN 80, SLA 10 | 100 | 15 % | 1.5x | 10 % | 3.33 | 16 | 1 | charge 1 s |
| Ballistica | **Incarnon Form** | projectile, Charge | SLA 640 | 640 | 20 % | 2x | 20 % | 3.33 | 18 | 1 | charge 0.4 s |
| Rakta Ballistica | Burst Shot | projectile, Burst | IMP 18.75, PUN 37.5, SLA 18.75 | 75 | 5 % | 1.5x | 5 % | 6.67 | 20 | 1 | burst 4, 0.05 s |
| Rakta Ballistica | Charged Shot | projectile, Charge | IMP 15, PUN 270, SLA 15 | 300 | 20 % | 1.5x | 10 % | 3.33 | 20 | 1 | charge 1 s |
| Rakta Ballistica | **Incarnon Form** | projectile, Charge | SLA 734 | 734 | 25 % | 2.2x | 25 % | 3.33 | 18 | 1 | charge 0.4 s |
| Ballistica Prime | Normal Shot | projectile, Charge | IMP 2, PUN 22, SLA 16 | 40 | 20 % | 2x | 15 % | 3.33 | 32 | 4 | cost 4 |
| Ballistica Prime | Charged Shot | projectile, Charge | IMP 3.8, PUN 41.8, SLA 30.4 | 76 | 20 % | 2x | 15 % | 3.33 | 32 | 4 | charge 0.8 s; cost 4; punch-through 1 m |
| Ballistica Prime | **Incarnon Form** | projectile, Charge | SLA 830 | 830 | 30 % | 2.5x | 30 % | 3.33 | 18 | 1 | charge 0.4 s |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Headcracker | Increase Base Damage by +30 / 10 / 3. On Headshot: +7.5% Fire Rate for 4s. Stacks up to 10x. | on headshot, 50 % chance; 10 stacks; 4 s | X; ΣFR | note | AC-33 |
| 2 | Prolific Perforation | Increase Base Damage by +30 / 10 / 3. On Punch Through Hit: +10% Critical Chance for 3s. Stacks up to 8x. | on punch-through hit; 8 stacks; 3 s | X; ΣCC_rel +0.10 per stack | note | AC-33 |
| 3 | Rapid Reinforcement | +50% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 3 | Swift Deliverance | +50% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Void's Guidance | +40% Accuracy. -40% Weapon Recoil. | – | none | – | needs none |
| 4 | Elemental Balance | Increase Base Status by +20 / 20 / 18% per projectile. Increase Base Status by +20 / 20 / 72% for Incarnon Form. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +10 / 8 / 7%. Increase Base Status by +10 / 8 / 7% per projectile. Increase Base Status by +10 / 8 / 28% for Incarnon Form. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Critical Parallel | Increase Base Critical Chance by +15 / 14 / 12%. Increase Base Critical Damage Multiplier by 1.0x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |

#### 3.2.4 Bronco

- **Variants (column order of all values):** Bronco, Bronco Prime. Source: `W:Bronco_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 0.5 rounds per hit, 40 hits fill 20 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 6.7 to 8 s (calculated).
- **Form:** 7 pellets with longer falloff range; each pellet may ricochet once (50 % on Bronco) to another enemy.
- **Flat damage of Evolution II reaches:** T: per pellet (CO catalogue 448 = 7 × (34 + 30), Bronco Prime).
- **Condition Overload type bonuses:** Bronco: normal adding; form (hitscan) **adding** (tested on the weapon, form not named); Bronco Prime: normal adding; form (hitscan) **adding** (tested: numbers).
- **In our documents:** 01 §4.6 (TV-01-34); 04 §2.14 row 101

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Bronco | Normal Attack | hitscan, Semi-Auto | IMP 33.6, PUN 4.2, SLA 4.2 | 42 | 6 % | 2x | 9.43 % | 4 | 2 | 7 | falloff 100 % → 25 % (7–14 m) |
| Bronco | **Incarnon Form** | hitscan, Semi-Auto | IMP 13.2, PUN 2.2, SLA 6.6 | 22 | 20 % | 3x | 18.86 % | 2.5 | 20 | 7 | falloff 100 % → 45.45 % (14–28 m) |
| Bronco Prime | Normal Attack | hitscan, Semi-Auto | IMP 40, PUN 5, SLA 5 | 50 | 6 % | 2x | 12.86 % | 4.17 | 4 | 7 | falloff 100 % → 26 % (9–18 m) |
| Bronco Prime | **Incarnon Form** | hitscan, Semi-Auto | IMP 27.2, PUN 3.4, SLA 3.4 | 34 | 24 % | 3.2x | 25.71 % | 3 | 20 | 7 | falloff 100 % → 44.12 % (18–36 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Speeding Bullet | Increase Base Damage by +36 / 30. With Sprint Speed 1.2 or Higher: +60% Projectile Speed. | with Sprint Speed 1.2 or Higher | X | note | rule of 01 §4.6 |
| 2 | Infused Shots | Increase Base Damage by +20 / 16. On 50 Energy Spent: Increase Base Damage by +10 / 9 for 10s. Stacks up to 4x. | per 50 energy spent; 4 stacks; 10 s | X; X per stack | text | AC-33 |
| 3 | Kinetic Battle | -50% Weapon Recoil. | – | none | – | needs none |
| 3 | Practised Grip | Increase Accuracy by +30%. | – | none | – | needs none |
| 3 | Extended Volley | Increase Base Magazine Capacity by +2. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 4 | Enough for Everyone | +75% Ammo efficiency when 6 enemies are within 6m. | 6 enemies within 6 m | AE | rule | AC-170 |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +20%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Rain of Lead | +2 Base Multishot. | – | MS0+ +2 | text | AC-33 |

#### 3.2.5 Cestra

- **Variants (column order of all values):** Cestra. Source: `W:Cestra_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 10 rounds per hit, 15 hits fill 150 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 22.5 s (calculated).
- **Form:** Shots gain crit chance the longer the trigger is held, up to +200 %, additive to Pistol Gambit; ramp speed not stated.
- **Flat damage of Evolution II reaches:** T (CO catalogue 60 = 50 + 10; normal form 36 = 26 + 10).
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **adding** (tested: numbers).
- **Bugs and notes:** Page says the form raises status chance; module 18 % against 20 % normal.
- **In our documents:** 04 §2.14 row 109; IGT-79

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Cestra | Normal Attack | projectile, Auto | IMP 5.2, PUN 20.8 | 26 | 6 % | 1.6x | 20 % | 8.33 | 60 | 1 | – |
| Cestra | **Incarnon Form** | projectile, Auto | IMP 10, PUN 40 | 50 | 50 % | 3x | 18 % | 6.67 | 150 | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Steadfast Grit | Increase Base Damage by +10. On Shield/Overguard break: x3 Critical Damage for 6s. | after own shield or overguard breaks; 6 s | X; crit damage ×3, bucket not stated by any source | unstated | AC-33 |
| 2 | Fortress Salvo | Increase Base Damage by +10. With Armor Over 450: +80% Multishot. | second half: with Armor Over 450 | X; ΣMS | text | AC-33 |
| 3 | Rapid Reinforcement | +50% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 3 | Slayer's Nerve | On Hit: +6% Accuracy and -6% Weapon Recoil for 6s. Stacks up to 10x. | on hit | accuracy and recoil: no damage | – | needs none |
| 3 | Swift Deliverance | +50% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 4 | Survivor's Edge | Increase Base Critical Chance by +18%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Deathtrap Trigger | Increase Base Critical Damage Multiplier by +2x. | – | CDM0+ | text | rule of 02 §4.3 |
| 4 | Wiseman's Regard | Increase Base Status Chance by 30% of current Critical Chance, up to 40%. | – | SC0+ = min(0.40, 0.30·CC) | text | AC-33 |

#### 3.2.6 Despair

- **Variants (column order of all values):** Despair. Source: `W:Despair_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 5 rounds per hit, 4 hits fill 20 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 6.7 s (calculated).
- **Form:** Projectile that embeds and explodes after 0.5 s in Heat.
- **Flat damage of Evolution II reaches:** T for the direct hit (CO catalogue 120 = 60 + 60); A for the blast.
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **adding** (tested: numbers).
- **Bugs and notes:** Page: blast 150 damage, 4.9 m; module: 160, 4 m, status 30 %. Arsenal shows 60 % multishot for Stalker's Vendetta in the form, "Actual bonus remains 30%".
- **In our documents:** 04 §2.14 row 112; R2-IN-10

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Despair | Normal Attack | projectile, Auto | IMP 2.9, PUN 46.4, SLA 8.7 | 58 | 16 % | 1.6x | 16 % | 3.33 | 10 | 1 | – |
| Despair | **Incarnon Form** | projectile, Auto | IMP 3, PUN 48, SLA 9 | 60 | 30 % | 3x | 20 % | 3 | 20 | 1 | – |
| Despair | **Incarnon Form Radial Attack** | radial | HEA 160 | 160 | 30 % | 3x | 30 % | 3 | – | 1 | radius 4 m; falloff 100 % → 80 % (0–4 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Fatal Affliction | Increase Damage by +50. +40% Direct Damage per Status Type affecting the target. | – | X; C (0.40·n) | rule | 04 §2.1 |
| 2 | Stalker's Vendetta | Increase Damage by +60. With Dread and Hate equipped: Multishot consumes ammo directly from Capacity and increases Damage by +100%. +30% Multishot. | Dread and Hate equipped; damage part only on pellets made by multishot | X; G (×2.00 on those pellets); ΣMS +0.30; ammo cost | note | AC-33 |
| 3 | Marksman's Focus | -30% Zoom. | – | none | – | needs none |
| 3 | Swift Deliverance | +50% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Rapid Reinforcement | +100% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 4 | Elemental Balance | Increase Status Chance by +24%. | – | SC0+ | rule | rule of 02 §4.6 |
| 4 | Survivor's Edge | Increase Critical Chance by +12%. Increase Status Chance by +12%. | – | CC0+; SC0+ | rule | rule of 02 §4.2, 02 §4.6 |
| 4 | Critical Parallel | Increase Base Critical Chance by +18%. Increase Base Critical Damage Multiplier by +0.4x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |

#### 3.2.7 Dual Toxocyst

- **Variants (column order of all values):** Dual Toxocyst. Source: `W:Dual_Toxocyst_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 30 rounds per hit, 9 hits fill 270 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 60 s (calculated).
- **Form:** Full auto; each hit ricochets to one enemy within 5 m. The weapon's own Frenzy passive (after a headshot: fire rate ×2.5 "multiplicative", +100 % Toxin, 3 s) still triggers in the form.
- **Flat damage of Evolution II reaches:** T (CO catalogue 135 = 75 + 60); S for ricochets.
- **Condition Overload type bonuses:** all: normal adding; form (hitscan) **adding** (tested: numbers).
- **Bugs and notes:** Ready Retaliation "Currently does not work". Carnage Reign needs maximum energy ≥ 200 (unlisted). Arsenal total counts the Evolution II flat twice.
- **In our documents:** 04 §2.14 row 116; AC-08 (Frenzy), AC-34; IGT-82

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Dual Toxocyst | Normal Attack | hitscan, Semi-Auto | IMP 7.5, PUN 60, SLA 7.5 | 75 | 5 % | 2x | 37 % | 1 | 12 | 1 | – |
| Dual Toxocyst | **Incarnon Form** | hitscan, Auto | IMP 15, PUN 37.5, SLA 22.5 | 75 | 11 % | 3x | 43 % | 4.5 | 270 | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Carnage Reign | Increase Base Damage by +60. +33% Direct Damage per Status Type affecting the target. | second half: maximum energy ≥ 200 (unlisted) | X; C +0.33·n (ignores the flat) | note | 04 §2.1 (hidden condition: AC-34) |
| 2 | Fevered Frenzy | Increase Base Damage by +50. On Ability Cast: +5% Multishot. Stacks up to 20x. | on ability cast; 20 stacks; until the mission ends | X; ΣMS +0.05 per stack | note | AC-33 |
| 3 | Ready Retaliation | On Reload from Empty: +100% Reload Speed. | on reload from empty | ΣRL +1.00 by the text; the page says "Currently does not work" | note | AC-33 (note in its perk table) |
| 3 | Evolved Autoloader | +50% Magazine Reloaded/s when holstered. | – | none while the weapon is held | – | needs none |
| 3 | Marksman's Hand | -50% Weapon Recoil. | – | none | – | needs none |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +20%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Neurotoxin | On Headshot: +70% Toxin for 3s. | on headshot; 3 s | E[TOX] +0.70; whether it combines is not stated | unstated | AC-34 |
| 4 | Ripper Rounds | On Kill: +3 Punch Through for 7s. | on Kill; 7 s | none on one target | – | needs none |

#### 3.2.8 Furis

- **Variants (column order of all values):** Furis, Mk1-Furis. Source: `W:Furis_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 14 rounds per hit, 20 hits fill 280 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 23.3 s (calculated).
- **Form:** Short wide Heat beam, 16 m, no punch-through.
- **Flat damage of Evolution II reaches:** T (CO catalogue 128 = 100 + 28).
- **Condition Overload type bonuses:** Furis: normal adding; form (hitscan) **adding** (tested: numbers); Mk1-Furis: normal adding; form (hitscan) **adding** (tested on the weapon, form not named).
- **Bugs and notes:** Falloff: page 100 % to 80 %, module 100 % to 52 % (Furis) and 100 % to 78 % (Mk1). Projectile speed moves the falloff.
- **In our documents:** 04 §2.14 row 119; 02 §4.3 (Prelude); R2-IN-10

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Furis | Normal Attack | hitscan, Auto | IMP 3, PUN 14, SLA 3 | 20 | 5 % | 2x | 12 % | 10 | 35 | 1 | – |
| Furis | **Incarnon Form** | hitscan, Held | HEA 100 | 100 | 26 % | 3.4x | 24 % | 12 | 280 | 1 | falloff 100 % → 52 % (10–16 m) |
| Mk1-Furis | Normal Attack | hitscan, Auto | IMP 1.95, PUN 9.1, SLA 1.95 | 13 | 5 % | 2x | 1 % | 8.33 | 35 | 1 | – |
| Mk1-Furis | **Incarnon Form** | hitscan, Held | HEA 60 | 60 | 20 % | 3x | 8 % | 12 | 280 | 1 | falloff 100 % → 78.33 % (10–16 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Haven Foray | Increase Base Damage by +28 / 34. With Overshields: Increase Base Damage by +30. | second half: with Overshields | X; X | text | AC-33 |
| 2 | Stormburst | Increase Base Damage by +28 / 34. On hitting enemies affected by Electricity Status: +0.4 Multishot for 2s. Stacks up to 3x. | hit on a target with an Electricity status; 3 stacks; 2 s | X; +0.4 multishot per stack, base or relative not stated | unstated | AC-33 |
| 3 | Practiced Grip | Increase Accuracy by +50%. | – | none | – | needs none |
| 3 | Extended Volley | Increase Base Magazine Capacity by +25. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Executioner's Fortune | On Headshot: 10% chance for Instant Reload. | on headshot, 10 % | instant reload: no rule in 06 | unstated | **not covered anywhere** |
| 4 | Headcracker | On Headshot: +5% Fire Rate for 2s. Stacks up to 10x. | on headshot, 50 % chance; 10 stacks; 2 s | ΣFR | rule | AC-33 |
| 4 | Prelude of Might | With Critical Chance below 40%: Increase Base Critical Damage Multiplier by +3x. | with Critical Chance below 40% | CDM0+ | text | 02 §4.3 |
| 4 | Elemental Balance | Increase Base Status Chance by +28 / 39%. | – | SC0+ | text | rule of 02 §4.6 |

#### 3.2.9 Gammacor

- **Variants (column order of all values):** Gammacor, Synoid Gammacor. Source: `W:Gammacor_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 1 rounds per hit, 15 hits fill 15 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 15 s (calculated).
- **Form:** Semi-auto projectile (forced Impact) that pulls enemies within 5 m for 1.2 s, then a Cold blast with a forced Cold proc, falloff 100 % to 70 %.
- **Flat damage of Evolution II reaches:** A: every attack of the form; no page says so.
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **unsettled** (wiki default: adding; the checklist says "Additive" but names only "Hitscan", see 2.3).
- **Bugs and notes:** Page note says 760 Cold; the patch note on the same page and the module say 660 (Synoid 800).
- **In our documents:** AC-33; R2-IN-03, R2-IN-10

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Gammacor | Normal Attack | hitscan, Held | MAG 16 | 16 | 8 % | 1.8x | 20 % | 12 | 60 | 1 | cost 0.5 |
| Gammacor | **Incarnon Form** | projectile, Semi-Auto | IMP 80 | 80 | 14 % | 1.8x | 22 % | 1 | 15 | 1 | forced Impact |
| Gammacor | **Incarnon Form Radial Attack** | radial | COL 660 | 660 | 14 % | 1.8x | 22 % | 1 | – | 1 | forced Cold; delay 1.2 s; radius 5 m; falloff 100 % → 70 % (0–5 m) |
| Synoid Gammacor | Normal Attack | hitscan, Held | MAG 21 | 21 | 20 % | 2x | 28 % | 12 | 80 | 1 | cost 0.5 |
| Synoid Gammacor | **Incarnon Form** | projectile, Semi-Auto | IMP 100 | 100 | 20 % | 2x | 28 % | 1 | 15 | 1 | forced Impact |
| Synoid Gammacor | **Incarnon Form Radial Attack** | radial | COL 800 | 800 | 20 % | 2x | 28 % | 1 | – | 1 | forced Cold; delay 1.2 s; radius 5 m; falloff 100 % → 70 % (0–5 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Sage's Resolve | Increase Base Damage by +10. With Channeled Ability Active: +25% Multishot. | second half: with Channeled Ability Active | X; ΣMS | text | AC-33 |
| 2 | Infused Shots | Increase Base Damage by +6. On 50 Energy Spent: Increase Base Damage by +5 for 10s. Stacks up to 4x. | per 50 energy spent; 4 stacks; 10 s, all lost together | X; X per stack | text | AC-33 |
| 3 | Evolved Autoloader | +50% Magazine Reloaded/s when Holstered. | – | none while the weapon is held | – | needs none |
| 3 | Moonrise Velocity | +8 Range. | – | none on one target | – | needs none |
| 3 | Extended Volley | Increase Base Magazine Capacity by +40. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 4 | Critical Parallel | Increase Base Critical Chance by +20 / 10%. Increase Base Critical Damage Multiplier by +0.2x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +12 / 6%. Increase Base Status Chance by +10 / 6%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Elemental Balance | Increase Base Status Chance by +20 / 10%. | – | SC0+ | text | rule of 02 §4.6 |

#### 3.2.10 Kunai

- **Variants (column order of all values):** Kunai, Mk1-Kunai. Source: `W:Kunai_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 5 rounds per hit, 4 hits fill 20 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 6 s (calculated).
- **Form:** Two head-seeking projectiles; punch-through ignored; Concealed Explosives disabled.
- **Flat damage of Evolution II reaches:** T for the CO part: "CO-bonus DOES use base damage increase Evolution".
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **multiplying** (tested: numbers).
- **Bugs and notes:** Survivor's Edge status bonus "is divided among the 2 projectiles in Incarnon mode, resulting in +6%". Arsenal shows Deathtrap Trigger as permanent.
- **In our documents:** 04 §2.1, §5.12, §2.14 rows 123, 124; NF-5; R2-IN-02

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Kunai | Normal Attack | projectile, Auto | IMP 4.6, PUN 34.5, SLA 6.9 | 46 | 8 % | 1.6x | 8 % | 3.33 | 10 | 1 | – |
| Kunai | **Incarnon Form** | projectile, Auto | IMP 8, PUN 14, SLA 18 | 40 | 18 % | 2x | 16 % | 3.33 | 20 | 2 | – |
| Mk1-Kunai | Normal Attack | projectile, Auto | IMP 4, PUN 30, SLA 6 | 40 | 5 % | 2x | 2.5 % | 3.33 | 10 | 1 | – |
| Mk1-Kunai | **Incarnon Form** | projectile, Auto | IMP 4.8, PUN 8.4, SLA 10.8 | 24 | 14 % | 2x | 5 % | 3.33 | 20 | 2 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Swift Conclusion | Increase Damage by +70 / 80. Increase Damage by +200% if enemy has less than half health. | second half: target below 50 % health | X; C +2.00 | note | 04 §2.1, §5.12 |
| 2 | Sage's Resolve | Increase Base Damage by +80 / 70. With Channeled Ability active: +100% Multishot. | second half: with Channeled Ability active | X; ΣMS | text | AC-33 |
| 3 | Swift Deliverance | +60% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Extended Volley | Increase Base Magazine Capacity by +10. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Rapid Reinforcement | +50% Reload Speed. | – | ΣRL | note | rule of 06 §5.7 |
| 4 | Deathtrap Trigger | On equip from Primary: Increase Base Critical Chance by +40 / 42% for 4s. Increase Base Critical Damage Multiplier by +1.4 / 1x for 4s. | on equip from primary; 4 s | CC0+; CDM0+ | text | AC-33 |
| 4 | Accelerating Volley | On Fire: +20% Fire Rate for 0.5s. Stacks up to 5x. | on fire; 5 stacks; 0.5 s | ΣFR +0.20 per stack | note | AC-33 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +12%. Increase Base Status Chance by +12%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |

#### 3.2.11 Lato

- **Variants (column order of all values):** Lato, Lato Vandal, Lato Prime. Source: `W:Lato_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 4 rounds per hit, 6 hits fill 24 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 6 to 6.9 s (calculated).
- **Form:** Two pellets per shot, punch-through 0.4 / 0.8 / 1.0 m (Lato / Vandal / Prime), ricochet to one enemy.
- **Flat damage of Evolution II reaches:** T, but the number contradicts "per pellet": CO catalogue 174 = 152 + 22 (Lato Vandal), per pellet would be 196 (R2-IN-05).
- **Condition Overload type bonuses:** Lato, Lato Prime: normal adding; form (hitscan) **adding** (tested on the weapon, form not named); Lato Vandal: normal adding; form (hitscan) **adding** (tested: numbers).
- **Bugs and notes:** "Galvanized Shot ignores the base damage value of both Evolution II perks" (Lato Vandal form).
- **In our documents:** 01 §4.6; 04 §2.14 row 127; R2-IN-05

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Lato | Normal Attack | hitscan, Semi-Auto | IMP 10, PUN 10, SLA 20 | 40 | 10 % | 1.8x | 6 % | 4.5 | 15 | 1 | – |
| Lato | **Incarnon Form** | hitscan, Semi-Auto | IMP 16, PUN 16, SLA 32 | 64 | 16 % | 2.6x | 6 % | 3.5 | 24 | 2 | punch-through 0.4 m |
| Lato Vandal | Normal Attack | hitscan, Semi-Auto | IMP 6.9, PUN 11.5, SLA 27.6 | 46 | 26 % | 2.4x | 10 % | 5 | 15 | 1 | – |
| Lato Vandal | **Incarnon Form** | hitscan, Semi-Auto | IMP 19, PUN 19, SLA 38 | 76 | 34 % | 3x | 10 % | 4 | 24 | 2 | punch-through 0.8 m |
| Lato Prime | Normal Attack | hitscan, Semi-Auto | IMP 6, PUN 12, SLA 42 | 60 | 30 % | 2.6x | 20 % | 5 | 20 | 1 | – |
| Lato Prime | **Incarnon Form** | hitscan, Semi-Auto | IMP 19.5, PUN 19.5, SLA 39 | 78 | 36 % | 3.2x | 15 % | 4 | 24 | 2 | punch-through 1 m |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Haven Foray | Increase Base Damage by +40 / 22 / 2. With Overshields: Increase Base Damage by +40 / 40 / 34. | second half: with Overshields | X; X | text | AC-33 |
| 2 | Reified Bane | Increase Base Damage by +30 / 12 / 2. On Reload from Empty Magazine: Increase Base Damage by +30 / 30 / 24. | second half: on reload from empty; until a partial reload; kept in the form | X; X | note | AC-33 |
| 3 | Void's Guidance | +50% Accuracy. -50% Recoil. | – | none | – | needs none |
| 3 | Marksman's Gain | On Headshot: 20% chance for +50% Ammo Efficiency for 6s. | on headshot, 20 %; 6 s; not in the form | AE +0.50 | rule | AC-170 |
| 3 | Exact Penance | On Kill: 50% chance for Instant Reload. | on kill, 50 %; not in the form | instant reload: no rule in 06 | unstated | **not covered anywhere** |
| 4 | Survivor's Edge | Increase Base Critical Chance by +20 / 6 / 4%. Increase Base Status Chance by +12 / 12 / 10%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Deathtrap Trigger | On Equip from Primary: Increase Base Critical Chance by +50 / 38 / 30% for 4s. Increase Base Critical Damage Multiplier by +3.2 / 2.6 / 2.3x for 4s. | on equip from primary; 4 s | CC0+; CDM0+ | text | AC-33 |
| 4 | Carnage Reign | +40% Direct Damage per Status Type affecting the target. | – | C (0.40·n) | rule | 04 §2.1 |

#### 3.2.12 Lex

- **Variants (column order of all values):** Lex, Lex Prime. Source: `W:Lex_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 2 rounds per hit, 10 hits fill 20 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 29.9 s (calculated).
- **Form:** Wide Radiation projectile, forced Impact proc, headshot multiplier 1x, 28 m, falloff 100 % to 66.7 % from 10 to 18 m.
- **Flat damage of Evolution II reaches:** T (CO catalogue 1220 = 1200 + 20, Lex Prime).
- **Condition Overload type bonuses:** Lex: normal adding; form (projectile) **unsettled** (wiki default: adding; the checklist says "Additive" but names only "Hitscan", see 2.3); Lex Prime: normal adding; form (projectile) **adding** (tested: numbers).
- **Bugs and notes:** Forced proc, falloff and range are missing from the base Lex record in the module (R2-IN-07). Executioner's Dawn "Does not work".
- **In our documents:** 04 §2.14 row 128; 02 §4.5 (1x list); R2-IN-07

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Lex | Normal Attack | hitscan, Semi-Auto | IMP 13, PUN 104, SLA 13 | 130 | 20 % | 2x | 10 % | 1.08 | 6 | 1 | – |
| Lex | **Incarnon Form** | projectile, Semi-Auto | IMP 300, RAD 700 | 1000 | 30 % | 3x | 22 % | 0.67 | 20 | 1 | punch-through 1.4 m |
| Lex Prime | Normal Attack | hitscan, Semi-Auto | IMP 18, PUN 144, SLA 18 | 180 | 25 % | 2x | 25 % | 2.08 | 8 | 1 | – |
| Lex Prime | **Incarnon Form** | projectile, Semi-Auto | IMP 400, RAD 800 | 1200 | 35 % | 3x | 44 % | 0.67 | 20 | 1 | forced Impact; punch-through 1.4 m; falloff 100 % → 66.67 % (10–18 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Hoplite Virtue | Increase Base Damage by +80 / 20. On Shield Break: Increase Base Damage by +80 for 8 seconds. | second half: on Shield Break; 8 s | X; X | text | 04 §5.13 |
| 2 | Trusty Sidearm | Increase Base Damage by +80 / 20. With Channeled Ability active: +60% Ammo Efficiency. | second half: with Channeled Ability active | X; AE | text | AC-170 |
| 3 | Lex Talionis | On Headshot: -20% Weapon Recoil and +20% Accuracy for 4s. Stacks up to 4x. | on headshot | accuracy and recoil: no damage | – | needs none |
| 3 | Extended Volley | Increase Base Magazine Capacity by +10. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Ready Retaliation | On Reload From Empty: +100% Reload Speed. | on Reload From Empty | ΣRL | rule | AC-33 |
| 4 | Executioner's Dawn | On Equip: +100% Headshot Damage for 4s. | on equip; 4 s | ΣHS +1.00 by the text; the page says "Does not work" | note | AC-33 |
| 4 | Elemental Balance | Increase Base Status Chance by +40 / 30%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Critical Parallel | Increase Base Critical Chance by +20 / 19%. Increase Base Critical Damage Multiplier by +0.4x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |

#### 3.2.13 Sicarus

- **Variants (column order of all values):** Sicarus, Sicarus Prime. Source: `W:Sicarus_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 10 rounds per hit, 12 hits fill 120 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 11.2 to 14.6 s (calculated).
- **Form:** 3-round bursts that ricochet to one enemy within 6 m.
- **Flat damage of Evolution II reaches:** A for size; the CO half is stated: "The increased Base Damage from Feigned Retreat and King's Gambit is not taken into account for the damage bonus of Galvanized Shot".
- **Condition Overload type bonuses:** all: normal adding; form (hitscan) **adding** (tested on the weapon, form not named).
- **In our documents:** AC-33, AC-34

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Sicarus | Normal Attack | hitscan, Burst | IMP 21, PUN 4.5, SLA 4.5 | 30 | 16 % | 2x | 6 % | 3.5 | 15 | 1 | burst 3, 0.04 s |
| Sicarus | **Incarnon Form** | hitscan, Burst | IMP 28, PUN 6, SLA 6 | 40 | 20 % | 3x | 20 % | 3.5 | 120 | 1 | burst 3, 0.04 s |
| Sicarus Prime | Normal Attack | hitscan, Burst | IMP 20, PUN 15, SLA 15 | 50 | 25 % | 2x | 20 % | 5 | 24 | 1 | burst 3, 0.04 s |
| Sicarus Prime | **Incarnon Form** | hitscan, Burst | IMP 24, PUN 18, SLA 18 | 60 | 30 % | 3x | 20 % | 5 | 120 | 1 | burst 3, 0.04 s |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Feigned Retreat | Increase Base Damage by +50 / 40. +40% Damage to enemies below half Health. | second half: target below 50 % health | X; C-like +0.40, "additive with mods such as Hornet Strike", ignores the flat | note | AC-34 |
| 2 | King's Gambit | Increase Base Damage by +50 / 40. x0 Critical Chance on Bodyshots, +150% Critical Chance on Weakpoint Hits. | body hit / weak-point hit | X; CC ×0 on body hits; ΣCC_WP +1.50 | note | AC-33 |
| 3 | Void's Guidance | +40% Accuracy. | – | none | – | needs none |
| 3 | Rapid Reinforcement | +50% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 3 | Extended Volley | Increase Base Magazine Capacity by +9 / 12. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +18 / 14%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Survivor's Edge | Increase Base Critical Chance by 12 / 9%. Increase Base Status Chance to 12 / 9%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Wiseman's Regard | Increase Base Status Chance by 30% of current Critical Chance, up to 40%. | – | SC0+ = min(0.40, 0.30·CC) | note | AC-33 |

#### 3.2.14 Stug

- **Variants (column order of all values):** Stug. Source: `W:Stug_Incarnon_Genesis`.
- **Charge and end:** direct hits (a blob exploding on its host counts once more): 4 rounds per hit, 30 hits fill 120 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 30 s (calculated).
- **Form:** Blobs that stack to 5, explode after 1.5 s and release 2 to 5 bouncing blobs with up to 3 explosions each (1.5 m).
- **Flat damage of Evolution II reaches:** S: the +175 or +300 "is only applied once to the embed DoT and explosion, regardless of the number of stacks".
- **Condition Overload type bonuses:** all: normal none; form (aoe) **none** (tested: numbers).
- **Bugs and notes:** The charged alternate fire "becomes unavailable while the Incarnon Adapter is installed" (R2-IN-13). Multishot adds stacks, not blobs, and no extra charge.
- **In our documents:** 06 §6.6; 04 §2.14 row 139; AC-35, AC-88

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Stug | Blob Embed | radial | COR 4 | 4 | 5 % | 1.5x | 10 % | 4 | 20 | 1 | radius 2 m; falloff 100 % → 0 % (0–2 m) |
| Stug | Blob Explosion | radial | COR 75 | 75 | 5 % | 1.5x | 10 % | 4 | – | 1 | delay 1.5 s; radius 0.3 m; falloff 100 % → 70 % (0–0.3 m) |
| Stug | **Incarnon Form Blob Embed** | radial | COR 50 | 50 | 15 % | 2x | 20 % | 4 | 120* | 1 | radius 2 m; falloff 100 % → 0 % (0–2 m) |
| Stug | **Incarnon Form Blob Explosion** | radial | COR 200 | 200 | 15 % | 2x | 20 % | 4 | – | 1 | delay 1.5 s; radius 0.3 m; falloff 100 % → 70 % (0–0.3 m) |
| Stug | **Incarnon Form Bounce Explosion** | radial | COR 200 | 200 | 15 % | 2x | 20 % | 4 | – | 1 | radius 1.5 m; falloff 100 % → 100 % (0–1.5 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Blazing Barrel | Increase Base Damage by +175. On Firing: +5% Multishot. Stacks up to 10x. | on firing; 10 stacks; reset on reload | X; ΣMS | note | AC-33 |
| 2 | Overcharge Blast | Increase Base Damage by +300. With Energy Max above 700: +50% Blast Radius. | second half: maximum energy above 700 | X; blast radius (no effect on one target) | note | rule of 01 §4.6; AC-35 |
| 3 | Rapid Reinforcement | +50% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 3 | Swift Deliverance | +50% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Resonant Restore | On Reload From Empty: Increase Base Magazine Capacity by +10. Stacks up to 3x. | on reload from empty; 3 stacks; not in the form | Mag (base) +10 per stack | rule | AC-170 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +15%. Increase Base Status Chance by +15%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Deathtrap Trigger | Increase Base Critical Chance by +25%. Increase Base Critical Damage Multiplier by +1.5x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |
| 4 | Elemental Dominance | Increase Base Status Chance by +20%. Effect doubles in Incarnon Form. | doubles in the form | SC0+ | text | AC-33 |

#### 3.2.15 Vasto

- **Variants (column order of all values):** Vasto, Vasto Prime. Source: `W:Vasto_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 3 rounds per hit, 8 hits fill 24 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 3.6 s (calculated).
- **Form:** 6-round burst of 6 pellets each; cannot zoom; "cannot benefit from Semi-Pistol Cannonade" (W:Vasto_Prime).
- **Flat damage of Evolution II reaches:** T: per pellet (CO catalogue 564 = 6 × (70 + 24), Vasto Prime).
- **Condition Overload type bonuses:** Vasto: normal adding; form (hitscan) **adding** (tested on the weapon, form not named); Vasto Prime: normal adding; form (hitscan) **adding** (tested: numbers).
- **Bugs and notes:** Survivor's Edge: "Status Chance increase for Incarnon Form is divided by the innate multishot".
- **In our documents:** 01 §4.6; 04 §2.14 row 146; NF-5; R2-IN-02

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Vasto | Normal Attack | hitscan, Semi-Auto | IMP 22.5, PUN 22.5, SLA 45 | 90 | 20 % | 1.8x | 8 % | 2.5 | 6 | 1 | – |
| Vasto | **Incarnon Form** | hitscan, Burst | IMP 7.5, PUN 7.5, SLA 15 | 30 | 30 % | 2.8x | 2.67 % | 2.5 | 24 | 6 | burst 6, 0.1 s; falloff 100 % → 3.33 % (16–32 m) |
| Vasto Prime | Normal Attack | hitscan, Semi-Auto | IMP 16.5, PUN 16.5, SLA 77 | 110 | 22 % | 2.4x | 22 % | 2.5 | 6 | 1 | – |
| Vasto Prime | **Incarnon Form** | hitscan, Burst | IMP 10.5, PUN 10.5, SLA 49 | 70 | 30 % | 3.2x | 6.67 % | 2.5 | 24 | 6 | burst 6, 0.1 s; falloff 100 % → 1.43 % (16–32 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Lone Gun | Increase Base Damage by +66 / 24. With No Primary Equipped: Increase Base Damage by +40. Increase Base Magazine Capacity by +14. | second half: no primary equipped | X; X; Mag (base) | text | AC-33 |
| 2 | Deathtrap Trigger | Increase Base Damage by +66 / 24. On Equip From Primary: Increase Base Critical Chance by +30% for 3s. Increase Base Critical Damage Multiplier by +2.2 / 0.8x for 3s. | on equip from primary; 3 s (crit half) | X; CC0+; CDM0+ | text | AC-33 |
| 3 | Extended Volley | Increase Base Magazine Capacity by +6. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Marksman's Hand | -50% Weapon Recoil. | – | none | – | needs none |
| 3 | Awakened Readiness | +20% Magazine Reloaded per second when Holstered. | – | none while the weapon is held | – | needs none |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +16 / 18%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +10%. Increase Base Status Chance by +10%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Reaper's Plenty | On Headshot: Infinite Ammo for 2s. | on headshot; 2 s; not in the form | infinite ammo (06 §5.6) | text | AC-170 |

#### 3.2.16 Zylok

- **Variants (column order of all values):** Zylok, Zylok Prime. Source: `W:Zylok_Incarnon_Genesis`.
- **Charge and end:** weak-point hits: 1 rounds per hit, 12 hits fill 12 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 19.2 s (calculated).
- **Form:** One charged laser (0.6 s, hitscan) with a 6 m Heat blast, falloff 100 % to 40 % by the module (Reduction 0.6), 100 % to 60 % by the page.
- **Flat damage of Evolution II reaches:** T: direct 530 = 500 + 30 (Zylok Prime), blast 776 = 700 + 76 (CO catalogue).
- **Condition Overload type bonuses:** Zylok: normal adding; form (hitscan) **adding** (tested on the weapon, form not named); Zylok Prime: normal adding; form (hitscan) **adding** (tested: numbers).
- **Bugs and notes:** Precision's Payoff stacks are lost on entering the form, so only its fixed flat counts there.
- **In our documents:** 04 §2.14 rows 148, 149; AC-65; R2-IN-10

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Zylok | Normal Attack | hitscan, Duplex | IMP 44.8, PUN 16.8, SLA 78.4 | 140 | 8 % | 2x | 26 % | 1.8 | 8 | 1 | – |
| Zylok | **Incarnon Form** | hitscan, Charge | IMP 160, PUN 240 | 400 | 20 % | 2x | 40 % | 1 | 12 | 1 | charge 0.6 s |
| Zylok | **Incarnon Form Radial Attack** | radial | HEA 600 | 600 | 20 % | 2x | 40 % | 1 | – | 1 | radius 6 m; falloff 100 % → 40 % (0–6 m) |
| Zylok Prime | Normal Attack | hitscan, Duplex | IMP 63, PUN 21, SLA 126 | 210 | 12 % | 2.4x | 36 % | 1.8 | 12 | 1 | – |
| Zylok Prime | **Incarnon Form** | hitscan, Charge | IMP 200, PUN 300 | 500 | 26 % | 2.4x | 40 % | 1 | 12 | 1 | charge 0.6 s |
| Zylok Prime | **Incarnon Form Radial Attack** | radial | HEA 700 | 700 | 26 % | 2.4x | 40 % | 1 | – | 1 | radius 6 m; falloff 100 % → 40 % (0–6 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Precision's Payoff | Increase Base Damage by +76 / 30. On Burst Headshots: Increase Base Damage by +20. Stacks up to 3x. | both shots of a duplex pair hit the head; 3 stacks; lost on reload and in the form | X; X per stack | text | AC-33 |
| 2 | Mauler's Magazine | Increase Base Damage by +76 / 30. On Reload From Empty: Increase Base Critical Damage Multiplier by +1x. Stacks up to 2x. | on reload from empty; 2 stacks; lost on a partial reload | X; CDM0+ +1.0 per stack | text | AC-33 |
| 3 | Extended Volley | Increase Base Magazine Capacity by +12 / 18. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Rapid Reinforcement | +50% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 3 | Void's Guidance | +60% Accuracy. -60% Recoil. | – | none | – | needs none |
| 4 | Survivor's Edge | Increase Base Critical Chance by +20 / 22%. Increase Base Status Chance by +20 / 16%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +32 / 30%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Fatal Affliction | +40% Direct Damage per Status Type affecting the target. | – | C (0.40·n) | rule | 04 §2.1 |

#### 3.2.17 Laetum

- **Variants (column order of all values):** Laetum. Source: `W:Laetum`.
- **Charge and end:** weak-point hits: 18 rounds per hit, 12 hits fill 216 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. At the unmodded fire rate the magazine lasts 32.4 s (calculated).
- **Form:** Full auto; Impact on the direct hit and a 2 m Radiation blast (module name "Auto Radial Attack", without the word Incarnon), falloff 100 % to 80 %, blast 1x headshots, no punch-through.
- **Flat damage of Evolution II reaches:** No flat perk.
- **Condition Overload type bonuses:** all: normal adding; form (projectile) **adding** (tested: numbers).
- **Bugs and notes:** Devouring Attrition "May not not trigger against Bosses" (sic). CO "multiplies properly with Devouring Attrition perk".
- **In our documents:** 04 §5.12, §2.14 row 126; 02 §4.5

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Laetum | Normal Attack | projectile, Semi-Auto | IMP 64, SLA 96 | 160 | 22 % | 2.2x | 22 % | 2.5 | 12 | 1 | – |
| Laetum | **Incarnon Form** | projectile, Auto | IMP 100 | 100 | 22 % | 2.2x | 22 % | 6.67 | 216 | 1 | – |
| Laetum | **Auto Radial Attack** | radial | RAD 300 | 300 | 22 % | 2.2x | 22 % | 6.67 | – | 1 | radius 2 m; falloff 100 % → 80 % (0–2 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Marksman's Hand | -40% Recoil. | – | none | – | needs none |
| 2 | Rapid Wrath | +20% Fire Rate. | – | ΣFR | rule | rule of 06 §5.1 |
| 2 | Raptor's Chase | +50% Movement Speed while Aiming. | – | none | – | needs none |
| 3 | Lethal Rearmament | On Headshot: +30% Reload Speed for 12 seconds. Stacks up to 3 times. | on headshot; 3 stacks; 12 s, loses one at a time | ΣRL +0.30 per stack | rule | AC-170 |
| 3 | Awakened Readiness | 30% Magazine Reloaded per second while Holstered. | – | none while the weapon is held | – | needs none |
| 3 | Feather of Justice | Gain 60% Ammo Efficiency while Aim Gliding or Sliding. | aim gliding or sliding; not in the form | AE +0.60 | rule | AC-170 |
| 4 | Caput Mortuum | +50% Headshot damage. | – | ΣHS +0.50 | note | 02 §4.5 |
| 4 | Incarnon Efficiency | Headshots Build +50% more Incarnon Transmutation charge. | – | gauge gain ×1.5 (no rule in the spec) | note | **not covered anywhere** |
| 4 | Elemental Excess | +20% Status Chance. -10% Critical Chance. | – | ΣSC_abs +0.20; ΣCC_abs −0.10 | note | 02 §4.2, §4.6 |
| 5 | Devouring Attrition | 50% chance to deal +2000% damage on non-critical hits. | non-critical hit, 50 % chance | G ×21 | note | 04 §3.2, §5.12 |
| 5 | Reaper's Plenty | On Headshot: +40% Ammo Efficiency for 6 seconds. | on headshot; 6 s; not in the form | AE +0.40 | rule | AC-170 |
| 5 | Overwhelming Attrition | On Hit that is neither Critical nor applies a Status Effect: +400% damage for 10 seconds. Stacks up to 3 times. | hit without crit and without a proc; 3 stacks; 10 s, loses one at a time | A +4.00 per stack | note | 04 §5.12 |

#### 3.2.18 Onos

- **Variants (column order of all values):** Onos. Source: `W:Onos`.
- **Charge and end:** weak-point hits: 30 rounds per hit, 12 hits fill 350 rounds. Ends when the rounds are used, on manual switch (rest is lost) or on death. Magazine mods and ammo efficiency have no effect. The beam costs 1 round per tick, the charged shot 50: 7 charged shots.
- **Form:** Held beam that grows to 2.5x, then a charged Heat laser (50 rounds, forced Heat, 5 m punch-through) with a 3 m blast, falloff 100 % to 70 %. Beam costs 1 round per tick.
- **Flat damage of Evolution II reaches:** No flat perk.
- **Condition Overload type bonuses:** all: normal multiplying; form (projectile) **multiplying** (tested on the weapon, form not named).
- **Bugs and notes:** Galvanized Shot "is multiplicative to base damage sources on direct hits from primary fire". Sequential Skullbuster "does not affect Incarnon mode". The page gives Incarnon Efficiency as 75 per hit "up from 50"; the module gain is 30, so 45; both give 8 hits.
- **In our documents:** 06 §6.6, §7.1; AC-61, AC-79; IGT-68

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Onos | Normal Attack | projectile, Auto | PUN 220 | 220 | 26 % | 2.4x | 22 % | 1.4 | 20 | 1 | – |
| Onos | **Incarnon Form Held Damage** | projectile, Held | RAD 30 | 30 | 14 % | 1.6x | 18 % | 2 | 350 | 1 | punch-through 5 m |
| Onos | **Incarnon Form Charge Attack** | hitscan, Charge | HEA 2200 | 2200 | 38 % | 3.2x | 26 % | 0.25 | 350 (shared) | 1 | forced Heat; cost 50 |
| Onos | **Incarnon Form Charge Radial Attack** | radial | HEA 1100 | 1100 | 38 % | 3.2x | 26 % | 0.25 | – | 1 | radius 3 m; falloff 100 % → 70 % (0–3 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Marksman's Hand | -30% Recoil. | – | none | – | needs none |
| 2 | Rapid Wrath | +25% Fire Rate. | – | ΣFR | rule | rule of 06 §5.1 |
| 2 | Swift Deliverance | +50% Projectile Speed. | – | none (range falloff only) | – | needs none |
| 3 | Extended Volley | +10 Base Magazine Capacity. | – | Mag (base), not in the form | text | rule of 06 §5.5 |
| 3 | Rapid Reinforcement | +30% Reload Speed. | – | ΣRL | rule | rule of 06 §5.7 |
| 3 | Hunter's Rearmament | On Kill: 10% chance to replenish 10 Ammo. | on kill, 10 % | reserve ammo: no damage | – | needs none |
| 4 | Lethal Lance | On Kill: +2.5 Punch Through for 20s. | on Kill; 20 s | none on one target | – | needs none |
| 4 | Incarnon Efficiency | Headshots Build +50% more Incarnon Transmutation charge. | – | gauge gain ×1.5 (no rule in the spec) | note | **not covered anywhere** |
| 4 | Elemental Excess | +20% Status Chance. -10% Critical Chance. | – | ΣSC_abs +0.20; ΣCC_abs −0.10 | note | rule of 02 §4.2, 02 §4.6 |
| 5 | Sequential Skullbuster | On Consecutive Weakpoint Hits: +30% Headshot Damage. Stacks up to 4x. | consecutive weak-point hits; 4 stacks; not in the form | ΣHS +0.30 per stack | rule | AC-33 |
| 5 | Impaler's Ferocity | On Punch Through Hit: +200% Damage for 10s. | on punch-through hit; 10 s | A +2.00 | note | AC-33 |
| 5 | Devastation Cascade | Hitting enemies in Incarnon Form increases the Critical Chance and Critical Damage of the fully charged blast by +5%. Stacks up to 50 times. | hits of the held beam and its status ticks; 50 stacks; charged blast only | ΣCC_rel and ΣCD_rel +0.05 per stack | note | AC-33 |

### 3.3 Melee weapons

#### 3.3.1 Ack & Brunt

- **Variants (column order of all values):** Ack & Brunt. Source: `W:Ack_&_Brunt_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Ack & Brunt 745 / 149. The form replaces neither; its bonuses apply to both.
- **Form:** Aerial and slide attacks throw a spectral axe: 149 on contact, then a 303 Heat blast (5 m, forced Impact); aerial axes deal double. No stance, combo or melee damage bonus on either; elements, faction, crit, status and universal damage do apply.
- **Flat damage of Evolution II reaches:** S: melee hits only, not the axes.
- **Condition Overload type bonuses:** melee hits adding; axe direct hit: multiplying by the Genesis page ("multiplicative to base damage on spectral axes"), "No Effect" by the CO checklist: **contradiction**; axe explosion none.
- **Bugs and notes:** "The +150 damage of both Evolution II perks is not affected by Stance multipliers." CO on axes: the Genesis page says multiplicative on the direct hit, the CO checklist says "No Effect".
- **In our documents:** 07 §9.7; AC-35, AC-66, AC-93, AC-94; IGT-40

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Ack & Brunt | Normal Attack | melee hit | IMP 14.9, PUN 14.9, SLA 119.2 | 149 | 20 % | 2x | 10 % | 0.833 | – | 1 | – |
| Ack & Brunt | **Spectral Axe** | projectile | IMP 29.8, PUN 14.9, SLA 104.3 | 149 | 13 % | 2x | 33 % | 0.833 | – | 1 | – |
| Ack & Brunt | **Spectral Axe Explosion** | radial | HEA 303 | 303 | 13 % | 2x | 33 % | 0.833 | – | 1 | forced Impact; radius 5 m; falloff 100 % → 70 % (0–5 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Templar's Wrath | Increase Base Damage by +150. With Armor Over 450: +70% Heavy Attack Efficiency. | second half: with Armor Over 450 | X; ΣHAE | text | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 2 | Shieldmaiden's Rush | Increase Base Damage by +150. On Shield Break: +300% Combo Count Chance while Blocking for 11 seconds. | after own shields break; 11 s; while blocking | X; p_acc while blocking | rule | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 3 | Orokin Reach | +0.7 Range. | – | none on one target | – | needs none |
| 3 | Abiding Hold | Combo Timer pauses when weapon is holstered. | – | none while the weapon is held | – | needs none |
| 3 | Swift Break | +70% Heavy Attack Windup Speed. | – | ΣWU | rule | rule of 07 §5.3 |
| 4 | Rogue Readiness | On Kill: 50% chance for Primary and Secondary weapons instantly reload. | on kill, 50 % | reloads other weapons: outside a single-weapon schedule | – | needs none |
| 4 | Absolute Valor | Increase Base Critical Chance by +17%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Versatile Creed | Increase Base Critical Chance by +9%. Increase Base Status Chance by +9%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |

#### 3.3.2 Anku

- **Variants (column order of all values):** Anku. Source: `W:Anku_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Anku 1020 / 340. The form replaces neither; its bonuses apply to both.
- **Form:** After a slide attack hits: +3 range and a forced Slash proc on every attack for 6 s.
- **Flat damage of Evolution II reaches:** A: every melee strike; no page says so.
- **Condition Overload type bonuses:** melee hits adding (default for unlisted melee attacks, assumed), flat excluded; no form projectile.
- **In our documents:** AC-103; R2-IN-17

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Anku | Normal Attack | melee hit | IMP 25.5, PUN 136, SLA 8.5 | 170 | 20 % | 2x | 10 % | 1.08 | – | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Edge of Justice | Increase Base Damage by +50. With Melee Weapon Equipped: +40% Attack Speed. | second half: with Melee Weapon Equipped | X; ΣAS | text | AC-33 |
| 2 | Guardian's Promise | Increase Base Damage by +50. With Overshields: +80% Heavy Attack Efficiency. | second half: with Overshields | X; ΣHAE | text | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 3 | Standoff | Combo Timer paused when weapon is holstered. | – | none while the weapon is held | – | needs none |
| 3 | Swordsman's Celerity | +20% Movement Speed. | – | none | – | needs none |
| 3 | Swift Break | +60% Heavy Attack Wind Up Speed. | – | ΣWU | rule | rule of 07 §5.3 |
| 4 | Absolute Dominion | Increase Base Status Chance by +20%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Subtle Force | Increase Base Critical Chance by +6%. Increase Base Status Chance by +14%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Absolute Valor | Increase Base Critical Chance by +12%. | – | CC0+ | text | rule of 02 §4.2 |

#### 3.3.3 Bo

- **Variants (column order of all values):** Bo, Mk1-Bo, Bo Prime. Source: `W:Bo_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Bo 700 / 140; Mk1-Bo 450 / 90; Bo Prime 880 / 176. The form replaces neither; its bonuses apply to both.
- **Form:** +4 range, +50 % heavy attack efficiency.
- **Flat damage of Evolution II reaches:** A: every melee strike; no page says so.
- **Condition Overload type bonuses:** melee hits adding (default for unlisted melee attacks, assumed), flat excluded; no form projectile.
- **Bugs and notes:** "Combo count is unaffected by the evolution's +100% Combo Count Chance" (Swordsman's Flourish); W:Bo_Prime says neither Evolution II perk gives combo chance.
- **In our documents:** AC-103; R2-IN-14

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Bo | Normal Attack | melee hit | IMP 126, PUN 14 | 140 | 12.5 % | 2x | 20 % | 1 | – | 1 | – |
| Mk1-Bo | Normal Attack | melee hit | IMP 81, PUN 9 | 90 | 10 % | 2x | 10 % | 1 | – | 1 | – |
| Bo Prime | Normal Attack | melee hit | IMP 158.4, PUN 17.6 | 176 | 24 % | 2.6x | 32 % | 1.08 | – | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Stalwart Oak | Increase Base Damage by +110 / 90 / 34. With Armor over 450: +30 Parry Angle. +300% Combo Count Chance while Blocking. | blocking, armor over 450 | X; p_acc while blocking | rule | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 2 | Swordsman's Flourish | Increase Base Damage by +100 / 85 / 30. With Melee Weapon Equipped: +100% Combo Count Chance. | melee held, not quick melee | X; p_acc +1.00 by the text; the page says it has no effect | note | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 3 | Orokin Reach | +0.5 Range. | – | none on one target | – | needs none |
| 3 | Overhand | Base Heavy Attack Efficiency set at 20%. | – | ΣHAE: base set at 0.20 | text | **not covered anywhere** |
| 3 | Swordsman's Celerity | +20% Movement Speed. | – | none | – | needs none |
| 4 | Flashing Bleed | +40% chance of Slash Status on Impact Status Effect. | on Impact proc | forced SLA proc, p 0.40 | rule | AC-33 |
| 4 | Subtle Force | Increase Base Critical Chance by +12 / 15 / 6%. Increase Base Status Chance by +12 / 15 / 6%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Absolute Dominion | Increase Base Status Chance by +34 / 38 / 30%. | – | SC0+ | text | rule of 02 §4.6 |

#### 3.3.4 Ceramic Dagger

- **Variants (column order of all values):** Ceramic Dagger. Source: `W:Ceramic_Dagger_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Ceramic Dagger 280 / 280. The form replaces neither; its bonuses apply to both.
- **Form:** A heavy attack throws 2 spectral daggers: 350 on contact, then a 350 Heat blast (4 m, forced Impact). Universal damage only.
- **Flat damage of Evolution II reaches:** S: not the daggers, except the +80 of Breacher's Opportunity.
- **Condition Overload type bonuses:** melee hits adding, ignoring the +100 / +120 (stated); dagger direct hit **multiplying** (stated); explosion none. Checklist: "Unknown".
- **Bugs and notes:** Red Right Hand reaches one of the two daggers and no explosion.
- **In our documents:** 07 §9.7; AC-35, AC-66, AC-93; IGT-41

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Ceramic Dagger | Normal Attack | melee hit | IMP 14, PUN 126 | 140 | 10 % | 1.5x | 20 % | 1 | – | 1 | – |
| Ceramic Dagger | **Spectral Dagger** | projectile | IMP 35, PUN 116.67, SLA 198.33 | 350 | 10 % | 1.5x | 20 % | 1 | – | 1 | – |
| Ceramic Dagger | **Spectral Dagger Explosion** | radial | HEA 350 | 350 | 10 % | 1.5x | 20 % | 1 | – | 1 | forced Impact; radius 4 m; falloff 100 % → 70 % (0–4 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Gun and Blade | Increase Base Damage by +100. On Primary Kill: +1 Initial Combo. Stacks up to 100x. | on primary kill; 100 stacks; until death | X; IC +1 per stack | note | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 2 | Breacher's Opportunity | Increase Base Damage by +120. On Shield Break: Increase Base Damage by +80 for 8s. | second half: on Shield Break; 8 s | X; X | text | AC-33 |
| 3 | Orokin Reach | +1 Range. | – | none on one target | – | needs none |
| 3 | Adept Reflexes | +20 Initial Combo. | – | IC | rule | rule of 07 §6.5 |
| 3 | Rogue Readiness | On Kill: 40% chance for Instantly Reload Primary and Secondary weapons. | on kill, 40 % | reloads other weapons: outside a single-weapon schedule | – | needs none |
| 4 | Red Right Hand | On First Attack With Primary Equipped: Increase Base Critical Damage Multiplier by +2x. | first attack of a quick melee | CDM0+ +2.0 | text | AC-33 |
| 4 | Absolute Dominion | Increase Base Status Chance by +30%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Absolute Valor | Increase Base Critical Chance by +30%. | – | CC0+ | text | rule of 02 §4.2 |

#### 3.3.5 Destreza

- **Variants (column order of all values):** Destreza, Destreza Prime. Source: `W:Destreza_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death. A slam or heavy slam also activates it.
- **Heavy and slide attack, base value in the module:** Destreza 711 / 158; Destreza Prime 765 / 170. The form replaces neither; its bonuses apply to both.
- **Form:** A heavy attack sends 5 spectral rapiers (2 s, infinite punch-through) of 711 / 765 damage each = 4.5 × weapon base, with forced Slash and Impact. Each heavy kill adds +10 % Puncture, up to +300 %, until the form ends.
- **Flat damage of Evolution II reaches:** Disputed: the page says the Evolution II bonus "is not applied to the melee or the spectral rapiers"; DE's 43.0.7 note calls the missing number a UI-only issue.
- **Condition Overload type bonuses:** melee hits adding; rapiers **adding at ratio 2.0** (measured: 765 base, +1530).
- **Bugs and notes:** Heavy-only bonuses and the combo multiplier reach the rapiers only during a wind-up animation.
- **In our documents:** 04 §2.14 row 153; 07 §9.7; AC-35, AC-103; R2-IN-04; IGT-44, IGT-55

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Destreza | Normal Attack | melee hit | IMP 3.95, PUN 134.3, SLA 19.75 | 158 | 28 % | 2x | 14 % | 1 | – | 1 | – |
| Destreza | **Spectral Rapiers** † | projectile | weapon composition × 4.5 | 711 each | 28 % | 2x | 14 % | per heavy | – | 1 | 5 per heavy attack; forced Slash, Impact; infinite punch-through; 2 s |
| Destreza Prime | Normal Attack | melee hit | IMP 20.4, PUN 119, SLA 30.6 | 170 | 32 % | 3x | 20 % | 0.917 | – | 1 | – |
| Destreza Prime | **Spectral Rapiers** † | projectile | weapon composition × 4.5 | 765 each | 32 % | 3x | 20 % | per heavy | – | 1 | 5 per heavy attack; forced Slash, Impact; infinite punch-through; 2 s |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Weighted Impetus | Increase Base Damage by +50 / 40. On Heavy Attack Kill: +100% Heavy Attack Wind Up Speed for 8s. | on heavy attack kill; 8 s | X; ΣWU | note | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 2 | Piercing Stature | Increase Base Damage by +50 / 40. On Puncture Status Effect: Gain +20% Status Chance for 6 seconds. Stacks 5x. | on Puncture proc; 5 stacks; 6 s, independent timers | X; ΣSC_rel +0.20 per stack | note | AC-33 |
| 3 | Orokin Reach | +1 Range. | – | none on one target | – | needs none |
| 3 | Overhand | Base Heavy Attack Efficiency set at 30%. | – | ΣHAE: "Base Heavy Attack Efficiency set at 30%" | text | **not covered anywhere** |
| 3 | Adept Reflexes | +20 Initial Combo. | – | IC | rule | rule of 07 §6.5 |
| 4 | Absolute Dominion | Increase Base Status Chance by +20 / 16%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Critical Forte | Increase Base Critical Multiplier by +1.2 / 0.6x. | – | CDM0+ | text | rule of 02 §4.3 |
| 4 | Decisive Stature | Increase Base Critical Chance by 25% of current Status Chance, up to 35%. | – | CC0+ = min(0.35, 0.25·SC) | text | AC-33 |

#### 3.3.6 Dual Ichor

- **Variants (column order of all values):** Dual Ichor. Source: `W:Dual_Ichor_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Dual Ichor 488 / 244. The form replaces neither; its bonuses apply to both.
- **Form:** Every kill with the weapon, its status effects or a cloud leaves a 4 m Toxin cloud for 7 s: 350 Toxin (440 with an Evolution II perk), crit 0 %, status 50 %; takes melee, elemental, faction and stealth bonuses, not CO.
- **Flat damage of Evolution II reaches:** S: the clouds too (350 to 440).
- **Condition Overload type bonuses:** melee hits adding (assumed); clouds none (stated).
- **Bugs and notes:** U45: kills by Gas procs no longer create clouds. The page says the cloud is raised by "Incarnon form's innate +100% Melee Damage", and the flat adds 90, not 180, to 350, so 350 / 440 look like values before that bonus: 700 / 880 in the form (test R2-T6).
- **In our documents:** AC-103; R2-IN-04

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Dual Ichor | Normal Attack | melee hit | IMP 19, PUN 11, SLA 45, TOX 47 | 122 | 25 % | 3x | 15 % | 1.08 | – | 1 | – |
| Dual Ichor | **Toxin cloud** † | field, on kill | TOX 350 | 350 | 0 % | 1x | 50 % | not stated | – | 1 | radius 4 m; lasts 7 s; 440 with an Evolution II perk |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Alchemist's Wrath | Increase Base Damage by +90. 5 additional Combos on targets affected by Toxin. | hit on a target with Toxin | X; combo gain +5 | note | rule of 01 §4.6; AC-148 |
| 2 | Ronin's Rush | Increase Base Damage by +90. On striking target with final move of Neutral Combo: +30% Attack Speed for 33s. | last hit of the neutral combo; 33 s | X; ΣAS +0.30 | rule | AC-33 |
| 3 | Orokin Reach | +0.6 Range. | – | none on one target | – | needs none |
| 3 | Resolute Force | +7s Combo Duration. | – | combo duration (flat) | rule | rule of 07 §6.4 |
| 3 | Swift Break | +100% Heavy Attack Windup Speed. | – | ΣWU | rule | rule of 07 §5.3 |
| 4 | Absolute Valor | Increase Base Status Chance by +34%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Poison Parasite | On killing an enemy with 3+ Toxin Stacks: +33 Heal Regen/s for 9s. | on kill with 3 or more Toxin stacks | healing: no damage | – | needs none |
| 4 | Universal Readiness | Collecting ammo grants 5 Melee Combo counter. | ammo pickup | combo gain +5 | rule | **not covered anywhere** |

#### 3.3.7 Furax

- **Variants (column order of all values):** Furax, Mk1-Furax, Furax Wraith. Source: `W:Furax_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Furax 675 / 405; Mk1-Furax 450 / 270; Furax Wraith 695 / 417. The form replaces neither; its bonuses apply to both.
- **Form:** +90 % efficiency for heavy slams only; each heavy slam leaves a Heat field: 50 per second for 7 s, 5 m, crit 0 %, status 50 %; takes melee, faction and elemental mods, not heavy bonuses or combo.
- **Flat damage of Evolution II reaches:** A for the strikes; the field is not mentioned.
- **Condition Overload type bonuses:** melee hits adding (default for unlisted melee attacks, assumed), flat excluded; no form projectile.
- **Bugs and notes:** Kinetic Killer sets the crit multiplier to 4 on any hit that lands while sliding.
- **In our documents:** 07 §6.6 (EC-07-17); AC-103; R2-IN-04

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Furax | Normal Attack | melee hit | IMP 94.5, PUN 20.3, SLA 20.2 | 135 | 25 % | 2.3x | 11 % | 1 | – | 1 | – |
| Mk1-Furax | Normal Attack | melee hit | IMP 63, PUN 13.5, SLA 13.5 | 90 | 20 % | 2x | 10 % | 1 | – | 1 | – |
| Furax Wraith | Normal Attack | melee hit | IMP 97.3, PUN 20.9, SLA 20.8 | 139 | 30 % | 2.7x | 15 % | 1.08 | – | 1 | – |
| all Furax | **Heat field** † | field, on heavy slam | HEA 50 | 50 | 0 % | 1x | 50 % | 1 | – | 1 | radius 5 m; lasts 7 s |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Swordsman's Flourish | Increase Base Damage by +110 / 100 / 65. With Melee Weapon Equipped: +100% Combo Count Chance. | second half: with Melee Weapon Equipped | X; p_acc | text | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 2 | Kill Joy | Increase Base Damage by +90 / 80 / 55. +10% Attack Speed per enemy within 6m, stacks up to 5x. | per enemy within 6 m, up to 5 | X; ΣAS +0.10 per enemy | rule | AC-33 |
| 3 | Moonrise Velocity | +1 Range. | – | none on one target | – | needs none |
| 3 | Overhand | Heavy Attack Efficiency set at 20%. | – | ΣHAE: set at 0.20, does not lower the form's 0.90 for heavy slams | note | **not covered anywhere** |
| 3 | Standoff | Combo Timer pauses when weapon is holstered. | – | none while the weapon is held | – | needs none |
| 4 | Flashing Bleed | +40% chance of Bleed on Impact Status Effect. | on Impact proc | forced SLA proc, p 0.40 | rule | AC-33 |
| 4 | Kinetic Killer | Increase Base Critical Damage Multiplier to 4x on Slide Attacks. | hit lands while sliding | CDM0 set to 4 | note | AC-33 |
| 4 | Absolute Dominion | Increase Base Status Chance by +24 / 22 / 14%. | – | SC0+ | text | rule of 02 §4.6 |

#### 3.3.8 Hate

- **Variants (column order of all values):** Hate. Source: `W:Hate_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Hate 1380 / 460. The form replaces neither; its bonuses apply to both.
- **Form:** Forward and neutral combos launch one spectral blade: 130 on contact, then a 130 Heat blast (3 m) after 0.4 s. Universal damage only, and the stance multiplier of the launching strike.
- **Flat damage of Evolution II reaches:** S: not the blades.
- **Condition Overload type bonuses:** melee hits adding (assumed); blade direct hit affected, stacking not stated; explosion none. Checklist: empty.
- **In our documents:** 07 §9.7; AC-35, AC-66, AC-93

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Hate | Normal Attack | melee hit | IMP 34.5, PUN 34.5, SLA 161 | 230 | 30 % | 2.5x | 20 % | 0.917 | – | 1 | – |
| Hate | **Spectral Blade** | projectile | IMP 19.5, PUN 19.5, SLA 91 | 130 | 30 % | 2.5x | 20 % | 0.917 | – | 1 | – |
| Hate | **Spectral Blade Explosion** | radial | HEA 130 | 130 | 30 % | 2.5x | 20 % | 0.917 | – | 1 | delay 0.4 s; radius 3 m; falloff 100 % → 70 % (0–3 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Swordsman's Flourish | Increase Base Damage by +30. With Melee Weapon Equipped: +100% Combo Count Chance. | second half: with Melee Weapon Equipped | X; p_acc | text | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 2 | Stalker's Legacy | Increase Base Damage by +30. With Dread and Despair equipped: +30 Initial Combo. | Dread and Despair equipped | X; IC +30 | rule | flat: rule of 01 §4.6; rest: **not covered anywhere** |
| 3 | Orokin Reach | +0.8 Range. | – | none on one target | – | needs none |
| 3 | Swift Break | +60% Heavy Attack Wind Up Speed. | – | ΣWU | rule | rule of 07 §5.3 |
| 3 | Resolute Force | +10s Combo Duration. | – | combo duration (flat) | rule | rule of 07 §6.4 |
| 4 | Absolute Valor | Increase Base Critical Chance by +10%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Absolute Dominion | Increase Base Status Chance by +20%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Subtle Force | Increase Base Critical Chance by +6%. Increase Base Status Chance by +10%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |

#### 3.3.9 Magistar

- **Variants (column order of all values):** Magistar, Sancti Magistar. Source: `W:Magistar_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Magistar 1260 / 420; Sancti Magistar 1440 / 480. The form replaces neither; its bonuses apply to both.
- **Form:** +30 initial combo, +50 % heavy wind-up speed; Sancti Magistar heals on hit.
- **Flat damage of Evolution II reaches:** A for the strikes.
- **Condition Overload type bonuses:** melee hits adding, ignoring the flat and the stance multiplier (stated).
- **Bugs and notes:** Flashing Bleed rolls once per hit and only when the hit has no other Slash proc (R2-IN-15). "Condition Overload ignores damage bonuses of Crushing Verdict and Edge Of Justice as well as Stance multipliers."
- **In our documents:** AC-103; R2-IN-15

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Magistar | Normal Attack | melee hit | IMP 168, PUN 31.5, SLA 10.5 | 210 | 20 % | 2x | 10 % | 0.833 | – | 1 | – |
| Sancti Magistar | Normal Attack | melee hit | IMP 192, PUN 36, SLA 12 | 240 | 30 % | 2x | 20 % | 1 | – | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Crushing Verdict | Increase Base Damage by +100 / 20. With Channeled Ability active: Increase Follow Through by +40%. | second half: channelled ability active | X; follow-through (hits after the first enemy only) | text | rule of 01 §4.6 |
| 2 | Edge Of Justice | Increase Base Damage by +100 / 20. With Melee Weapon Equipped: +40% Attack Speed. | second half: with Melee Weapon Equipped | X; ΣAS | text | AC-33 |
| 3 | Seismic Slam | +100% Slam Radius. | – | none on one target | – | needs none |
| 3 | Orokin Reach | +1.4 Range. | – | none on one target | – | needs none |
| 3 | Swift Break | +30% Heavy Attack Wind Up Speed. | – | ΣWU | rule | rule of 07 §5.3 |
| 4 | Flashing Bleed | +50% Chance of Bleed on Impact Status Effect. | on Impact proc, once per hit, only without another Slash proc | forced SLA proc, p 0.50 | note | AC-33 |
| 4 | Subtle Force | Increase Base Critical Chance by +8%. Increase Base Status Chance by +8%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Critical Parallel | Increase Base Critical Chance by +16 / 12%. Increase Base Critical Damage Multiplier by +1 / 0.2x. | – | CC0+; CDM0+ | text | rule of 02 §4.2, 02 §4.3 |

#### 3.3.10 Nami Solo

- **Variants (column order of all values):** Nami Solo. Source: `W:Nami_Solo_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Nami Solo 1032 / 344. The form replaces neither; its bonuses apply to both.
- **Form:** +3 range.
- **Flat damage of Evolution II reaches:** A: every melee strike; no page says so.
- **Condition Overload type bonuses:** melee hits adding (default for unlisted melee attacks, assumed), flat excluded; no form projectile.
- **In our documents:** AC-103

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Nami Solo | Normal Attack | melee hit | IMP 25.8, PUN 25.8, SLA 120.4 | 172 | 15 % | 2x | 25 % | 1 | – | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Brigand's Frenzy | Increase Base Damage by +80. On Equip: +30% Attack Speed for 4s. | on equip; 4 s | X; ΣAS +0.30 | rule | AC-33 |
| 2 | Master's Flourish | Increase Base Damage by +80. On Finisher Kill: +40 Health per second for 10s. | on finisher kill | X; healing: no damage | text | rule of 01 §4.6 |
| 3 | Lone Blade | With Melee Weapon Equipped: Increase Base Follow Through by +60%. | melee held, not quick melee | follow-through (hits after the first enemy only) | note | needs none |
| 3 | Swift Break | +50% Heavy Attack Windup Speed. | – | ΣWU | rule | rule of 07 §5.3 |
| 3 | Resolute Force | +6s Combo Duration. | – | combo duration (flat) | rule | rule of 07 §6.4 |
| 4 | Absolute Valor | Increase Base Critical Chance by +21%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Versatile Creed | Increase Base Critical Chance by +14%. Increase Base Status Chance by +14%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Absolute Dominion | Increase Base Status Chance by +30%. | – | SC0+ | text | rule of 02 §4.6 |

#### 3.3.11 Obex

- **Variants (column order of all values):** Obex, Prisma Obex. Source: `W:Obex_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 90 s by the page (module field: 180); cannot be refreshed or cancelled; lost on death. A slam or heavy slam also activates it.
- **Heavy and slide attack, base value in the module:** Obex 1440 / 240; Prisma Obex 1800 / 300. The form replaces neither; its bonuses apply to both.
- **Form:** Each finisher strike also deals its damage within 12 m without falloff. Lasts 90 s by the page; module says 180.
- **Flat damage of Evolution II reaches:** S: "Bonus base damage does not function" on both Evolution II perks.
- **Condition Overload type bonuses:** melee hits adding (default for unlisted melee attacks, assumed), flat excluded; no form projectile.
- **Bugs and notes:** Ground finishers trigger one radial per strike. Radials from Mercy kills only when hosting.
- **In our documents:** AC-35, AC-103; R2-IN-04; IGT-44

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Obex | Normal Attack | melee hit | IMP 84, PUN 18, SLA 18 | 120 | 25 % | 2x | 10 % | 1 | – | 1 | – |
| Obex, Prisma Obex | **Finisher radial** † | radial, on finisher | as the finisher strike | as the finisher | as weapon | as weapon | not stated | per finisher strike | – | 1 | radius 12 m; no falloff |
| Prisma Obex | Normal Attack | melee hit | IMP 105, PUN 22.5, SLA 22.5 | 150 | 25 % | 2x | 30 % | 1.33 | – | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Balanced Stagger | Increase Base Damage by +50 / 10. 20% chance to stun enemies hit by a Neutral Combo, opening them to finishers. | neutral combo hit, 20 % | X (page: "does not function"); stun: no damage | note | AC-35 |
| 2 | Armored Finisher | Increase Base Damage by +50 / 10. With Armor over 450: +80% Finisher Damage. | second half: armor over 450 | X (page: "does not function"); finisher damage bonus +0.80 | note | AC-33 |
| 3 | Rapid Conclusion | On Finisher Kill: +2.5% Parkour Velocity. Stacks up to 16x. | on finisher kill | movement: no damage | – | needs none |
| 3 | Orokin Reach | +1.2 Range. | – | none on one target | – | needs none |
| 3 | Standoff | Combo Timer pauses when weapon is holstered. | – | none while the weapon is held | – | needs none |
| 4 | Subtle Force | Increase Base Critical Chance by +10%. Increase Base Status Chance by +18 / 12%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Absolute Dominion | Increase Base Status Chance by +28 / 20%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Critical Coefficient | Increase Base Critical Damage Multiplier by +0.6x. Effect doubles in Incarnon Form. | doubles in the form | CDM0+ | text | AC-33 |

#### 3.3.12 Okina

- **Variants (column order of all values):** Okina, Okina Prime. Source: `W:Okina_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Okina 280 / 280; Okina Prime 368 / 368. The form replaces neither; its bonuses apply to both.
- **Form:** Kills create up to 6 spectral daggers that seek enemies within 15 m: 140 / 184 on contact with 10 forced Cold stacks, then a 4 m Cold blast with 1 more. Universal damage only.
- **Flat damage of Evolution II reaches:** S: only the spectral daggers, not the melee hits.
- **Condition Overload type bonuses:** melee hits adding (assumed); dagger direct hit **multiplying** (stated: "multiplicative to sources of universal base damage"); explosion none. Checklist: "Special".
- **Bugs and notes:** U45: kills by Gas procs no longer create daggers.
- **In our documents:** 07 §9.7; AC-35, AC-66, AC-93; IGT-41

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Okina | Normal Attack | melee hit | IMP 7, PUN 63, SLA 70 | 140 | 16 % | 2x | 20 % | 1.08 | – | 1 | – |
| Okina | **Spectral Dagger** | projectile | IMP 21, PUN 49, SLA 70 | 140 | 16 % | 2x | 20 % | 1.08 | – | 1 | – |
| Okina | **Spectral Dagger Explosion** | radial | COL 140 | 140 | 16 % | 2x | 20 % | 1.08 | – | 1 | forced Cold; radius 4 m; falloff 100 % → 100 % (0–4 m) |
| Okina Prime | Normal Attack | melee hit | IMP 9.2, PUN 64.4, SLA 110.4 | 184 | 30 % | 2.6x | 24 % | 1.17 | – | 1 | – |
| Okina Prime | **Spectral Dagger** | projectile | IMP 27.6, PUN 64.4, SLA 92 | 184 | 30 % | 2.6x | 24 % | 1.17 | – | 1 | – |
| Okina Prime | **Spectral Dagger Explosion** | radial | COL 184 | 184 | 30 % | 2.6x | 24 % | 1.17 | – | 1 | forced Cold; radius 4 m; falloff 100 % → 100 % (0–4 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Seeing Red | Increase Base Damage by +60 / 20. 5 additional Combos on targets affected by Slash Status. | hit on a target with Slash | X; combo gain +5 | text | AC-35 (flat); AC-148 |
| 2 | Synergist Surety | Increase Base Damage by +60 / 20. On Critical Hit: +8 / 6% Status Damage for 10s. Stacks up to 5x. | on critical hit; 5 stacks; 10 s | X; A_sd per stack | rule | AC-33 |
| 3 | Orokin Reach | +1 Range. | – | none on one target | – | needs none |
| 3 | Standoff | Combo Timer pauses when weapon is holstered. | – | none while the weapon is held | – | needs none |
| 3 | Swordsman's Celerity | +30% Movement Speed. | – | none | – | needs none |
| 4 | Commodore's Fortune | Increase Base Critical Chance by +12 / 6%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Alchemy of War | Increase Base Status Chance by +16 / 12%. +25% Status Duration. | – | SC0+; status duration +0.25 (03) | rule | **not covered anywhere** |
| 4 | Survivor's Edge | Increase Base Critical Chance by +6 / 2%. Increase Base Status Chance by +10 / 8%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |

#### 3.3.13 Sibear

- **Variants (column order of all values):** Sibear. Source: `W:Sibear_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Sibear 1620 / 540. The form replaces neither; its bonuses apply to both.
- **Form:** +50 % heavy wind-up speed; heavy slams leave a slowing field for 4 s (no damage stated).
- **Flat damage of Evolution II reaches:** A: every melee strike; no page says so.
- **Condition Overload type bonuses:** melee hits adding (default for unlisted melee attacks, assumed), flat excluded; no form projectile.
- **In our documents:** AC-103

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Sibear | Normal Attack | melee hit | COL 130, IMP 70, PUN 20, SLA 50 | 270 | 15 % | 2x | 30 % | 1 | – | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Master's Shatter | Increase Base Damage by +20. 10 additional Combo on targets affected by Cold Status. | hit on a target with Cold | X; combo gain +10 | text | rule of 01 §4.6; AC-148 |
| 2 | Thane's Wrath | Increase Base Damage by +20. With Armor Over 450: Increase Base Damage by +40. | second half: with Armor Over 450 | X; X | text | AC-33 |
| 3 | Orokin Reach | +1 Range. | – | none on one target | – | needs none |
| 3 | Kinetic Harmony | +60% Heavy Attack Wind Up Speed. | – | ΣWU | rule | rule of 07 §5.3 |
| 3 | Resolute Force | +6s Combo Duration. | – | combo duration (flat) | rule | rule of 07 §6.4 |
| 4 | Mounting Avalanche | On Killing Enemy With 3+ Cold Stacks: +15 Initial Combo for 10s. Stacks up to 4x. | on kill of an enemy with 3 or more Cold stacks; 4 stacks; 10 s | IC +15 per stack | rule | **not covered anywhere** |
| 4 | Absolute Valor | Increase Base Critical Chance by +25%. | – | CC0+ | text | rule of 02 §4.2 |
| 4 | Red Right Hand | On First Attack With Primary Equipped: Increase Base Critical Damage Multiplier by +2x. | first attack of a quick melee | CDM0+ +2.0 | text | AC-33 |

#### 3.3.14 Skana

- **Variants (column order of all values):** Skana, Prisma Skana, Skana Prime. Source: `W:Skana_Incarnon_Genesis`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 180 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Skana 600 / 120; Prisma Skana 850 / 170; Skana Prime 1050 / 210. The form replaces neither; its bonuses apply to both.
- **Form:** Stuns enemies within 10 m on activation and after finishers.
- **Flat damage of Evolution II reaches:** A: every melee strike; no page says so.
- **Condition Overload type bonuses:** melee hits adding (default for unlisted melee attacks, assumed), flat excluded; no form projectile.
- **Bugs and notes:** "+100% damage is additive with other bonus damage sources like Pressure Point."
- **In our documents:** 07 §9.10, EC-07-17; AC-103; IGT-40

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Skana | Normal Attack | melee hit | IMP 18, PUN 18, SLA 84 | 120 | 5 % | 1.5x | 16 % | 0.833 | – | 1 | – |
| Prisma Skana | Normal Attack | melee hit | IMP 25.5, PUN 25.5, SLA 119 | 170 | 28 % | 2.2x | 16 % | 1 | – | 1 | – |
| Skana Prime | Normal Attack | melee hit | IMP 31.5, PUN 31.5, SLA 147 | 210 | 26 % | 2.6x | 26 % | 1 | – | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Guardian's Promise | Increase Base Damage by +100 / 100 / 10. With Overshields: +80% Heavy Attack Efficiency. | second half: with Overshields | X; ΣHAE | text | 07 EC-07-17 (flat: 01 §4.6) |
| 2 | Wartime Nerve | Increase Base Damage by +90 / 90 / 10. +9 Combo Count on undamaged enemies. | hit on an undamaged enemy | X; combo gain +9 | text | rule of 01 §4.6; AC-148 |
| 3 | Orokin Reach | +0.4 Range. | – | none on one target | – | needs none |
| 3 | Resolute Force | +6s Combo Duration. | – | combo duration (flat) | rule | rule of 07 §6.4 |
| 3 | Swift Break | +50% Heavy Attack Wind Up Speed. | – | ΣWU | rule | rule of 07 §5.3 |
| 4 | Survivor's Edge | Increase Base Critical Chance by +12 / 12 / 2%. Increase Base Status Chance by +10 / 10 / 4%. | – | CC0+; SC0+ | text | rule of 02 §4.2, 02 §4.6 |
| 4 | Elemental Excess | Increase Base Status Chance by +20 / 20 / 10%. | – | SC0+ | text | rule of 02 §4.6 |
| 4 | Absolute Valor | Increase Base Critical Chance by +25 / 25 / 4%. | – | CC0+ | text | rule of 02 §4.2 |

#### 3.3.15 Praedos

- **Variants (column order of all values):** Praedos. Source: `W:Praedos`.
- **Charge and end:** heavy attack at combo 5x or higher; lasts 90 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Praedos 800 / 400. The form replaces neither; its bonuses apply to both.
- **Form:** +3 range, +40 % attack speed.
- **Flat damage of Evolution II reaches:** No flat perk.
- **Condition Overload type bonuses:** melee hits adding (default for unlisted melee attacks, assumed), flat excluded; no form projectile.
- **Bugs and notes:** The Incarnon overview page says 6x combo and 180 s; the weapon page says 5x and 90 s (5x is also in W:Melee_Combo).
- **In our documents:** 07 §9.10; AC-103

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Praedos | Normal Attack | melee hit | IMP 20, PUN 20, SLA 160 | 200 | 20 % | 2x | 20 % | 1.17 | – | 1 | – |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Seismic Slam | +50% Slam Radius. | – | none on one target | – | needs none |
| 2 | Whirling Flurry | +20% Attack Speed. | – | ΣAS | rule | rule of 07 §5.2 |
| 2 | Drifting Grace | +20% Sprint Speed. +20% Slide. | – | none | – | needs none |
| 3 | Shockwave Synergy | For each enemy hit by Slam radius, gain 4 Combo Count. | per enemy hit by a slam radius | combo gain +4 | rule | AC-148 |
| 3 | Reaching Lunge | +1.5m Slide Attack Range. | – | none on one target | – | needs none |
| 3 | Adept Reflexes | +20 Initial Combo. | – | IC | rule | 07 §6.5 |
| 4 | Swift Transmute | Reach 3x Combo and Heavy Attack to activate Incarnon Form. | – | form entry at 3x combo | text | 07 §9.10 |
| 4 | Evolved Ascension | +30% Parkour Velocity. | – | none | – | needs none |
| 4 | Vaulting Leap | Increase Double Jump strength by +100%. | – | none | – | needs none |
| 5 | Transfigured Momentum | On Slide Kill: +50% Heavy Attack Efficiency for 30s. | on slide kill; 30 s | ΣHAE | rule | **not covered anywhere** |
| 5 | Kinetic Harmony | +100% Heavy Attack Wind Up Speed. | – | ΣWU | rule | rule of 07 §5.3 |
| 5 | Universal Readiness | Collecting ammo grants 5 Melee Combo counter. | ammo pickup | combo gain +5 | rule | **not covered anywhere** |

#### 3.3.16 Innodem

- **Variants (column order of all values):** Innodem. Source: `W:Innodem`.
- **Charge and end:** heavy attack at combo 5x or higher; lasts 90 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Innodem 720 / 720. The form replaces neither; its bonuses apply to both.
- **Form:** +3 range, +40 % attack speed; aim-glide attacks throw a 360 Radiation dagger (21 m, forced Impact, module falloff 100 % to 27.8 % from 12 to 20 m) that uses the combo multiplier; finishers add damage reduction.
- **Flat damage of Evolution II reaches:** No flat perk.
- **Condition Overload type bonuses:** melee hits adding (formula on the page); thrown dagger **adding at ratio 2.0** (measured: 360 base, +720; page: "sometimes doubled").
- **Bugs and notes:** The page gives a formula in which body part and stance do not multiply the CO bonus: "((Condition Overload bonus + Location multiplier * Stance multiplier * (1 + Pressure Point bonus)) * (1 + Elemental damage bonus)) * Base damage". CO on projectiles is "sometimes doubled".
- **In our documents:** 04 §2.14 row 156; AC-69, AC-103; IGT-01

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Innodem | Normal Attack | melee hit | IMP 36, PUN 144, SLA 180 | 360 | 22 % | 2x | 22 % | 0.75 | – | 1 | – |
| Innodem | **Dagger Projectile** | projectile | RAD 360 | 360 | 22 % | 2x | 22 % | 0.75 | – | 1 | forced Impact; falloff 100 % → 27.78 % (12–20 m) |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Orokin Reach | +0.5 Range. | – | none on one target | – | needs none |
| 2 | Bladed Harmony | +25% Attack Speed. | – | ΣAS | rule | rule of 07 §5.2 |
| 2 | Striking Swiftness | +30% Sprint Speed. | – | none | – | needs none |
| 3 | Hawk Momentum | Gain 5 Combo for every 10m of continuous slide. | 10 m of sliding | combo gain +5 | rule | **not covered anywhere** |
| 3 | Skyborne Hunter | Increase range of aerial melee attacks by +0.5m. | – | none on one target | – | needs none |
| 3 | Blade Twister | +60% Finisher Damage. | finishers | finisher damage bonus +0.60 | rule | 04 §7 |
| 4 | Incarnon Imago | Reach 3x Combo and Heavy Attack to activate Incarnon Form. | – | form entry at 3x combo | text | 07 §9.10 |
| 4 | Swooping Lunge | On Airborne Melee Kill: +50% Melee Damage for 10s. Stacks up to 3x. | on airborne melee kill; 3 stacks; 10 s | A +0.50 per stack | note | AC-33 |
| 4 | Protracted Execution | On Finisher: 20 Combo on Finisher. | on finisher | combo gain +20 | rule | **not covered anywhere** |
| 5 | Blood Anointed | On Finisher: +40% Heavy Attack Efficiency for 40s. | on finisher; 40 s | ΣHAE | rule | **not covered anywhere** |
| 5 | Stunning Brutality | On Finisher: Stun aware enemies in a 10m Radius. | on finisher | stun: no damage | – | needs none |
| 5 | Armed Inspiration | Collecting ammo grants 5 Melee Combo counter. | ammo pickup | combo gain +5 | rule | **not covered anywhere** |

#### 3.3.17 Ruvox

- **Variants (column order of all values):** Ruvox. Source: `W:Ruvox`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 90 s; cannot be refreshed or cancelled; lost on death.
- **Heavy and slide attack, base value in the module:** Ruvox 850 / 510. The form replaces neither; its bonuses apply to both.
- **Form:** +3 range, attack speed ×0.65 (multiplicative), all Impact becomes Puncture; heavy slams impale enemies within 8 m for 1.5 s + 1 s per combo tier.
- **Flat damage of Evolution II reaches:** No flat perk.
- **Condition Overload type bonuses:** melee hits adding (assumed; checklist empty); heavy slam: none (stated).
- **Bugs and notes:** "Condition Overload does not work on heavy slam." 45.0.3 stopped the recursion of Vulnerability Serum, 45.0.4 reverted that change; the page still describes recursion.
- **In our documents:** AC-34, AC-103, AC-104, AC-170

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Ruvox | Normal Attack | melee hit | IMP 170 | 170 | 26 % | 2.2x | 20 % | 1 | – | 1 | – |
| Ruvox | **Normal Attack in the form** † | melee hit | PUN 170 | 170 | 26 % | 2.2x | 20 % | 0.65 | – | 1 | all Impact converted; speed ×0.65 |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Orokin Reach | +1 Range. | – | none on one target | – | needs none |
| 2 | Lethal Impetus | On Kill: +15% Attack Speed for 15s. Stacks up to 3x. | on kill; 3 stacks; 15 s | ΣAS +0.15 per stack | rule | AC-33 |
| 2 | Gathering Momentum | Gain +5% Movement Speed per Melee Combo Multiplier. | – | movement: no damage | – | needs none |
| 3 | Shockwave Synergy | For each enemy hit by Slam radius, gain 4 Combo Count. | per enemy hit by a slam radius | combo gain +4 | rule | AC-148 |
| 3 | Seismic Slam | +60% Slam Radius. | – | none on one target | – | needs none |
| 3 | Adept Reflexes | +20 Initial Combo. | – | IC | rule | rule of 07 §6.5 |
| 4 | Swift Transmute | Reach 3x Combo and Heavy Attack to activate Incarnon Form. | – | form entry at 3x combo | text | 07 §9.10 |
| 4 | Ternary Vault | Gain +1 mid-air jumps. | – | none | – | needs none |
| 4 | Inspiring Execution | +30% Combo Count Chance on Finishers for 20s. | finishers; 20 s | p_acc (combo count chance) | rule | **not covered anywhere** |
| 5 | Brutal Efficiency | Gain +40% Heavy Attack Efficiency for 20s when impaling 5 or more enemies. | impaling 5 or more enemies; 20 s | ΣHAE | rule | **not covered anywhere** |
| 5 | Vulnerability Serum | Impaled enemies are +35% more vulnerable to Status Chance. | impaled target | status chance +0.35 on the target side, after every multiplier | note | AC-33 |
| 5 | Permanent Perforation | Enemies suffer 5 Puncture Status while impaled. | impaled target | 5 Puncture stacks on the target (03: flat crit chance) | rule | AC-170 |

#### 3.3.18 Thalys

- **Variants (column order of all values):** Thalys. Source: `W:Thalys`.
- **Charge and end:** heavy attack at combo 6x or higher; lasts 90 s; cannot be refreshed or cancelled; lost on death. A slam or heavy slam also activates it.
- **Heavy and slide attack, base value in the module:** Thalys 5400 / 600. The form replaces neither; its bonuses apply to both.
- **Form:** +3 range, +40 % attack speed; light attacks embed a shard for 15 s (one per enemy). Each new shard makes all shards in other enemies deal 75 % of base damage (157.5 Slash + 67.5 Puncture = 225) times the stance multiplier: base damage bonuses only, no CO, elements or faction, crit 0 % at 1x, status 0 %.
- **Flat damage of Evolution II reaches:** No flat perk.
- **Condition Overload type bonuses:** melee hits adding (assumed; checklist empty); shard trigger none; impale and detonation yes, stacking not stated.
- **Bugs and notes:** On one lone target the shards deal nothing; Chain Shatter detonations do (600 × combo multiplier per heavy attack).
- **In our documents:** AC-103, AC-170; R2-IN-04

| Weapon | Attack | Kind, trigger | Damage by type | Total | Crit chance | Crit mult. | Status | Fire rate / speed | Magazine | Multishot | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Thalys | Normal Attack | melee hit | PUN 90, SLA 210 | 300 | 30 % | 2.2x | 24 % | 0.917 | – | 1 | – |
| Thalys | **Shard trigger** † | on other embedded enemies | PUN 67.5, SLA 157.5 | 225 | 0 % | 1x | 0 % | per new shard | – | 1 | shard lasts 15 s; × stance multiplier |
| Thalys | **Shard impale (Explosive Growth)** † | on a fully grown shard | as shard × 2 | 450 | 0 % | 1x | 0 % | every 3rd stage | – | 1 | CO applies |
| Thalys | **Shard detonation (Chain Shatter)** † | on heavy attack | PUN 180, SLA 420 | 600 | 0 % | 1x | 24 % | per heavy | – | 1 | × combo multiplier on the host; radius about 1 m |

| Evo | Perk | Effect (values in the order of the variants above) | Condition; stacks; duration | Bucket | Basis | In our documents |
|---|---|---|---|---|---|---|
| 2 | Dreadful Reach | On Weapon Status Effect: +0.1 Range for 8 seconds. Stacks 20x. | on status proc; 20 stacks; 8 s | range: none on one target | – | needs none |
| 2 | Whirling Flurry | +20% Attack Speed. | – | ΣAS | rule | rule of 07 §5.2 |
| 2 | Raging Drift | +80% Attack Speed while sliding. +20% Slide. | while sliding | ΣAS +0.80 | rule | AC-170 |
| 3 | Nimble Scythe | For each enemy hit by Slide Attack, gain +5 Combo Count. | per enemy hit by a slide attack | combo gain +5 | rule | AC-148 |
| 3 | Echoes of Rage | +1 Combo Count on Shard Damage. | on shard damage | combo gain +1 | rule | **not covered anywhere** |
| 3 | Adept Reflexes | +20 Initial Combo. | – | IC | rule | rule of 07 §6.5 |
| 4 | Swift Transmute | Reach 3x Combo and Heavy Attack to activate Incarnon Form. | – | form entry at 3x combo | text | 07 §9.10 |
| 4 | Vaulting Leap | +100% Jump and Double Jump Height. | – | none | – | needs none |
| 4 | Devastating Mercy | Ground Finishers knock enemies down in 6m radius. | ground finishers | knockdown: no damage | – | needs none |
| 5 | Explosive Growth | Shards grow when a new shard is created, up to 3 times. Fully grown shards erupt out of the embedded enemy, dealing x2 damage and impaling them on the spot. | shard grown 3 times | impale hit at 2 × the shard damage (450 base); CO applies to it | note | **not covered anywhere** |
| 5 | Chain Shatter | Heavy attacks detonate shards. Shards caught within the blast radius will also detonate. | heavy attack or heavy slam on a target with a shard | new attack: 2 × base (420 Slash + 180 Puncture), × combo multiplier on the host; base, CO, physical and elemental bonuses, no faction; status 24 %, crit 0 % | note | AC-170 |
| 5 | Void Splinters | Shard duration is increased to 30s. Shards become weak spots that have +100% Critical Chance when damaged. Shard damage is reduced by -50%. | hits on the shard weak spot | ΣCC_rel +1.00 on those hits; shard damage ×0.5; shard duration 30 s | note | AC-33 |

## 4. Where the records stand in our documents

| Item | Covered by | State |
|---|---|---|
| Form as an attack, its magazine, switch, end | 06 §6.6; 09 §13; 07 §9.10 | covered; Phenmor spool-down AC-76, Vectis AC-85, Stug AC-88 |
| Gauge: hits to fill | AC-162 | formula off by one for Gorgon (R2-IN-11); perks that speed it up missing |
| Flat damage: value and formula | 01 §4.6 | covered; Lato evidence contradicts the text (R2-IN-05) |
| Flat damage: which attacks get it | AC-35 | each record now has a line with its evidence |
| CO behaviour per form | 04 §2.14, AC-61, AC-65, AC-66, AC-69 | 14 forms computed as adding on weak evidence; AC-69 already moves the two Ballisticas to multiplying (R2-IN-03) |
| Forms of the 14 + 4 melee lines | AC-103, AC-35, AC-93, AC-94 | named as a gap; values are now in 2.4 and 3.3; six page-only attacks have no data (R2-IN-04) |
| 456 perks | see the last column of each perk table | see below |

Of the 456 perks to choose from, 108 do not change damage on one target. The other 348: 160 follow a default rule the spec already has, 32 are named in the spec, 120 are in a register
cluster (AC-33, AC-34, AC-35, AC-148, AC-170), and **36 are named nowhere**, wholly or for their second half (R2-IN-08; 26 of them are melee perks, for which AC-103 asks for a table in general). For the bucket of these 348 perks, the effect text decides 167, a page note 78,
only our default rule 95, and for 8 no source or rule gives one.
- Verification: corrected (2026-12-28): recounted by script (108 / 160 / 32 / 120 / 36; bases 167 / 78 / 95 / 8). Every perk marked AC-33 is in the 84-row table of the weapon-bonuses audit; each uncovered name was searched in all of `docs/mechanics/` and the register.

### 4.1 Check of the data against numbers printed on the wiki

Module value plus the page's flat, compared with a total that a page prints for the same attack:

| Attack | Calculation | Page says | Agrees |
|---|---|---|---|
| Braton Prime form blast, Daring Reverie | 70 + 4 | 74 (CO catalogue) | yes |
| Burston Prime form blast | 13 + 42 | 55 (CO catalogue) | yes |
| Zylok form blast | Prime 700 + 30 = 730; plain 600 + 76 = 676 | 776 (CO catalogue, "Listed Values for Zylok Prime") | **no** (776 = Prime blast 700 + plain Zylok's flat 76) |
| Zylok Prime form | 500 + 30 | 530 (CO catalogue) | yes |
| Atomos form | 100 + 24 | 124 (CO catalogue) | yes |
| Bronco Prime form | 7 × (34 + 30) | 448 (CO catalogue) | yes |
| Cestra normal | 26 + 10 | 36 (CO catalogue) | yes |
| Cestra form | 50 + 10 | 60 (CO catalogue) | yes |
| Despair form, perk 2 | 60 + 60 | 120 (CO catalogue) | yes |
| Dual Toxocyst form, perk 1 | 75 + 60 | 135 (CO catalogue) | yes |
| Furis form | 100 + 28 | 128 (CO catalogue) | yes |
| Lex Prime form | 1200 + 20 | 1220 (CO catalogue) | yes |
| Vasto Prime form | 6 × (70 + 24) | 564 (CO catalogue) | yes |
| Ballistica Prime form | 830 + 3 | 833 (CO catalogue) | yes |
| Lato Vandal form, perk 1 | 2 × (76 + 22) = 196 | 174 (CO catalogue) | **no** (calculated 196, R2-IN-05) |
| Dex Sybaris form | 96 + 15 | 111 (Sybaris page) | yes |
| Sybaris Prime form | 110 + 15 | 125 (Sybaris page) | yes |
| Dex Sybaris form status, Elemental Dominance | 20 % + 2 × 15 % | 50 % (Sybaris page) | yes |
| Sybaris Prime form status, Survivor's Edge | 30 % + 10 % | 40 % (Sybaris page) | yes |
| Dual Ichor cloud | 350 + 90 | 440 (Genesis page) | yes |
| Stug form explosion | 200 + 175; 200 + 300 | 375; 500 (Genesis page) | yes |
| Destreza, Prime rapier | 4.5 × 158; 4.5 × 170 | 711; 765 (Genesis page) | yes |

20 of 22 agree. The Zylok blast row of the CO page fits neither variant: it mixes the Prime blast (700) with the flat of plain Zylok (76). It still shows that some flat is counted on the blast, but not how much.
- Verification: corrected (2026-12-28): all 22 sums recomputed, page totals re-read. The Zylok blast was counted as agreeing although the page labels the numbers as Zylok Prime's; that makes 20 of 22, not 21.

### 4.2 Where pages and module disagree

| Weapon | Page | Module | Which is better |
|---|---|---|---|
| Furis, Mk1-Furis form | falloff to 80 % at 16 m | to 52 % / 78.3 % | open (test R2-T7) |
| Lex form (base) | forced Impact, falloff 10 to 18 m, 28 m range, "for the form" | all three missing; present on Lex Prime | page (R2-IN-07) |
| Latron, Latron Wraith form | "guaranteed Impact proc" | missing; present on Latron Prime | page (R2-IN-07) |
| Zylok form blast | falloff to 60 % | to 40 % (Reduction 0.6) | open; no effect on one target |
| Burston form blast | falloff to 0 % | Burston none, Prime to 0 % | page; no effect on one target |
| Despair form blast | 150 damage, 4.9 m | 160, 4 m | open, 6 % |
| Gammacor form blast | 760 | 660 (Synoid 800) | module; the page's own patch list says "from 620 to 660 (Synoid from 760 to 800)" |
| Cestra form | status chance "increased" | 18 %, normal 20 % | module |
| Vectis form (base) | 150 / 25 / 150 | 5 / 5 / 5 | page (AC-85); the page does not name the variant |
| Obex, Prisma Obex | 90 s | 180 s | page (AC-103) |
| Gorgon gauge | 30 hits, 0.66 rounds per hit | 0.66 | gain is 2/3 (R2-IN-11) |
| Lato form punch-through | 0.8 m for all | 0.4 / 0.8 / 1.0 m | module; `W:Punch_Through` has the same three values |
| Vectis form blasts | embed radius about 0.5 m; head-shot blast falls off to 30 % | 0.15 m; no falloff | open; no effect on one target (added by verifier) |
| Felarx form | 0.5 m punch-through | none | page; no effect on one target (added by verifier) |
| Kunai Swift Conclusion | Genesis page +200 % below half health; the list on the CO page says "+100%" | – | Genesis page; the CO catalogue's own note also says +200 % (added by verifier) |
| Praedos | `W:Incarnon`: 6x and 180 s; `W:Praedos`: 5x and 90 s | no field | `W:Praedos`; `W:Melee_Combo` also says 5x |
- Verification: confirmed (2026-12-28): each row opened on the page and in the module; three rows added.

## 5. Findings

Severity as in the first round. Nine major, nine minor, none critical. "New" means neither the spec nor the register has it.

### R2-IN-01 Latron Prime's Incarnon form: extra multishot projectiles use the plain Latron's stats
- Severity: major. New.
- Spec location: 02 §4.1 (all pellets of a shot share one attack record); 04 §2.14 row 49
- Evidence (S): `W:Latron_Prime` §Bugs and `W:Latron_Incarnon_Genesis` §Bugs: "Extra projectiles generated by multishot will always use the stats of the Latron even when using the Prime variant", with a forum
  report as reference. No later patch note on either page mentions a fix. Module: Prime 50 + 140, crit 44 % at 3.4x, status 30 %; Latron 50 + 80, crit 32 % at 3.0x, status 24 %.
- Effect (calculated, Evolution II flat +6 on both attacks, no other mods, mean damage per shot): with total multishot 1.9 / 2.2 / 3.0 the spec gives 789 / 914 / 1,246, the page's rule 625 / 695 / 881. The spec is 26 / 31 / 41 % too high.
  If the extra projectiles also carry Latron's own flat (+48), the error is 5 to 8 %.
- Proposed correction: a per-weapon field "record used by multishot projectiles", the same mechanism AC-64 needs for Tenet Detron, with a bug switch that is on by default.
- Confidence: medium (one bug report, copied on two pages). Test R2-T1.
- Verification: confirmed (2026-12-28): quote, module values and all nine numbers recomputed. The bug note was added to the Genesis page on 2026-10-01 (wiki history: "Found bug on the latron prime incarnon"), so it is recent and after Update 44.

### R2-IN-02 The status bonus of a perk is one total that is divided by the pellets of the attack
- Severity: major. The register has it only as an unclustered note (NF-5) for three weapons; 02 EC-02-21 says the case "needs no rule".
- Spec location: 02 §4.6 (SC0+), §6 (the paragraph before EC-02-22)
- Evidence: every page that gives both a per-projectile and a form value fits `T = value × base pellets`, with T the same in both forms:

  | Weapon | Normal: pellets × value | Form (1 pellet) |
  |---|---|---|
  | Boar | 8 × 12 % = 96 %; 8 × 6 % = 48 % | 96 %; 48 % |
  | Strun | 12 × 11 % = 132 %; 12 × 4 % = 48 % | 132 %; 48 % |
  | Mk1-Strun | 10 × 11 % = 110 %; 10 × 2 % = 20 % | 110 %; 20 % |
  | Strun Wraith | 10 × 10 % = 100 %; 10 × 4.8 % = 48 % | 100 %; 48 % |
  | Strun Prime | 12 × 11.3 % = 135.6 %; 12 × 4 % = 48 % | 136 %; 48 % |
  | Ballistica Prime | 4 × 18 % = 72 %; 4 × 7 % = 28 % | 72 %; 28 % |

  The same division is stated for Kunai ("divided among the 2 projectiles in Incarnon mode, resulting in +6%"), Vasto ("divided by the innate multishot") and Felarx ("divided by the base multishot of 4").
- Effect: with Survivor's Edge, Vasto Prime's form has 6.67 % + 10 % / 6 = 8.3 % per pellet, not 16.7 %; Kunai's 22 %, not 28 %. The rule also predicts values for two lines whose pages say nothing:
  Lato's form (2 pellets) 12 / 16 / 20 % instead of 18 / 22 / 25 %, and Boltor's form (3 pellets, Elemental Balance) 16 / 17.3 / 26 % instead of 29.3 / 30.7 / 38 %.
- Proposed correction: `SC0+ per pellet = T / MS0(attack)`, T stored per weapon variant; the same for the ΣSC_abs perks of Felarx. Mark Lato and Boltor as assumed.
- Missed by the researcher (added by verifier): DE's note for Boar says the opposite in words: Elemental Balance "applies to each projectile instead of being divided by the Multishot count", "consistent with the Strun Incarnon"; before it, "12%
  Status Chance bonus would grant 7.5% - 9% per projectile". Spec 02 §4.6 quotes it. So for Boar and Strun the page values are already per projectile, and `T = value × pellets` fits them by construction; the 12 pairs do not
  show which rule the game uses for other weapons. The formula still gives the right number everywhere it was checked, because the old Boar value (12 % / 8 = 1.5 %) also was a division.
- Confidence: high for the listed weapons, low to medium for Lato and Boltor, where no page says anything. Test R2-T3.
- Verification: corrected (2026-12-28): all 12 pairs and the Vasto, Kunai, Lato and Boltor numbers recomputed; the three division quotes are on the pages. The patch note above was missing, and the confidence for Lato and Boltor is lowered.

### R2-IN-03 Fourteen Incarnon forms are computed as "adding" on weak evidence
- Severity: major. The register's AC-61 adds Latron Wraith, Mk1-Paris and Onos' normal attack; the fourteen below are new, except the two Ballisticas (AC-69).
- Spec location: 04 §2.5 (default D6), §2.14
- Evidence: the CO catalogue does not list these forms, and the Testing checklist names a shot type the form does not have: Gorgon, Gorgon Wraith, Prisma Gorgon, Strun, Strun Prime, Strun Wraith, Vectis, Vectis Prime,
  Gammacor, Synoid Gammacor, Lex ("Hitscan", form is a projectile), Torid ("Projectile/AoE", form is a beam), Ballistica and Rakta Ballistica (no Incarnon remark; the Prime form multiplies). `W:Condition_Overload_(Mechanic)`
  itself says "Projectile-based attacks tend to have CO-bonuses apply to them multiplicatively". On the other side (added by verifier): the checklist says it was made "assuming Incarnon Form is unlocked", the CO page tells
  readers to assume "Additive" for anything unlisted, and the three forms with the same mismatch that do have numbers (Atomos, Cestra, Lex Prime) add. Of 19 projectile forms with numbers or a clear statement, 14 multiply and 5 add.
- Effect: Serration (+165 %) with Galvanized Aptitude at 2 stacks and 2 statuses: 4.25 × base if adding, 6.89 × base if multiplying (×1.62). Hornet Strike (+220 %) with Galvanized Shot at 3 stacks: 5.6 against 10.88 (×1.94).
- Proposed correction: give these rows the evidence level "unknown", show it in the weapon's settings, and let the default for the rest be decided by the manager: a relative decides for six (Lex and Strun ×3 adding, the two
  Ballisticas multiplying, which AC-69 already asks for); for Gorgon ×3, Vectis ×2 and Gammacor ×2 the numbers favour multiplying (14 to 5, by line 8 to 5) while the wiki's own default is adding. Torid's beam: no pattern applies, because both other Torid attacks multiply but every tested hitscan form adds.
- Confidence: high that no page gives a number or a clear statement for these forms. Test R2-T2.
- Verification: corrected (2026-12-28): title and evidence. "Without any evidence" was too strong; the factors ×1.62 and ×1.94 and the 14 to 5 count are right. The mod values (+40 % per status and stack, 2 and 3 stacks) are in the mod module.

### R2-IN-04 Six damage sources of melee forms exist only on the pages
- Severity: major. AC-103 names the gap; 07 §9.7 (table 9-C) says Destreza uses "their data attacks", which it does not have; Dual Ichor, Furax, Obex and Thalys are not in that table at all.
- Spec location: 07 §9.7, §9.10; 06 has no rule for fields left by melee
- Evidence (S): not in `Module:Weapons/data/melee`: Destreza's rapiers, Dual Ichor's cloud, Furax' heat field, Obex' finisher radial, Thalys' shard damage and Thalys' detonation (with the impale of Explosive Growth as a seventh, perk-only
  one). Values are in the records 3.3, marked †.
- On one target: Destreza (5 rapiers per heavy, 3,555 / 3,825 base damage in total), Furax and Thalys with Chain Shatter count. Dual Ichor's cloud needs a kill, Obex' radial repeats the finisher on others, and Thalys' normal shards never hit
  the main target.
- Proposed correction: hand-written attack records with the values of 3.3, and the buckets that reach them: rapiers all but heavy-only bonuses and combo; cloud and field melee, elemental and faction bonuses, no CO, fixed 0 % crit
  and 50 % status; shards base damage bonuses only.
- Confidence: high for the values; medium for how Destreza's +100 % acts (the page says the bonuses of the form apply).
- Verification: corrected (2026-12-28): the six sources are absent from the module and all values are on the pages; only the sentence about table 9-C was wrong. For the cloud the page does say that the form's +100 % applies (see R2-T6).

### R2-IN-05 The Lato Vandal number contradicts the "flat is per pellet" rule it is cited for
- Severity: major. New.
- Spec location: 01 §4.6, second bullet ("Lato Vandal Incarnon (76 × 2 = 152) reads 174")
- Evidence (T): 174 − 152 = 22, and Haven Foray gives Lato Vandal +22. Per pellet the shot would be 2 × (76 + 22) = 196. The two other numbers cited there are per pellet: Bronco Prime 448 = 7 × 64, Vasto Prime 564 = 6 × 94.
- So either the flat reaches Lato's form once per shot (11 per pellet), or the catalogue entry is a slip. For plain Lato the difference is 208 against 168 per shot (+24 %), and 288 against 208 with overshields (+38 %).
- Proposed correction: remove the Lato Vandal number from the evidence of the rule, keep per pellet as the default for Lato, mark it as contradicted.
- Confidence: high for the arithmetic; the cause is unknown. Test R2-T4.
- Verification: confirmed (2026-12-28): catalogue row, module value (76 × 2) and perk value (+22 on Evolution II perk 1) read; 104 / 84 per pellet of plain Lato, 208 / 168 and 288 / 208 per shot recomputed. The Lato Genesis page, unlike those of Soma, Strun and Vasto, does not say "per pellet".

### R2-IN-06 Double Tap does not raise the direct hit of Latron's Incarnon form
- Severity: major for one augment. New.
- Spec location: 04 §3.2 and §5.3 (Double Tap: "on every pellet of a shot")
- Evidence (S): `W:Double_Tap` §Bugs, "Latron Incarnon Genesis bugs: Only the AoE benefits, not the direct damage."; §Notes: ricochets add stacks, and a projectile that hits a wall first counts as a miss.
- Effect at full stacks (×5), Latron Prime with +6: page 56 + 5 × 146 = 786, spec 1,010 (28 % too high).
- Proposed correction: attack filter on the factor: radial only for "Incarnon Form" of the Latron line.
- Confidence: medium (one page). Test R2-T5.
- Verification: confirmed as a statement, confidence lowered to low (2026-12-28): the quote is there and 786 / 1,010 is right, but the bug note already stood on the page in its revision of 2023-09-12, and the Genesis page says without limits "Double Tap affects Incarnon Form". The two pages conflict; R2-T5 decides.

### R2-IN-07 The module lacks the forced Impact proc of the Lex, Latron and Latron Wraith forms
- Severity: major. New.
- Spec location: 02 §4.7.2 (forced procs from `ForcedProcs`); data pipeline checks
- Evidence: `W:Lex_Incarnon_Genesis` "guarantees Impact procs"; `W:Latron_Incarnon_Genesis` "Collision deals Impact damage and have a guaranteed Impact proc", both for all variants. `ForcedProcs = Impact` is present only on Lex Prime and Latron Prime.
- Effect: one more status type on the target from the first hit. On Latron's multiplying form with Aptitude at 2 stacks that raises the damage factor from 1.8 to 2.6 when it is the second status (+44 %).
- Proposed correction: override the three records; add a pipeline check that variants of one line have the same forced procs on the form.
- Confidence: high for the page text; medium that the module is the wrong side.
- Verification: confirmed (2026-12-28): both quotes stand in the notes for all variants; `ForcedProcs` is present on the Prime records only; 2.6 / 1.8 = 1.44.

### R2-IN-08 Thirty-six perks that matter are named in no document, and the rest is now complete
- Severity: major. Extends AC-33, AC-103 and AC-170.
- Spec location: 04 §5.12, §5.13; 07 §6; 09 §13
- Evidence: section 3 holds all 456 perks. The 36 whose effect (or second half) no document names:
  - heavy attack efficiency: Ack & Brunt Templar's Wrath (+70 %, armor over 450), Anku Guardian's Promise (+80 %, overshields), Praedos Transfigured Momentum (+50 %, 30 s), Innodem Blood Anointed (+40 %, 40 s), Ruvox Brutal Efficiency (+40 %, 20 s),
    and Overhand on Bo, Furax (20 %) and Destreza (30 %), which *sets the base* value;
  - combo: Swordsman's Flourish on Bo, Furax and Hate, Bo Stalwart Oak, Ack & Brunt Shieldmaiden's Rush, Ruvox Inspiring Execution, Dual Ichor and Praedos Universal Readiness, Innodem Armed Inspiration, Hawk Momentum and Protracted Execution, Thalys Echoes of Rage;
  - initial combo: Ceramic Dagger Gun and Blade (+1 per primary kill, 100 stacks), Hate Stalker's Legacy (+30), Sibear Mounting Avalanche (+15, 4 stacks);
  - heavy wind-up: Destreza Weighted Impetus (+100 %, 8 s);
  - instant reload or refund by chance, for which 06 has no rule: Furis and Phenmor Executioner's Fortune, Lato Exact Penance, Strun Galvanic Reload;
  - gauge gain ×1.5: Felarx Incarnon Catalyst; Phenmor, Laetum and Onos Incarnon Efficiency;
  - other: Miter Sawblade Storm (1,400 Blast per bounce, a new attack), Torid Renewed Horror (cloud lasts twice as long once), Okina Alchemy of War (status duration +25 %), Thalys Explosive Growth.
- Proposed correction: use the perk tables of section 3 as the source for curation tasks T26 to T28 instead of the 84-row table of the first round; key by weapon line, evolution and perk name.
- Confidence: high.
- Verification: corrected (2026-12-28): 36, not 37. The broken Dual Toxocyst perk is in the notes of the 84-row table that AC-33 promotes. AC-103 asks for "a perk table for the 14 Genesis and 4 native weapons" without naming perks, so the 26 melee perks are a known gap whose content is new.

### R2-IN-09 Boar's form fires up to three beams; nobody says how many hit one enemy
- Severity: major (a factor of up to 3), but only a gap.
- Spec location: 02 §4.1 (beams, E-2.3); 06 §7.1
- Evidence (S): `W:Boar_Incarnon_Genesis`: "can fire up to 3 beams that automatically target enemies within 10° of the reticle". The module has one beam with multishot 1. If all three lock a lone target, its tick is 60, not 20 (Boar Prime 90, not 30).
- Proposed correction: open question; default 1, marked assumed. Confidence: low on the answer. Test R2-T8.
- Verification: confirmed (2026-12-28): quote and module value read; no page says how many beams hit a lone target.

### R2-IN-10 Values that differ between page and module
- Severity: minor. Section 4.2 lists them. On one target at distance 0 only two matter: Despair's blast (150 or 160) and Furis' falloff beyond 10 m (at 16 m 80 % or 52 %).
- Proposed correction: add the table to the pipeline's list of known conflicts; keep the module value unless the table says otherwise. Test R2-T7.
- Verification: confirmed (2026-12-28), see 4.2.

### R2-IN-11 The gauge formula of AC-162 is off by one for Gorgon, and ignores the perks that speed it up
- Severity: minor.
- Evidence: `ceil(20 / 0.66)` = 31; the page says 30. The gain is 2/3, stored rounded. With 2/3 the formula reproduces the page's number for all 35 gun lines. "Headshots Build +50% more Incarnon Transmutation charge" exists on four native weapons: hits to
  fill 30 → 20 (Felarx), 12 → 8 (Phenmor, Laetum, Onos), as the pages say.
- Proposed correction: store 2/3 for the three Gorgons; hits = ceil(rounds / (gain × 1.5)) with the perk. Confidence: high.
- Verification: confirmed (2026-12-28): recomputed for all gun variants; ceil(20 / 0.66) = 31, page 30; every other line agrees with its page.

### R2-IN-12 Two of the "Ready Retaliation" perks do not work
- Severity: minor (reload only).
- Evidence (S): Dual Toxocyst: "Currently does not work" (in the first round's note); Miter: "The Incarnon Evolution III perk Ready Retaliation does not work, granting no reload speed" (`W:Miter`), while weapon-bonuses §3.2 lists Miter with +1.00.
  Lex' Executioner's Dawn is a third dead perk (already noted).
- Proposed correction: value 0 for both, with a bug switch. Confidence: medium. Test R2-T9.
- Verification: confirmed (2026-12-28): both quotes read.

### R2-IN-13 Stug loses its charged alternate fire when the adapter is installed
- Severity: minor. Spec location: 09 §13; AC-88 asks to add the charged alt-fire by hand.
- Evidence (S): `W:Stug`: "The alternate fire becomes unavailable while the Incarnon Adapter is installed in the weapon." Proposed correction: a rule `genesis_installed → no alternate fire` for Stug. Confidence: high.
- Verification: confirmed (2026-12-28): quote read.

### R2-IN-14 Bo's combo perks give nothing
- Severity: minor. Evidence (S): Genesis page: "Combo count is unaffected by the evolution's +100% Combo Count Chance" (Swordsman's Flourish); `W:Bo_Prime`: "does not grant additional combo chance with either perk on Evolution II". The pages disagree on
  Stalwart Oak. Proposed correction: 0 for Swordsman's Flourish; Stalwart Oak needs blocking and is outside our schedules anyway. Confidence: medium. Test R2-T10.
- Verification: confirmed (2026-12-28): both quotes read.

### R2-IN-15 Flashing Bleed rolls once per hit and never together with another Slash proc
- Severity: minor. Spec location: 02 §4.7.3 (proc-triggered procs). The first round lists the chance only.
- Evidence (S): `W:Magistar_Incarnon_Genesis` §Tips: it can proc "only if there is no other Slash proc on the hit", "More than one Impact proc will only roll the chance once". Proposed correction: chance × P(at least one Impact proc and no Slash proc on the hit). The page
  is about Magistar; Bo and Furax are assumed the same. Confidence: medium.
- Verification: confirmed (2026-12-28): page wording read ("More than one Impact proc will only roll the chance once"); Bo and Furax pages are silent.

### R2-IN-16 Perk texts without the word "Base"
- Severity: minor. Spec location: 02 §4.2 and §4.6 default rules ("+X % Critical Chance" is a mod-type bonus, "Increase Base ..." is a base bonus).
- Evidence: Despair (Evolution II and two perks of IV), Kunai Swift Conclusion and Sybaris Survivor's Edge read "Increase Critical Chance by +X" or "Increase Damage by +X". They are base bonuses: the Sybaris page counts Sybaris Prime's form at
  "40% Status Chance" = 30 % + 10 %, and the CO catalogue counts Despair at 120 = 60 + 60.
- Proposed correction: in an evolution table "Increase ... by +X" is always a base bonus; only the native weapons' "+X %" (no "Increase") is added after mods. Confidence: high.
- Verification: confirmed (2026-12-28): perk texts and both totals read.

### R2-IN-17 The melee forms' other bonuses
- Severity: minor. Completes AC-103: Bo +4 range and +50 % heavy efficiency; Magistar +30 initial combo and +50 % wind-up speed; Sibear +50 % wind-up speed; Nami Solo +3 range; Anku +3 range and forced Slash for 6 s after a slide hit; Furax +90 % efficiency
  on heavy slams (already in 07). 07 §9.10 lists only +100 % damage and speed for Genesis weapons. Anku's forced Slash on every hit is the one that matters most for damage. Confidence: high.
- Verification: confirmed (2026-12-28): all 14 form descriptions read; 07 §9.10 lists only damage and speed for Genesis weapons.

### R2-IN-18 Ballistica Prime's 833 is 830 plus its flat, a second proof that multiplying includes the flat
- Severity: minor. Spec location: 04 §2.4 (the rule rests on Kunai alone), §2.14 row 99.
- Evidence (T): module 830, Evolution II +3, catalogue "833 | 833 | 100%": the measured bonus at +100 % is 833, so the flat was multiplied. Proposed correction: add the flag `flat_included` to row 99 and cite it beside Kunai. Confidence: high.
- Verification: confirmed (2026-12-28): module 830, perk +3, catalogue 833 / 833; row 99 of 04 §2.14 has no flag.

## 6. Worked check: one hit before and after the form change

Calculated with python3 from the module values in section 3, no mods, no status. Each damage type is rounded to 1/32 of the modified base damage (`W:Damage/Calculation` §Quantization); the crit multiplier is rounded to 32/4095 steps (`W:Critical_Hit`). The flat is
split over the types in proportion.

### 6.1 Rifle: Braton Prime, with Daring Reverie (+4, no channelled ability), Critical Parallel (+18 % crit chance, +0.2x)

| | Normal attack | Form: bullet | Form: blast |
|---|---|---|---|
| Base + flat | 35 + 4 = 39 | 70 + 4 = 74 | 70 + 4 = 74 |
| After rounding | IMP 2.44, PUN 13.41, SLA 23.16 = 39.00 | IMP 30.06, PUN 2.31, SLA 41.63 = 74.00 | HEA 74.00 |
| Crit chance, multiplier | 12 + 18 = 30 %, 2.204x | 30 + 18 = 48 %, 3.204x | 48 %, 3.204x |
| Non-crit / crit hit | 39 / 85.9 | 74 / 237.1 | 74 / 237.1 |
| Mean | 53.08 | 152.28 | 152.28 |

One shot on one enemy: 53.1 before, 304.6 after (×5.74). Without any perk 39.2 and 224.0 (×5.71). **Wiki:** the CO catalogue prints 74 for the blast with "inactive Daring Reverie". Agrees.

### 6.2 Secondary: Vasto Prime, with Lone Gun (+24, a primary equipped) and Commodore's Fortune (+18 % crit chance)

| | Normal attack | Form, per pellet | Form, per bullet of the burst (6 pellets) |
|---|---|---|---|
| Base + flat | 110 + 24 = 134 | 70 + 24 = 94 | 564 |
| After rounding | IMP 20.94, PUN 20.94, SLA 92.13 | IMP 14.69, PUN 14.69, SLA 64.63 | |
| Crit chance, multiplier | 22 + 18 = 40 %, 2.399x | 30 + 18 = 48 %, 3.204x | |
| Non-crit / crit hit | 134 / 321.5 | 94 / 301.2 | |
| Mean | 208.99 | 193.44 | 1,160.6 |

×5.55 per bullet at point-blank range (the form falls off to 1.4 % between 16 and 32 m by the module). **Wiki:** "420 or 564 (with Evolution II Perk 2)". Both agree (6 × 70 and 6 × 94); had the flat been added once per bullet, the page would read 444.

### 6.3 Melee: Dual Ichor, with Ronin's Rush (+90)

| | Normal hit | Hit in the form |
|---|---|---|
| Base + flat | 122 + 90 = 212 | 212 |
| Damage bonus (A) | 1 | 1 + 1.00 = 2 |
| After rounding | IMP 33.13, PUN 19.88, SLA 79.5, TOX 79.5 = 212.00 | 424.00 |
| Crit 25 %, 3.001x: mean | 318.0 | 636.1 |

×2.00 without mods. With Primed Pressure Point (+165 %) the form is worth only (1 + 1.65 + 1) / (1 + 1.65) = ×1.38, because the +100 % is added to it. **Wiki:** no page prints a strike in the form; for the cloud it prints "350 Toxin damage (increased to 440 by EVO2)", which is
350 + 90. The page also says the cloud is raised by "Incarnon form's innate +100% Melee Damage", so a cloud should show 880 in the form if 440 is the value before that bonus; it does not say which of the two 440 is (test R2-T6).

### 6.4 How much the perks matter

The flat can be most of the form's damage. Burston's form deals 3 per hit without Evolution II and 45 with it; Boltor 4 and 22 per pellet; Burston Prime 13 and 55. Leaving the perk out would make these results wrong by a factor of 15, 5.5 and 4.2.
Because adding CO skips the flat, the same perks shrink the value of Galvanized Aptitude: on Burston's form at +165 % Serration and C = 1.6 it adds 4.8 to 119, while on Braton Prime's form it adds 112 to 196.
- Verification: confirmed (2026-12-28), sections 6.1 to 6.4: every number recomputed with my own script from the module (53.08, 304.6, ×5.74; 208.99, 1,160.6, ×5.55; 318.0, 636.1, ×1.38; 4.8 to 119, 112 to 196). The page totals 74, 420, 564 and 440 are on the pages.

## 7. In-game tests

Existing tests that also settle points of these records: IGT-01 (body part and CO; Innodem's formula), IGT-02 (a projectile without evidence), IGT-40 (stance and the melee flat), IGT-41 (spectral daggers), IGT-44 (Obex, Destreza), IGT-55 (heavy-only bonuses on the rapiers), IGT-58 (Zylok blast),
IGT-59 (Ballistica form), IGT-66 (bouncing shots), IGT-68 (Onos), IGT-69 (Phenmor), IGT-79 (Cestra), IGT-82 (Dual Toxocyst Neurotoxin). New ones:

General setup unless stated: Simulacrum, unarmored target without weakness to the types used, body shots, compare non-crit numbers. The predictions include the rounding of damage types to 1/32 (`W:Damage/Calculation` §Quantization).

### R2-T1 Do Latron Prime's extra projectiles use the plain Latron's stats? (R2-IN-01)
Latron Prime in the form, an Evolution II perk (+6), Split Chamber, no damage mods. Write down the explosion numbers of many shots.
- Bug present: explosions of 146 and also 86 (or 128, if the extra one carries Latron's +48); crits of the small ones are about 3.0×, of the large ones 3.4×.
- Fixed: only 146.
- Verification: confirmed (2026-12-28): 140 + 6, 80 + 6, 80 + 48 recomputed. The direct hit cannot tell the variants apart (50 on all) unless it shows 98 = 50 + 48.

### R2-T2 Does the CO bonus multiply on the untested forms? (R2-IN-03)
**Count the statuses first** (added by verifier): the predictions hold for exactly two distinct statuses on the target when the shot lands, and most of these forms add their own. Apply two statuses with another weapon, choose them from the
list, and read the first shot only: Gorgon Heat (forced by the blast) and Impact, Strun Impact and Blast, Vectis Cold (forced) and any other, Torid Toxin and any other, Gammacor Impact and Cold (both forced), Lex Impact and Radiation,
Phenmor Radiation and Slash, Laetum Impact and Radiation. With three statuses the numbers are 5.05 × or 9.01 × the base for primaries, 6.8 × or 14.72 × for secondaries.

Two statuses kept on the target, full Galvanized stacks, no Evolution II flat (or a perk whose flat you subtract), read the direct hit. Primaries: Serration (or Primed Point Blank) +165 %, two stacks (C = 1.6). Secondaries: Hornet Strike +220 %, three stacks (C = 2.4). One mode per line is enough to settle a family.

| Form | Direct hit base | If adding | If multiplying |
|---|---|---|---|
| Gorgon | 100 (shows 97: 20 / 60 / 20 rounds to 6 + 19 + 6 parts of 32) | 412 | 667 |
| Strun | 100 | 425 | 689 |
| Vectis Prime (below the first combo step) | 150 | 638 | 1,034 |
| Torid beam, fully ramped | 51 | 217 | 351 |
| Gammacor | 80 | 448 | 870 |
| Lex | 1,000 | 5,600 | 10,880 |
| Control, projectile the wiki says adds: Phenmor | 140 | 595 | 965 |
| Control, projectile the wiki measured as adding: Laetum | 100 | 560 | 1,088 |
| Normal attack of Dera | 30 | 128 | 207 |

If the two controls multiply, the wiki's "adding" entries for projectiles are out of date, and Atomos, Cestra, Despair, Lex Prime and Boltor have to be measured as well before the owner's rule can be called free of exceptions. If the controls add, the
wiki's entries stand and the unsettled forms are read one by one.
- Verification: corrected (2026-12-28): all 18 predictions recomputed. Gorgon was 3 % too high (425 / 689) because the rounding was left out; the other bases round without loss. The number of statuses and the conclusion from the controls were corrected.

### R2-T3 Is the status perk divided by the form's pellets on Lato and Boltor? (R2-IN-02)
Read the arsenal's form status chance and count procs over 200 hits.
- Boltor, Elemental Balance: 16 % per pellet if divided, 29.3 % if not: 32 or 59 procs in 200 pellet hits, a clear difference. Lato, Survivor's Edge: 12 % or 18 %: 24 or 36 in 200, which chance can blur; take 500 pellet hits (60 or 90).
- Verification: corrected (2026-12-28): percentages right (6 + 12 / 2; 9.33 + 20 / 3); sample size added.

### R2-T4 Does Lato's flat count once per pellet? (R2-IN-05)
Lato Vandal form, Haven Foray, no overshields, no mods. One pellet on the body: 98 (per pellet) or 87 (once per shot). Plain Lato: 104 or 84.
- Verification: confirmed (2026-12-28): 76 + 22, 76 + 11, 64 + 40, 64 + 20; no rounding loss.

### R2-T5 Does Double Tap raise the direct hit of the form? (R2-IN-06)
Latron Prime form, +6 perk, 20 stacks. Direct hit 56 (page) or 280 (spec); explosion 730 in both cases.
- Verification: confirmed (2026-12-28): 50 + 6, × 5 = 280; (140 + 6) × 5 = 730.

### R2-T6 Does the form's +100 % reach Dual Ichor's cloud a second time?
In the form, an Evolution II perk, no mods, status-immune or fresh target inside a cloud. 440 (the page's figure is final) or 880 (it is a base value).
- Verification: confirmed, expectation added (2026-12-28): the page wording points to 880 (the flat adds 90, not 180, so 440 looks like the value before the +100 %, and the page says that bonus applies).

### R2-T7 Which falloff does Furis' form have? (R2-IN-10)
Furis form (100), no flat perk, target at 16 m: 80 (page) or 52 (module).
- Verification: confirmed (2026-12-28): module reduction 0.48 between 10 and 16 m, page "100% to 80%".

### R2-T8 How many of Boar's beams hit one enemy? (R2-IN-09)
Boar form, no perks or mods, lone target, fully ramped. One number of 20 per tick; three numbers of 20, or 60, if all three beams lock on.
- Verification: confirmed (2026-12-28).

### R2-T9 Does Miter's Ready Retaliation work? (R2-IN-12)
Empty the magazine, time two reloads in a row: 2.0 s (does not work) or 1.0 s.
- Verification: confirmed (2026-12-28): module reload 2.0 s, halved by +100 %.

### R2-T10 Does either Evolution II perk of Bo raise combo gain? (R2-IN-14)
Melee held, 20 single hits of 100 % strikes: 20 points (no effect) or 40 (Swordsman's Flourish works). Repeat with Stalwart Oak while blocking, armor over 450 (80 points if its +300 % works).
- Verification: confirmed, one prediction added (2026-12-28).

### R2-T11 Does the flat reach the blast of a projectile form?
Miter form, Swift Sawblades (+77), no channelled ability: explosion 157 (reaches it) or 80 (does not); direct hit 133 (137 before rounding). Strun form with +54: 224 or 170.
- Verification: corrected (2026-12-28): Miter's direct hit (12 / 6 / 42) rounds to 31 of 32 parts, so 137 shows as 133; 157, 80, 224 and 170 are right.

### R2-T12 Is the forced Impact proc of plain Lex and Latron real? (R2-IN-07)
Lex and Latron form at the base status chance of 22 % / 24 %: the Impact icon must appear on every direct hit (page), or by chance only (module): Latron about 24 % of hits (pure Impact), Lex about 7 % (22 % × 300 / 1,000).
- Verification: corrected (2026-12-28): "about a quarter" was wrong for Lex, whose direct hit is only 30 % Impact.

## Open points

1. For 22 of the 45 lines with such a perk, the reach of the Evolution II flat, or part of it, is assumed (marked A), mostly because no page names the form's blast. The three blasts that were measured (Braton, Burston, Zylok) and the one described (Vectis) all get it. R2-T11 tests two more.
2. The buckets of Cestra's Steadfast Grit, Dual Toxocyst's Neurotoxin, Furis' Stormburst and Torid's Final Fusillade are stated by no source. The first two have tests (IGT-79, IGT-82).
3. The ramp of Cestra's crit bonus (how many shots to +200 %) is on no page.
4. Destreza: a page note and a patch note contradict each other on the Evolution II flat (IGT-44). The rapier base of 711 / 765 already is 4.5 × the weapon's base, so the answer also changes the rapiers.
5. Thalys: whether the CO bonus on impale and detonation adds or multiplies, and the detonation's falloff ("?%" on the page), are unknown.
6. Plain Vectis' form values are a placeholder in the module; the page's 150 / 25 / 150 equal the Prime's module values.
7. The CO checklist was edited last on 2026-12-27 and gives no tester, date or game version per entry, so an old "Additive" could predate a change. The controls in R2-T2 are there for that reason.
8. Ack & Brunt's axe: the Genesis page says the CO bonus multiplies, the checklist says "No Effect". Neither gives a number.
9. I did not check the effect of augments and weapon-specific mods on the forms, apart from Double Tap and Hata-Satya, nor how the forms behave in Conclave.

## Refuted during verification

1. "14 forms are computed as adding with no evidence" (2.2, 2.3, R2-IN-03). There is weak evidence for adding: the checklist's heading "assuming Incarnon Form is unlocked", the CO page's rule for unlisted attacks, and three comparable forms with numbers. The forms are unsettled, not without evidence.
2. "The hitscan half of the owner's rule holds without exception in the data" (2.3). Onos' charged shot is hitscan in the module and falls under the checklist's "Multiplicative" for "Projectile/AoE/Hitscan". Nobody published a number.
3. "For the other blasts no page says anything" (2.2). The CO page and `W:Damage/Calculation` both state the general rule that explosions take no CO bonus.
4. "21 of 22 totals agree" (4.1). The Zylok blast row fits neither variant: 20 of 22.
5. The Vectis rows of 2.2 (×0.03 and ×0.56) left out the orb ticks and used the placeholder data.
6. "If the two controls multiply ... the owner's rule holds without exceptions" (R2-T2). Five more lines have an adding entry and would need a measurement.

## Verification

One verifier pass, 2026-12-28. Nothing was tested in the game.

**Rebuilt by script** (my own Lua and wiki-table parsers, not the researcher's):

| What | Rows | Differed |
|---|---|---|
| Attack tables of section 3 against `Module:Weapons/data` | 221, plus 9 page-only rows by hand | 0 |
| Perk tables of section 3: name, evolution, text, values per variant | 456 | 0 |
| Gauge numbers and form durations | 35 gun lines | 0 (Phenmor: spool-down note added) |
| Table 2.2: damage ratio and flat share | 69 | 2 (Vectis, Vectis Prime) |
| Table 2.4 and heavy / slide values | 28 | 0 |
| Table 4.1 | 22 | 1 (Zylok blast) |
| Counts of section 4 and coverage of the perks | 456 | 1 (Dual Toxocyst Ready Retaliation) |
| Quotes of 12 characters or more outside the perk tables | 93 found; 78 from the wiki, 15 from our documents or fragments | 0 missing |

**By hand:** CO behaviour and evidence of 69 gun forms (18 evidence cells reworded, no verdict turned from adding to multiplying or back), page notes against condition and bucket of all 456 perks (0 wrong buckets), 18 findings, 12 tests, the worked checks, the conflicts of 4.2.

**Headline conclusions:**

- 53 lines, 97 variants, complete.
  - Verification: confirmed (2026-12-28).
- Perks can be most of the damage (Burston 3 / 45, Boltor 4 / 22, Burston Prime 13 / 55).
  - Verification: confirmed (2026-12-28).
- CO on projectile forms: 14 multiply, 5 add, among those with numbers or a clear statement.
  - Verification: corrected (2026-12-28): the count is right; with the checklist verdicts it is 15 to 10 variants and 9 to 8 lines. Hitscan: 29 add (6 with numbers); Onos' charged shot is open.
- 14 forms adding without evidence.
  - Verification: corrected (2026-12-28): weak evidence, unsettled; relatives decide provisionally for six, eight are open.
- Latron Prime's extra projectiles use Latron stats; the spec is 26 to 41 % too high.
  - Verification: confirmed (2026-12-28): one player report on the wiki, added on 2026-10-01; not tested by us.
- Status bonus of a perk is one total divided by the pellets.
  - Verification: corrected (2026-12-28): right for the listed weapons; a patch note that words it differently was missing; low to medium confidence for Lato and Boltor.
- 348 perks matter, 37 uncovered, 8 without a bucket.
  - Verification: corrected (2026-12-28): 36 uncovered.
- Worked checks, 21 of 22 totals.
  - Verification: corrected (2026-12-28): worked checks right, 20 of 22 totals.

**The owner's claims:**

- "Incarnons ... are a direct factor in the DPS calculations": supported.
  - Verification: confirmed (2026-12-28).
- CO applies to "pretty much every gun that is a projectile and not hitscan": the wiki partly agrees (multiplying on 14 of 19 measured or stated projectile variants, adding on all 29 hitscan ones), and disagrees for Atomos, Cestra, Despair, Laetum and Lex Prime (numbers) and for Boltor and Phenmor (checklist). Test R2-T2 settles it.
  - Verification: corrected (2026-12-28).
- "Not affecting explosive damage": supported as the wiki's general rule, also on the page the owner named; the published exceptions are the hitscan forms of Braton, Burston and Zylok, on the directly hit enemy only.
  - Verification: corrected (2026-12-28): the researcher called it unsettled.
- "Entire tables of the guns": supported; the tables exist, but the checklist gives one verdict per weapon and often not the form's shot type.
  - Verification: confirmed (2026-12-28), with the checklist's heading now taken into account.
- `W:Damage/Calculation` as a source: used for the rounding, the magazine rule and now the explosion rule.
  - Verification: corrected (2026-12-28): the sentence about CO and AoE had been missed.

**Not checked:** the researcher's count of 176 hand entries and how the tables were generated; why the Lato Vandal entry reads 174; whether page-only values (rapiers, cloud, field, shards) are right in the game; the forum report behind the Latron bug was not opened; augments and rivens.
