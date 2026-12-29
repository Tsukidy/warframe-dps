Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: kitguns and zaws, part by part (ticket RES-2)

## 1. Scope and method

**How to use this file.** Look up a chamber in section 2.2 or a strike in 2.4; loaders, grips and links are in 2.1 and 2.3. The records hold the corrected values: where they differ from today's wiki module, the finding
is named (KZ-01 means R3-KZ-01). Section 3 lists what the spec has wrong or lacks and answers OQ-617 and OQ-719, section 4 the tests.

**Marks.** *Tested*: a page, patch note or sheet gives a reading. *Stated*: a page or module says so without a reading. *Derived*: my calculation or inference from those. *UNVERIFIED*: no source.

**What I read.** The spec at commit `0298af3`: 06 §4.1, §5.3, §5.5 to 5.8, §9, §11.1; 07 §4.2, §5.3, §7.2, §9.1 to 9.3, §9.7, §9.9; 09 §2.2; the kitgun and zaw rows of 01, 02, 04 and 10; the register. On the wiki (revision ids):

| Page | Revision | Page | Revision |
|---|---|---|---|
| `Kitgun` | 2821327 (2026-10-24); old 2572408 (2023-02-25), 2697056 (2025-09-07) | `Zaw` | 2821328 (2026-10-24) |
| `Catchmoon`, `Rattleguts` | 2821110, 2821108 (2026-10-23) | `Exodia_Contagion` | 2834354 (2026-12-18) |
| `Gaze` | 2827806 (2026-12-09); old 2697075 | `Exodia_Epidemic` | 2723781 (2026-01-17) |
| `Sporelacer` | 2835232 (2026-12-19) | `Exodia_Force` | 2620642 (2024-06-23) |
| `Tombfinger`, `Vermisplicer` | 2821111, 2821106 (2026-10-23) | `Exodia_Hunt`, `_Might`, `_Triumph`, `_Valor`, `_Brave` | 2601373, 2793292, 2586321, 2586322, 2722089 |
| `Pax_Charge`, `Pax_Seeker` | 2702151 (2025-10-26), 2791739 (2026-07-07) | `Primary_Compression` | 2838583 (2026-12-27) |
| `Pax_Bolt`, `Pax_Soar`, `Residual_*` | 2702149, 2793291, 2642684 to 2642688 | `Condition_Overload_(Mechanic)` | 2838812 (2026-12-27) |
| `Module:Modular/data` | 2826491 (2026-12-02, today's); 2787806 (2026-06-22) | `Melee` | 2839213 (2026-12-29) |
| `Module:Weapons/data/modular` | 2838304 (2026-12-26) | `Module:Stances/data`, `Module:Modular` | 2827815, 2813993 |
| `Module:Modular/data/kitgun`, `Module:Modular/generator` | 2787290 (2026-06-20) | the 11 strike pages | e.g. `Cyath` 2800827, `Balla` 2690741 |

**The two guides the `Kitgun` page links, and a third.** All three could be downloaded; they are now in `research/external/cache/sheets/` (`modular-guide.txt`, `xlsx/10Yg….xlsx`, `xlsx/1tkX….xlsx`; ZC as `xlsx/1oCo….xlsx`).

| Key | What | Judgement by decisions.md §2.2 |
|---|---|---|
| GD | "Modular Weapons Guide" (Google document) | Undated. It knows the infested chambers (U29.5, 2020-11-19) and still says Vermisplicer chains to 5 enemies (3 since U30.5), so it was written between those updates. No readings, not maintained. **Not tested data: supporting evidence only.** |
| GS | "Kitgun DPS comparison" (spreadsheet), same author | As GD. Its inputs (grip, loader and magazine values) are an independent copy of the part stats, with formulas and cell notes. Supporting evidence only |
| ZS | the zaw DPS spreadsheet that GD links | As GD; strike values are those of the Update 26 patch note. Supporting evidence only |
| ZC | "Zaw Compendium" (spreadsheet `1oCoeJnIi1Lf…`, named in a comment of `W:Zaw` §Final Stats as "outdated"; added by verifier) | Numbers from before Update 26, so history only; used for the *form* of the two-handed rule (KZ-17) and the origin of the module's slide numbers (KZ-16) |

Tested readings come from the sheets judged in round 2: PB22 (February 2022), PB23 (April 2023), WF (the maintained WFCD list).

**How the tables were built.** python3 (with `lupa` for the Lua modules) read the modules. For kitguns I looked for one rule that produces all 60 grip rows of the module (section 2.1) and print the values of that rule. Every number under "Effect" was calculated with python3.

**Not covered.** Old forum threads; `semlar.com` (kitgun and zaw calculators linked by the wiki: the proxy refuses the host); prices, crafting, mastery; amps; anything multi-target beyond naming it. No in-game test was possible.

## 2. Records

### 2.1 Kitguns: the assembly rule, and the loaders

**The rule.** A grip adds one number N to the total damage of *every* attack of the gun, spread equally over the damage types *of that attack*; a type cannot go below 0 (Rattleguts Gibber shows this: 2 - 3 gives 0, and the sum is 22, not 21):

```text
damage of attack a, type t = max(0, base[a][t] + N[grip, chamber class] / (number of types of a))
```

Evidence: (stated) `W:Kitgun` rev 2572408 and 2697056, tables "Base Damage Bonus" per grip, e.g. Haymaker +204 on Catchmoon and Sporelacer, +48 on Tombfinger, +38 on Rattleguts, +2 on the beams; U28.0.5 "Damage reduction lowered from
-38 to -24 when used with Catchmoon Chamber". (Derived) With the bases in 2.2 the rule gives **57 of the module's 60 grip rows** within its rounding; the other three are errors in the module (KZ-03 and Rattleguts Palmaris, below). (Tested) six finished guns in PB23
show exactly these parts (section 5).

The equal spread is what separates the direct hit from the explosion where the module merges them: Tombfinger Haymaker gives 16 to each of three direct types and 48 to the one explosion type. The tables were taken off the page in September 2025 because the editor found them
"clunky", adding "It also had some incorrect and placeholder data" (`Talk:Kitgun`) without naming any; I therefore use them only where the module or a second source agrees.

Rattleguts primary with Palmaris: the rule gives 17.5 (N = -1.5), the module 18.1, GS 18.0. The module's four values fit no single offset. Difference 3 %; the record prints the rule, the module value may be kept until test T-I reads it.

**Verified (2026-12-29):** confirmed. Own script: offsets parsed from `W:Kitgun` rev 2697056, bases solved from the module, all 60 rows compared; 57 fit within 0.05 per type, the same 3 do not. Two more readings support the rule (added by verifier): PB22 Secondaries r64 reads 74 on an Infested Charger for
Tombfinger secondary, which is Haymaker's direct hit of the rule with the Radiation halved, as in PB23's rows (32 + 25 + 34 / 2 = 74; the row names no grip); and the editor of `W:Sporelacer` rev 2631856 (2024-07-07) measured 127 on the direct hit of Sporelacer primary with Tremor.

**Loaders** add to crit chance, crit multiplier and status chance, replace the reload time, and pick the magazine by tier. All 20 fit both slots.

| Loader | Reload (s) | Crit chance | Crit multiplier | Status chance | Tier | Mag: Catchmoon, Sporelacer | Tombfinger | Rattleguts | Gaze, Vermisplicer |
|---|---|---|---|---|---|---|---|---|---|
| Zip | 0.9 | 0 | 0 | 0 | Lowest | 5 | 9 | 29 | 23 |
| Zipfire | 0.9 | -4 % | -0.1 | +7 % | Lowest | 5 | 9 | 29 | 23 |
| Zipneedle | 0.9 | +7 % | +0.1 | -4 % | Lowest | 5 | 9 | 29 | 23 |
| Flutterfire | 1.3 | -8 % | -0.3 | +14 % | Low | 7 | 15 | 45 | 31 |
| Killstream | 1.3 | +14 % | +0.3 | -8 % | Low | 7 | 15 | 45 | 31 |
| Slap | 1.3 | 0 | 0 | 0 | Low | 7 | 15 | 45 | 31 |
| Slapneedle | 1.3 | +7 % | +0.1 | -4 % | Low | 7 | 15 | 45 | 31 |
| Swiftfire | 1.3 | -4 % | -0.1 | +7 % | Low | 7 | 15 | 45 | 31 |
| Arcroid | 1.5 | +3 % | 0 | +3 % | Med | 9 | 19 | 57 | 37 |
| Bashrack | 1.7 | +7 % | +0.1 | -4 % | High | 11 | 23 | **67** (module 64, KZ-12) | 43 |
| Deepbreath | 1.7 | 0 | 0 | 0 | High | 11 | 23 | **67** (module 64, KZ-12) | 43 |
| Ramflare | 1.7 | -8 % | -0.3 | +14 % | High | 11 | 23 | **67** (module 64, KZ-12) | 43 |
| Sparkfire | 1.7 | -4 % | -0.1 | +7 % | High | 11 | 23 | **67** (module 64, KZ-12) | 43 |
| Splat | 1.7 | +14 % | +0.3 | -8 % | High | 11 | 23 | **67** (module 64, KZ-12) | 43 |
| Bellows | 2.1 | 0 | 0 | 0 | Highest | 13 | 29 | 83 | 51 |
| Stitch | 2.1 | +7 % | +0.1 | -4 % | Highest | 13 | 29 | 83 | 51 |
| Thunderdrum | 2.1 | -4 % | -0.1 | +7 % | Highest | 13 | 29 | 83 | 51 |
| Thymoid | 2.3 | 0 | 0 | 0 | SuperHighest | 17 | 31 | 75 | 49 |
| Macro Thymoid | 2.9 | +3 % | 0 | +3 % | MegaHighest | 23 | 35 | 111 | 85 |
| Macro Arcroid | 3.1 | 0 | 0 | 0 | GigaHighest | 39 | 49 | 153 | 113 |

**Verified (2026-12-29):** confirmed. All 20 rows equal the module in both slots, apart from the 67 of KZ-12, and equal the 80 finished rows of `W:Kitgun` rev 2697056 (reload times: rev 2572408), with one exception: that page gives Sporelacer secondary the same 2.0x base as the others. The module's 3.0 is right: PB23 Secondaries r67 has 3.0 and GS K230 to P230 a separate row for "Secondary Sporelacer" (3.3, 3.1, 3.0, 2.9, 2.7).

### 2.2 Kitguns: one record per chamber and slot

Columns of damage: base damage before mods, by type, and the sum. "Before the loader" values apply to every attack of the gun. IMP Impact, PUN Puncture, SLA Slash, HEA Heat, TOX Toxin, RAD Radiation, VIR Viral.

**Verified (2026-12-29):** all 60 grip rows and the crit, status, fire-rate, charge-time and range columns were rebuilt by script from the module and the rule: no number differs, apart from the overrides named in KZ-01, -03 and Rattleguts Palmaris. Corrected by hand: the range column of Gaze secondary, the damage
type of the Sporelacer bomblets, the headshot rule of Vermisplicer secondary, the source of Sporelacer's falloff. The damage columns do not include the start and ramp of beams (open point 3).

#### 2.2.1 Catchmoon, primary

- **Attack:** auto, projectile (100 m/s), infinite body punch through, range 42 m.
- **Distance:** falloff 100 % to 5.84 % from 20 to 40 m (page; module reduction 0.9416).
- **Before the loader:** CC 21 %, CM 2.0, SC 21 %.
- **Condition Overload bonuses:** `multiplying` 100 % (tested: PB22 r20, PB23 r30, CO page L243).
- **Primary Compression:** none (no explosion).
- **Rules:** 1x headshot (`W:Enemy_Body_Parts`, list), but headshot triggers work; forced Impact within 9 m (KZ-11); not raised by Eclipse (KZ-08).

| Grip | Offset N | Normal Attack | Fire rate |
|---|---|---|---|
| *(no grip)* | 0 | IMP 49, HEA 85 = 134 | – |
| Brash | -24 | IMP 37, HEA 73 = 110 | 5.67 |
| Palmaris | -18 | IMP 40, HEA 76 = 116 | 5.17 |
| Shrewd | -12 | IMP 43, HEA 79 = 122 | 4.67 |
| Steadyslam | +41 | IMP 69.5, HEA 105.5 = 175 | 3.33 |
| Tremor | +82 | IMP 90, HEA 126 = 216 | 3 |

#### 2.2.2 Catchmoon, secondary

- **Attack:** semi-auto, projectile (100 m/s), infinite body punch through, range 20 m.
- **Distance:** falloff 100 % to 6.25 % from 8 to 16 m.
- **Before the loader:** CC 21 %, CM 2.0, SC 21 %.
- **Condition Overload bonuses:** `multiplying` 100 % (tested: PB22 r12, PB23 r24, CO page L433).
- **Primary Compression:** secondary: not usable.
- **Rules:** as primary; Cannonade allowed since U37.

| Grip | Offset N | Normal Attack | Fire rate |
|---|---|---|---|
| *(no grip)* | 0 | IMP 89, HEA 167 = 256 | – |
| Gibber | -96 | IMP 41, HEA 119 = 160 | 3.17 |
| Ramble | -48 | IMP 65, HEA 143 = 208 | 2.5 |
| Ulnaris | +34 | IMP 106, HEA 184 = 290 | 1.83 |
| Lovetap | +102 | IMP 140, HEA 218 = 358 | 1.5 |
| Haymaker | +204 | IMP 191, HEA 269 = 460 | 1.17 |

#### 2.2.3 Gaze, primary

- **Attack:** held beam, 0.5 ammo per tick, **8 ticks/s for every grip** (KZ-01).
- **Distance:** range by grip; 3 m sphere at the end point with "the weapon's full damage", no falloff, not affected by multishot.
- **Before the loader:** CC 25 %, CM 2.0, SC 25 %.
- **Condition Overload bonuses:** `adding` 100 % on beam and sphere (listed: Testing page L1217; WF r100 second-hand).
- **Primary Compression:** 0 %, "Doesn't Work" (page L162).
- **Rules:** whether beam and sphere both hit one target is open: KZ-06, IGT-76.

| Grip | Offset N | Normal Attack | Ticks/s | Range (m) |
|---|---|---|---|---|
| *(no grip)* | 0 | RAD 33 = 33 | – | – |
| Brash | -4 | RAD 29 = 29 | 8 | 30 |
| Palmaris | -3 | RAD 30 = 30 | 8 | 28 |
| Shrewd | -2 | RAD 31 = 31 | 8 | 26 |
| Steadyslam | +2 | RAD 35 = 35 | 8 | 20 |
| Tremor | +4 | RAD 37 = 37 | 8 | 16 |

#### 2.2.4 Gaze, secondary

- **Attack:** held beam, 0.5 ammo per tick, **12 ticks/s for every grip** (KZ-01), punch through 1 m.
- **Distance:** range by grip; chains to 2 further enemies at 0.2^n. The page (rev 2827806) gives 41 / 38 / 30 / 25 / 22 m, today's module 40 / 37 / 30 / 24 / 21; by decisions.md §2.3 the page value is the default, flagged (corrected by verifier; no effect on damage).
- **Before the loader:** CC 25 %, CM 2.0, SC 25 %.
- **Condition Overload bonuses:** `adding` 100 % (listed: Testing page L1219).
- **Primary Compression:** secondary: not usable.
- **Rules:** chains are multi-target only.

| Grip | Offset N | Normal Attack | Ticks/s | Range (m) |
|---|---|---|---|---|
| *(no grip)* | 0 | PUN 7, RAD 11 = 18 | – | – |
| Gibber | -2 | PUN 6, RAD 10 = 16 | 12 | 41 |
| Ramble | -1 | PUN 6.5, RAD 10.5 = 17 | 12 | 38 |
| Ulnaris | +0 | PUN 7, RAD 11 = 18 | 12 | 30 |
| Lovetap | +1 | PUN 7.5, RAD 11.5 = 19 | 12 | 25 |
| Haymaker | +2 | PUN 8, RAD 12 = 20 | 12 | 22 |

#### 2.2.5 Rattleguts, primary

- **Attack:** auto, hitscan.
- **Distance:** none.
- **Before the loader:** CC 19 %, CM 2.0, SC 19 %.
- **Condition Overload bonuses:** `adding` 100 % (listed: Testing page L1221).
- **Primary Compression:** none (no explosion).
- **Rules:** –.

| Grip | Offset N | Normal Attack | Fire rate |
|---|---|---|---|
| *(no grip)* | 0 | IMP 2, PUN 5, SLA 3, RAD 9 = 19 | – |
| Brash | -2 | IMP 1.5, PUN 4.5, SLA 2.5, RAD 8.5 = 17 | 17 |
| Palmaris | -1.5 | IMP 1.62, PUN 4.62, SLA 2.62, RAD 8.62 = 17.5 | 15.5 |
| Shrewd | -1 | IMP 1.75, PUN 4.75, SLA 2.75, RAD 8.75 = 18 | 14 |
| Steadyslam | +9 | IMP 4.25, PUN 7.25, SLA 5.25, RAD 11.25 = 28 | 10 |
| Tremor | +18 | IMP 6.5, PUN 9.5, SLA 7.5, RAD 13.5 = 37 | 9 |

#### 2.2.6 Rattleguts, secondary

- **Attack:** auto, hitscan.
- **Distance:** none.
- **Before the loader:** CC 19 %, CM 2.0, SC 19 %.
- **Condition Overload bonuses:** `adding` 100 % (listed: Testing page L1223).
- **Primary Compression:** secondary: not usable.
- **Rules:** –.

| Grip | Offset N | Normal Attack | Fire rate |
|---|---|---|---|
| *(no grip)* | 0 | IMP 2, PUN 10, SLA 8, RAD 13 = 33 | – |
| Gibber | -12 | PUN 7, SLA 5, RAD 10 = 22 | 11 |
| Ramble | -6 | IMP 0.5, PUN 8.5, SLA 6.5, RAD 11.5 = 27 | 8.83 |
| Ulnaris | +6 | IMP 3.5, PUN 11.5, SLA 9.5, RAD 14.5 = 39 | 6.67 |
| Lovetap | +19 | IMP 6.75, PUN 14.75, SLA 12.75, RAD 17.75 = 52 | 5.17 |
| Haymaker | +38 | IMP 11.5, PUN 19.5, SLA 17.5, RAD 22.5 = 71 | 3.67 |

#### 2.2.7 Sporelacer, primary

- **Attack:** auto, projectile (50 m/s), bounces up to 2 times and explodes on each bounce.
- **Distance:** direct 100 % to about 7.8 % from 8 to 16 m (tested: 127 below 8 m, 10 above 16 m, comment of `W:Sporelacer` rev 2631856, 2024-07-07; explosion unaffected); explosion 2.1 m, 100 % to 80 %.
- **Before the loader:** CC 21 %, CM 2.0, SC 21 %, on both attacks, rolled separately.
- **Condition Overload bonuses:** direct `multiplying` 100 % (tested: PB22 r97, PB23 r119, CO page L351); explosion none (rule).
- **Primary Compression:** listed: 100 %, multiplicative, Snapshot, base radius 2.1 m, +168 % (page L368).
- **Rules:** direct hit 1x headshot, no Weak Point Damage on heads, still triggers headshot effects and takes Deadhead's own multiplier (`W:Sporelacer` §Notes, 2026-12-19); explosion never a headshot.

| Grip | Offset N | Normal Attack | Explosion | Fire rate |
|---|---|---|---|---|
| *(no grip)* | 0 | IMP 45 = 45 | TOX 93 = 93 | – |
| Brash | -24 | IMP 21 = 21 | TOX 69 = 69 | 5.67 |
| Palmaris | -18 | IMP 27 = 27 | TOX 75 = 75 | 5.17 |
| Shrewd | -12 | IMP 33 = 33 | TOX 81 = 81 | 4.67 |
| Steadyslam | +41 | IMP 86 = 86 | TOX 134 = 134 | 3.33 |
| Tremor | +82 | IMP 127 = 127 | TOX 175 = 175 | 3 |

#### 2.2.8 Sporelacer, secondary

- **Attack:** semi-auto, projectile (57 m/s), explodes, then 3 bomblets.
- **Distance:** direct: 13 to 26 m listed, but "Listed Falloff as no effect" (KZ-13); explosion 4.7 m, 100 % to 50 %; bomblet explosion 2.1 m, reduction 0.8.
- **Before the loader:** CC 21 %, CM **3.0**, SC 21 %.
- **Condition Overload bonuses:** direct `adding` on a fixed 57 (tested: PB22 r65 with three readings, PB23 r67); bomblet impact `adding` on the same 57 (tested: PB22 r66); explosions none (rule).
- **Primary Compression:** secondary: not usable.
- **Rules:** as primary. Cannonade allowed since U37 (semi-auto). The type of the bomblet's 9 is open: the module's empty record says Toxin, the attack is called "Impact", and the reading (on a target neutral to both) does not tell them apart (added by verifier).

| Grip | Offset N | Normal Attack | Explosion | Bomblet Impact (x3, one reading, type open) | Fire rate |
|---|---|---|---|---|---|
| *(no grip)* | 0 | IMP 57 = 57 | TOX 199 = 199 | 9 | – |
| Gibber | -96 | none (0) = 0 | TOX 103 = 103 | 9 | 3.17 |
| Ramble | -48 | IMP 9 = 9 | TOX 151 = 151 | 9 | 2.5 |
| Ulnaris | +34 | IMP 91 = 91 | TOX 233 = 233 | 9 | 1.83 |
| Lovetap | +102 | IMP 159 = 159 | TOX 301 = 301 | 9 | 1.5 |
| Haymaker | +204 | IMP 261 = 261 | TOX 403 = 403 | 9 | 1.17 |

#### 2.2.9 Tombfinger, primary

- **Attack:** charge, projectile (90 m/s); quick shot or full charge.
- **Distance:** explosion quick 1.7 m, 100 % to 75 %; charged 6.2 m, 100 % to 30 %; no falloff on the direct hit.
- **Before the loader:** CC 24 %, CM 2.0, SC 24 %, on both attacks, rolled separately.
- **Condition Overload bonuses:** direct `multiplying` 100 % (tested: PB22 r109, PB23 r132 quick and r133 charged, CO page L363); explosions none (rule).
- **Primary Compression:** listed: charged 100 %, multiplicative, Snapshot, 6.2 m, +496 % (page L399); quick shot KZ-14.
- **Rules:** forced Impact on the direct hit (`M:Weapons/data/modular`; `W:Internal_Bleeding` L53).

| Grip | Offset N | Direct, quick | Direct, charged | Quick Shot Explosion | Charged Shot Explosion | Fire rate | Charge time (s) |
|---|---|---|---|---|---|---|---|
| *(no grip)* | 0 | IMP 21, PUN 19, RAD 18 = 58 | IMP 40, RAD 18 = 58 | RAD 50 = 50 | RAD 432 = 432 | – | – |
| Brash | -20 | IMP 14.33, PUN 12.33, RAD 11.33 = 38 | IMP 30, RAD 8 = 38 | RAD 30 = 30 | RAD 412 = 412 | 3.77 | 0.5 |
| Palmaris | -15 | IMP 16, PUN 14, RAD 13 = 43 | IMP 32.5, RAD 10.5 = 43 | RAD 35 = 35 | RAD 417 = 417 | 3.45 | 0.5 |
| Shrewd | -10 | IMP 17.67, PUN 15.67, RAD 14.67 = 48 | IMP 35, RAD 13 = 48 | RAD 40 = 40 | RAD 422 = 422 | 3.13 | 0.8 |
| Steadyslam | +29 | IMP 30.67, PUN 28.67, RAD 27.67 = 87 | IMP 54.5, RAD 32.5 = 87 | RAD 79 = 79 | RAD 461 = 461 | 2.32 | 1.1 |
| Tremor | +58 | IMP 40.33, PUN 38.33, RAD 37.33 = 116 | IMP 69, RAD 47 = 116 | RAD 108 = 108 | RAD 490 = 490 | 2.13 | 1.4 |

#### 2.2.10 Tombfinger, secondary

- **Attack:** semi-auto, projectile (180 m/s).
- **Distance:** explosion 1.9 m, 100 % to 70 %, a reverse cone; no falloff on the direct hit.
- **Before the loader:** CC 24 %, CM 2.0, SC 24 %, on both attacks, rolled separately.
- **Condition Overload bonuses:** direct `multiplying` 100 % (tested: PB22 r64, PB23 r76, CO page L507); explosion none (rule).
- **Primary Compression:** secondary: not usable.
- **Rules:** forced Impact on the direct hit (page intro; `W:Hemorrhage` L50). Cannonade allowed since U37 (semi-auto).

| Grip | Offset N | Normal Attack | Explosion | Fire rate |
|---|---|---|---|---|
| *(no grip)* | 0 | IMP 16, PUN 9, RAD 18 = 43 | RAD 41 = 41 | – |
| Gibber | -24 | IMP 8, PUN 1, RAD 10 = 19 | RAD 17 = 17 | 4.5 |
| Ramble | -12 | IMP 12, PUN 5, RAD 14 = 31 | RAD 29 = 29 | 3.67 |
| Ulnaris | +8 | IMP 18.67, PUN 11.67, RAD 20.67 = 51 | RAD 49 = 49 | 2.83 |
| Lovetap | +24 | IMP 24, PUN 17, RAD 26 = 67 | RAD 65 = 65 | 2.5 |
| Haymaker | +48 | IMP 32, PUN 25, RAD 34 = 91 | RAD 89 = 89 | 2.17 |

#### 2.2.11 Vermisplicer, primary

- **Attack:** held beam, 0.5 ammo per tick, **8 ticks/s for every grip** (KZ-01).
- **Distance:** range by grip; "Tendril" to 3 enemies within 6 m at 70 %.
- **Before the loader:** CC 25 %, CM 2.0, SC 25 %.
- **Condition Overload bonuses:** `adding` 100 % (listed: Testing page L1233).
- **Primary Compression:** none (beam).
- **Rules:** "Chain beams will not target an enemy that has already been hit by the primary beam": multi-target only; delay before the first damage, no value.

| Grip | Offset N | Normal Attack | Ticks/s | Range (m) |
|---|---|---|---|---|
| *(no grip)* | 0 | IMP 6, PUN 7, SLA 11, TOX 13 = 37 | – | – |
| Brash | -4 | IMP 5, PUN 6, SLA 10, TOX 12 = 33 | 8 | 30 |
| Palmaris | -3 | IMP 5.25, PUN 6.25, SLA 10.25, TOX 12.25 = 34 | 8 | 28 |
| Shrewd | -2 | IMP 5.5, PUN 6.5, SLA 10.5, TOX 12.5 = 35 | 8 | 26 |
| Steadyslam | +2 | IMP 6.5, PUN 7.5, SLA 11.5, TOX 13.5 = 39 | 8 | 20 |
| Tremor | +4 | IMP 7, PUN 8, SLA 12, TOX 14 = 41 | 8 | 16 |

#### 2.2.12 Vermisplicer, secondary

- **Attack:** held beam, 5 tendrils (multishot 5), 0.5 ammo per tick, **12 ticks/s for every grip** (KZ-01), punch through 1 m.
- **Distance:** range by grip.
- **Before the loader:** CC 25 %, CM 2.0, SC 25 % per tendril in the module, 5 % by the guide (KZ-09).
- **Condition Overload bonuses:** `adding` 100 % (listed: Testing page L1235).
- **Primary Compression:** secondary: not usable.
- **Rules:** tendrils "can Headshot enemies ... but only when aiming above them. Auto-targeted tendrils will always aim at an enemy's center" (page, 2026-07-09); "some tendrils can frequently 'fail' to lock", which the page says is avoided at melee range. The page intro and `W:Weapons/Passives` speak of 3 tendrils, after the in-game text; the page's own §Secondary, `W:Multishot` and the module say 5, and 5 is used (added by verifier).

| Grip | Offset N | Normal Attack | Ticks/s | Range (m) |
|---|---|---|---|---|
| *(no grip)* | 0 | IMP 2, PUN 4, SLA 5, TOX 5 = 16 | – | – |
| Gibber | -2 | IMP 1.5, PUN 3.5, SLA 4.5, TOX 4.5 = 14 | 12 | 31 |
| Ramble | -1 | IMP 1.75, PUN 3.75, SLA 4.75, TOX 4.75 = 15 | 12 | 28 |
| Ulnaris | +0 | IMP 2, PUN 4, SLA 5, TOX 5 = 16 | 12 | 21 |
| Lovetap | +1 | IMP 2.25, PUN 4.25, SLA 5.25, TOX 5.25 = 17 | 12 | 15 |
| Haymaker | +2 | IMP 2.5, PUN 4.5, SLA 5.5, TOX 5.5 = 18 | 12 | 12 |
Sporelacer notes: with Gibber the direct hit of the secondary is 0 (57 - 96 < 0); the module has no Impact entry there either. What the three bomblet explosions deal is stated nowhere (open point 1).

**Kitgun arcanes** (second arcane slot, rank 3):

| Arcane | What it does to damage | Place | Source |
|---|---|---|---|
| Pax Charge | magazine becomes a battery; +50 % reload speed; recharge per second by chamber (KZ-05) | timing | `W:Pax_Charge` §Notes |
| Pax Seeker | headshot kill: 4 homing projectiles, 50 % Puncture and 50 % Slash, forced Impact, own damage formula (KZ-10); crit as the gun, but it receives "double the bonus" of crit chance and crit damage mods; elements after all other bonuses; Galvanized Shot and Aptitude multiply the result (added by verifier) | own attack, after a kill, on other enemies | `W:Pax_Seeker` §Notes |
| Pax Bolt | headshot kill: +30 % Ability Strength and Efficiency for the next ability cast within 4 s (KZ-10) | Strength, additive with mods | `W:Pax_Bolt` §Notes, U31.6 |
| Pax Soar | accuracy, recoil, glide time | none | `W:Pax_Soar` |
| Residual Viremia, Malodor | 20 % on kill: zone of 40 Toxin or Cold per second for 12 s. Status chance 20 % for Malodor; Viremia "appears to be bugged and has no status chance at all" (page §Bugs, against U31.6's 20 %) (corrected by verifier) | fixed damage; Malodor's Cold "will add and combine with elemental effects on the weapon" (page §Notes); switches Theorem arcanes on | `Module:Arcane/data`; pages |
| Residual Boils, Shock | 20 % on kill: 80 Heat per explosion, 200 Electricity per zap, for 12 s, 20 % status chance | as above; at most two zones at a time | `W:Residual_Boils`, `W:Residual_Shock` §Notes |

**Verified (2026-12-29):** corrected: the Pax and Residual rows read against their pages and `Module:Arcane/data`; Viremia, Malodor and Pax Seeker changed as marked.

### 2.3 Zaws: assembly, classes, grips and links

Damage = (strike + grip + link) x two-handed factor (`W:Zaw` §Final Stats). All strikes but the two Plague strikes keep their own type shares. Crit chance and status = strike + link; crit multiplier = strike; speed = grip + link + strike.

A finished zaw is an ordinary weapon of its class: its class gives the stances, the stanceless combos, slide, aerial, wall and heavy attacks. The table is read from `Module:Stances/data` and from the other weapons of the class in `Module:Weapons/data/melee`.

| Class | Slide (class combo) | Wall: stance data / `W:Melee` table | Aerial combo | Heavy 1 and 2 | Wind-up (s): weapons of the class | Slam / heavy slam radius | Slam type, forced proc (of n weapons) | Heavy slam type, proc |
|---|---|---|---|---|---|---|---|---|
| Dagger | 200 % | 300 % / 3.0x | 200 + 100 % | 5x (2 x 250 %) | 0.4 (9) | 5 / 6 m | Impact 6/9, Impact 7/9 | mixed, Lifted 9/9 |
| Machete | 200 % | 300 % / 3.0x | 200 + 200 + 300 % | 5x (4 x 125 %) / 5x; register AC-98 | 0.7 (10) | 8 / 9 m | Impact 7/10, Impact 9/10 | Blast 8/10, Lifted 9/10 |
| Rapier | 100 % | 300 % / 3.0x | 200 + 200 + 200 % | 4.5x | 0.5 (3) | 6 / 7 m | Impact 3/3, Impact 3/3 | Blast 3/3, Lifted 3/3 |
| Scythe | 200 % | 200 % / 2.0x | 200 + 200 % | 6x | 1 (11) | 8 / 9 m | Impact 11/11, Impact 11/11 | Blast 11/11, Lifted 11/11 |
| Sword | 100 % | 300 % / 2.0x | 200 + 200 + 300 % | 5x | 0.6 (16) | 7 / 8 m | Impact 9/16, Impact 9/16 | Blast 10/16, Lifted 13/16 |
| Nikana | 200 % | 215 % / 2.14x | 200 + 200 + 200 % | 5x | 0.5 (6) | 6 / 7 m | Impact 6/6, Impact 6/6 | Blast 6/6, Lifted 6/6 |
| Staff | 100 % | 166 % / 1.666x | 300 + 300 + 300 % | 5x | 0.5 (8) | 6 / 7 m | Impact 7/8, Impact 8/8 | Blast 7/8, Lifted 8/8 |
| Polearm | 200 % | 166 % / 1.666x | 300 + 300 + 300 % | 6x | 0.9 (14), 1 (1) | 7 / 8 m | Blast 9/15, Impact 15/15 | Blast 14/15, Lifted 15/15 |
| Heavy Blade | 200 % | 200 % / 2.0x | 200 + 200 + 200 % | 6x | 1.1 (18) | 8 / 9 m | Impact 18/18, Impact 15/18 | Blast 15/18, Lifted 15/18 |
| Hammer | 200 % | 200 % / 2.0x | 200 + 200 + 200 % | 6x | 1.2 (13), 1.1 (2), 1.4 (1) | 9 / 10 m | Impact 10/16, Knockdown 14/16 | Blast 11/16, Lifted 15/16 |

"Slam type, forced proc" counts the non-zaw weapons of the class with the commonest value. All of them have a normal slam of exactly 2x and a heavy slam of 3x weapon damage, and an edge factor of 0.5 and 0.7. The usual status chance of both slams is 10 % (93 of 112 normal slams) whatever the weapon's own status chance is.

**Verified (2026-12-29):** confirmed. Rebuilt from `Module:Stances/data` and `Module:Weapons/data/melee` (112 non-zaw weapons): all ten rows and every count agree; heavies and wind-ups also equal the table of `W:Melee` §Heavy Attack. "Impact 9/16" for swords counts weapons with Impact as the only proc; all 16 have it, seven add a second one.

| Grip | Hand | Damage | Base speed |
|---|---|---|---|
| Jayap | two | +0 | 0.917 |
| Korb | one | +28 | 0.783 |
| Kroostra | two | +14 | 0.850 |
| Kwath | one | +14 | 0.850 |
| Laka | one | +0 | 0.917 |
| Peye | one | -4 | 1.000 |
| Plague Akwin | one | -2 | 0.950 |
| Plague Bokwin | two | +7 | 0.883 |
| Seekalla | two | -4 | 1.000 |
| Shtung | two | +28 | 0.783 |

| Link | Damage | Speed | Crit chance | Status chance |
|---|---|---|---|---|
| Ekwana II Jai | -4 | +0.083 | -8 % | +14 % |
| Ekwana II Ruhang | +14 | -0.067 | -8 % | +14 % |
| Ekwana Jai | -4 | +0.083 | -4 % | +7 % |
| Ekwana Jai II | -8 | +0.167 | -4 % | +7 % |
| Ekwana Ruhang | +14 | -0.067 | -4 % | +7 % |
| Ekwana Ruhang II | +28 | -0.133 | -4 % | +7 % |
| Jai | -4 | +0.083 | 0 | 0 |
| Jai II | -8 | +0.167 | 0 | 0 |
| Ruhang | +14 | -0.067 | 0 | 0 |
| Ruhang II | +28 | -0.133 | 0 | 0 |
| Vargeet II Jai | -4 | +0.083 | +14 % | -8 % |
| Vargeet II Ruhang | +14 | -0.067 | +14 % | -8 % |
| Vargeet Jai | -4 | +0.083 | +7 % | -4 % |
| Vargeet Jai II | -8 | +0.167 | +7 % | -4 % |
| Vargeet Ruhang | +14 | -0.067 | +7 % | -4 % |
| Vargeet Ruhang II | +28 | -0.133 | +7 % | -4 % |

**Verified (2026-12-29):** confirmed. All 10 grips and 16 links equal the module; the class of all 110 strike and grip pairs equals `W:Zaw` §Zaw Combos.

**Zaw arcanes** (second arcane slot, rank 3):

| Arcane | What it does to damage | In the spec |
|---|---|---|
| Exodia Contagion | own attack: direct hit 2x, five-second embed 1x per second, explosion 5x (KZ-07) | damage of the direct hit only |
| Exodia Epidemic | own attack on a slam after a bullet or double jump (KZ-15) | bucket only, as a guess (also AC-93) |
| Exodia Force | 50 % on a status effect: 200 % of weapon damage around the player, 100 % falloff at 6 m, scales with `1 + (combo - 1)/4`, stance multiplier, base, elemental and faction mods; no crit, no status, no CO | register AC-168 |
| Exodia Triumph, Valor | +50 % additional combo count chance; +200 % on Lifted enemies | 07 §6.3 |
| Exodia Hunt | slam pulls enemies in and opens them to finishers; GD says pulled enemies take the stealth multiplier (x8), the page does not: UNVERIFIED (added by verifier) | no damage of its own |
| Exodia Might, Brave | life steal; energy | none |

### 2.4 Zaws: one record per strike

"Damage with a 0 grip" is before grip and link, which add -12 to +56 (Peye or Seekalla with a Jai II link; Korb or Shtung with a Ruhang II link). The slam columns are for that same state; they scale with the finished total.

**Verified (2026-12-29):** all 11 strikes and 22 hand rows rebuilt by script; no number differs from the parts module. One correction from the other module: Dokrahm's shares are 46.35 and 108.15, not 46.4 and 108.1.

#### 2.4.1 Balla

- **Strike:** IMP 11.2, PUN 134.4, SLA 78.4 = 224; crit chance 18 %, multiplier 2; status 18 %; speed +0.083.

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Dagger | 1 | IMP 11.2, PUN 134.4, SLA 78.4 = 224 | 448 | 672 | 2.14 / 3.00 |
| two-handed | Staff | 1 | IMP 11.2, PUN 134.4, SLA 78.4 = 224 | 448 | 672 | 2.14 / 1.67 |

#### 2.4.2 Cyath

- **Strike:** IMP 46, PUN 11.5, SLA 172.5 = 230; crit chance 18 %, multiplier 2; status 18 %; speed +0.000.
- **Note:** "A Machete using Cyath as Strike has damage falloff on its Heavy Slam" (`W:Cyath` §Bugs): falloff on heavy slams is now the rule for all.

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Machete | 1 | IMP 46, PUN 11.5, SLA 172.5 = 230 | 460 | 690 | 3.00 / 4.00 |
| two-handed | Polearm | 1.08 | IMP 49.68, PUN 12.42, SLA 186.3 = 248.4 | 496.8 | 745.2 | 2.22 / 1.67 |

#### 2.4.3 Dehtat

- **Strike:** IMP 22.4, PUN 112, SLA 89.6 = 224; crit chance 18 %, multiplier 2; status 18 %; speed +0.083.

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Rapier | 1 | IMP 22.4, PUN 112, SLA 89.6 = 224 | 448 | 672 | 2.14 / 4.00 |
| two-handed | Polearm | 1.09 | IMP 24.42, PUN 122.08, SLA 97.66 = 244.16 | 488.32 | 732.48 | 2.22 / 1.67 |

#### 2.4.4 Dokrahm

- **Strike:** IMP 46.35, PUN 108.15, SLA 154.5 = 309 (`Module:Weapons/data/modular`, corrected there on 2026-12-25; 15 / 35 / 50 % by `W:Dokrahm`; the parts module and `W:Zaw` still print 46.4 and 108.1); crit chance 18 %, multiplier 2; status 18 %; speed +0.083.
- **Note:** Patch 26 says 308 and 286 (KZ-17).

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Scythe | 1 | IMP 46.35, PUN 108.15, SLA 154.5 = 309 | 618 | 927 | 2.00 / 2.00 |
| two-handed | Heavy Blade | 0.93 | IMP 43.11, PUN 100.58, SLA 143.69 = 287.37 | 574.74 | 862.11 | 2.00 / 2.00 |

#### 2.4.5 Kronsh

- **Strike:** IMP 163.8, SLA 70.2 = 234; crit chance 18 %, multiplier 2; status 18 %; speed -0.067.

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Machete | 1 | IMP 163.8, SLA 70.2 = 234 | 468 | 702 | 3.00 / 4.00 |
| two-handed | Polearm | 1.07 | IMP 175.27, SLA 75.11 = 250.38 | 500.76 | 751.14 | 2.22 / 1.67 |

#### 2.4.6 Mewan

- **Strike:** IMP 56, PUN 78.4, SLA 89.6 = 224; crit chance 18 %, multiplier 2; status 18 %; speed -0.067.

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Sword | 1 | IMP 56, PUN 78.4, SLA 89.6 = 224 | 448 | 672 | 2.14 / 4.00 |
| two-handed | Polearm | 1.09 | IMP 61.04, PUN 85.46, SLA 97.66 = 244.16 | 488.32 | 732.48 | 2.22 / 1.67 |

#### 2.4.7 Ooltha

- **Strike:** IMP 22.4, PUN 89.6, SLA 112 = 224; crit chance 18 %, multiplier 2; status 18 %; speed +0.000.
- **Note:** As a sword: "Added Lifted status to Ooltha Heavy Slam radial attack when used with a one handed Zaw" (U26.1.3).

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Sword | 1 | IMP 22.4, PUN 89.6, SLA 112 = 224 | 448 | 672 | 2.14 / 4.00 |
| two-handed | Staff | 1 | IMP 22.4, PUN 89.6, SLA 112 = 224 | 448 | 672 | 2.14 / 1.67 |

#### 2.4.8 Plague Keewar

- **Strike:** IMP 88, PUN 57, SLA 91, VIR 70 = 306; crit chance 18 %, multiplier 2; status 22 %; speed -0.033.
- **Note:** Grip, link and factor differences go equally to the four types. Patch 26 says 309 and 262, the page and module 306 (KZ-17).

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Scythe | 1 | IMP 88, PUN 57, SLA 91, VIR 70 = 306 | 612 | 918 | 2.00 / 2.00 |
| two-handed | Staff | 0.85 | IMP 76.52, PUN 45.52, SLA 79.52, VIR 58.52 = 260.1 | 520.2 | 780.3 | 2.14 / 1.67 |

#### 2.4.9 Plague Kripath

- **Strike:** IMP 30, PUN 70, SLA 49, VIR 64 = 213; crit chance 22 %, multiplier 2.2; status 18 %; speed +0.033.
- **Note:** Grip, link and factor differences go equally to the four types.

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Rapier | 1 | IMP 30, PUN 70, SLA 49, VIR 64 = 213 | 426 | 639 | 2.14 / 4.00 |
| two-handed | Polearm | 1.08 | IMP 34.26, PUN 74.26, SLA 53.26, VIR 68.26 = 230.04 | 460.08 | 690.12 | 2.22 / 1.67 |

#### 2.4.10 Rabvee

- **Strike:** IMP 140.4, PUN 11.7, SLA 81.9 = 234; crit chance 18 %, multiplier 2; status 18 %; speed -0.067.
- **Note:** As a hammer: "Added Lifted status to Rabvee Heavy Slam radial attack when used with a two handed Zaw" (U26.1.3).

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Machete | 1 | IMP 140.4, PUN 11.7, SLA 81.9 = 234 | 468 | 702 | 3.00 / 4.00 |
| two-handed | Hammer | 1.08 | IMP 151.63, PUN 12.64, SLA 88.45 = 252.72 | 505.44 | 758.16 | 2.00 / 2.00 |

#### 2.4.11 Sepfahn

- **Strike:** IMP 22.6, PUN 56.5, SLA 146.9 = 226; crit chance 20 %, multiplier 2; status 20 %; speed +0.000.
- **Note:** Page: 10 % crit and status before gilding, 20 % after (now: at rank 30, KZ-18).

| Hand | Class | 2H factor | Damage with a 0 grip, before the link | Normal slam (2x) | Heavy slam (3x) | Module `Slide` / `Wall`, not used (KZ-16) |
|---|---|---|---|---|---|---|
| one-handed | Nikana | 1 | IMP 22.6, PUN 56.5, SLA 146.9 = 226 | 452 | 678 | 2.14 / 2.14 |
| two-handed | Staff | 1 | IMP 22.6, PUN 56.5, SLA 146.9 = 226 | 452 | 678 | 2.14 / 1.67 |

## 3. Findings

Severity as in the earlier rounds. One critical, eight major, ten minor. "New" means neither the spec nor the register has it.

### R3-KZ-01 The tick rate of beam kitguns is read from a field that holds the beam range
- Severity: critical. New.
- Spec location: 06 §11.1, E-6.30 (`FR0 = c.FireRate[g]`); 06 §4.1 (field map); pipeline.md (modular parts); docs/architecture/testing.md line 138 (the 1,200-gun test)
- Evidence: (stated) `Module:Modular/data` rev 2787806 (2026-06-22, "Corrected Kitgun stats") has `FireRate = 12` for every grip of Gaze and Vermisplicer. That was the exception: from the oldest revision opened that has beams (rev 2104849, 2020-06-18, field comment "-- actually beam range") to June 2026 the field held the range by design, and it does so again (corrected by verifier). Rev 2826491 (2026-12-02), today's, put the range values back, with the comment "Fixed an issue where Beam Range displayed '12' for all
  grips on Gaze and Vermisplicer": the page's table prints the field `FireRate` under the heading "Beam Range" (`Module:Modular`, `getKitgunPrimaryTable`). Our cached copy is the new one, e.g. Gaze `FireRate = { Gibber = 40, Haymaker = 21, ... }` beside an identical `Range`. The pages say "the Grip chosen with the Gaze
  affects the range of the beam, and not the fire rate" (`W:Gaze`, `W:Vermisplicer` §Notes). `Module:Modular/data/kitgun` still has 12: 380 of its 1,200 guns now disagree with the parts.
- The true rate: **secondary 12** (rev 2787806; `W:Kitgun` rev 2697056 "12.0000"; GS K210, M210: 12). **Primary: sources differ.** `W:Kitgun` rev 2572408 to 2697056 "8.0000" for all five grips and both chambers, and GS M201, O201: 8. Rev 2787806 and the pre-built guns say 12, but `Module:Modular/generator` shows
  where that comes from: `if chamber.Trigger == "Held" then range = fireRate; fireRate = 12.0`, one constant for both slots. The guns were generated on 2026-06-20, before the module had 12 anywhere, so the 12 for primaries has no source of its own, while 8 stands in two that were written separately (added by verifier).
- Effect (calculated): ticks per second too high by 1.75 to 3.33 (Gaze secondary), 1.0 to 2.58 (Vermisplicer secondary), 2.0 to 3.75 (both primaries); sustained with a 43-round loader and 1.7 s reload by up to ×2.30 and ×2.73. For primaries 12 instead of 8 would be ×1.5, sustained ×1.40.
- Proposed correction: for the chambers with `Trigger = "Held"` never read `FireRate`; use a curated constant, secondary 12, primary 8 (flagged, alternative 12), and assert in the data build that `FireRate` differs from `Range` before it is used. The test against the 1,200 pre-built guns must not be "fixed" by accepting the new values; its expected exceptions are the 200 primary beams on fire rate (8 against 12), the 40 guns of KZ-03 on damage and, if the rule is used there, the 20 of Rattleguts Palmaris.
- Confidence: high for the fault and for 12 on secondaries; medium to high for 8 on primaries. Test T-A.
- Verification: corrected (2026-12-29): fault, rates and all factors confirmed (380 mismatches counted by script: Gaze 200, Vermisplicer primary 100, secondary 80, where Haymaker's range happens to be 12; ×1.75 to 3.33, 1.0 to 2.58, 2.0 to 3.75; sustained ×2.30 and ×2.73; 12 for 8 ×1.50 and ×1.40). Corrected: the history of the field, read in more than ten revisions. `W:Kitgun` rev 2572408 and 2697056 and GS M201, O201, K210, M210 opened.

### R3-KZ-02 One additive rule gives every attack of a kitgun, and it proves the Tombfinger split
- Severity: major. Completes AC-09 (critical), whose secondary split is marked "a fit" of medium confidence.
- Spec location: 06 §11.1 E-6.30 (one damage map per grip), OQ-617; 04 §2.14 row 136 ("Some reason CO-bonus uses 57")
- Evidence: the rule and its three kinds of evidence are in 2.1. For the splits: (tested) PB23 Secondaries r76, Tombfinger with Lovetap, direct hit **24 Impact, 17 Puncture, 26 Radiation = 67**; the rule gives 24 / 17 / 26. (stated) `W:Tombfinger` §Secondary: 180 base "deals 91 is on direct hit and 89 with the splash"; the rule gives 91 / 89
  for Haymaker. The same bullet's "~19.5% of the Radiation" would give 81 / 99 and is wrong for every grip (the direct share of the Radiation is 27.6 % with Haymaker, 37.0 % with Gibber). (sheet) WF r310 lists the direct hit's share of the whole shot as 53 / 52 / 51 / 51 / 51 %, r101 for Sporelacer primary 23 / 26 / 29 / 39 / 42 %: the rule gives the same ten numbers. WF r102, the same share for Tombfinger primary (7 / 8 / 9 / 15 / 18 %), is 1 point below what direct against charged explosion gives (8.4 / 9.3 / 10.2 / 15.9 / 19.1 %), unexplained (added by verifier). (stated) The five quick and charged explosions of `W:Tombfinger` §Primary are 50 + N and 432 + N exactly. AC-09's formula 0.25·R + 3.25 is the same rule in another form.
- It also explains the 57: Sporelacer secondary without a grip deals 57 Impact and 199 Toxin (sum 256, like Catchmoon), and PB22's readings say the CO bonus "Appears to scale based on the 'default' (unmodified by Grips) damage value". The module's `Base = { Impact = 21, Toxin = 69 }` is a copy of the primary's Brash row; no `Base` entry of the
  module may be used as a value: 7 of the 12 are copies of another row (Catchmoon, Gaze, Rattleguts, Vermisplicer and Sporelacer primary, Sporelacer and Vermisplicer secondary; the last three primaries added by verifier).
- Effect: Tombfinger secondary total is unchanged, but the explosion part (47 to 49 % of it) takes no headshot multiplier and no CO. Haymaker, headshot ×3, no mods: 91·3 + 89 = 362 against 540 when all 180 is direct (spec 49 % too high).
- Proposed correction: store per chamber and slot the bases of section 2.2 and the offsets N, and compute the attacks by the rule; keep the module rows as a cross-check with a tolerance of 0.05 per type. Close the "medium" of AC-09. The frozen type `ChamberGrip` (`crates/wfd-model/src/weapon.rs`) holds one damage map per grip, so it needs an entry in CONTRACTS.md (added by verifier).
- Confidence: high.
- Verification: confirmed (2026-12-29), with additions: rule rebuilt (57 of 60); PB23 r76, WF r101 and r310, the page's 91 / 89 and the ten explosion values read and recomputed; AC-09's formula gives the same five direct shares; 362 against 540 = +49 %; list of copied `Base` rows completed.

### R3-KZ-03 Vermisplicer primary: the module's Steadyslam and Tremor damage is wrong
- Severity: major. New.
- Spec location: data for 06 E-6.30 (`Module:Modular/data` `KitgunPrimary.Chamber.Vermisplicer.Damage`)
- Evidence: the module gives Steadyslam 5 / 6 / 10 / 12 = 33, the same as Brash, the lowest-damage grip, and Tremor 39. `W:Kitgun` rev 2697056 gives one offset list for both beam primaries (-4, -3, -2, +2, +4), which fits all five Gaze rows and Brash, Palmaris and Shrewd here, and makes Steadyslam **39** and Tremor **41**. GS P206, P207 has 39 and 41,
  with Toxin 13.5 and 14, Slash 11.5 and 12, exactly the rule. The module's Tremor row is the rule's Steadyslam row: one row was apparently skipped when the values were entered (they stand so in January 2021, rev 2180247). GD's range table has 118.18 % and 124.24 % of Brash, which is 39 / 33 and 41 / 33 (added by verifier; same author as GS).
- Effect: damage per tick 15.4 % too low with Steadyslam, 4.9 % with Tremor.
- Proposed correction: override IMP 6.5, PUN 7.5, SLA 11.5, TOX 13.5 (Steadyslam) and 7 / 8 / 12 / 14 (Tremor); report it on the wiki if the owner wishes.
- Confidence: high (two sources and the rule; no reading). It contradicts the current module, so the value is `inferred` and flagged. Test T-A reads it on the way.
- Verification: confirmed (2026-12-29): module rows, the offset list and GS P206, P207, Q, R read; the rule gives 39 and 41; -15.4 % and -4.9 % recomputed.

### R3-KZ-04 Tombfinger primary: the grip's charge bonus adds to fire-rate mods
- Severity: major. New.
- Spec location: 06 §5.3 E-6.4 (`CT = CT0 / (1 + ΣFR)` with CT0 from the grip), §11.1
- Evidence: (stated) GS H202 note: "Tombfinger Charge Time Grip Modifier. THE GRIP MODIFIER IS ADDITIVE TO FireRate MODS", with +0.6, +0.6, 0, -0.2727, -0.4286 and "Base ChargeTime 0.8"; its formula K142 is `BaseChargeTime/(1+FRMods+GripChargeModifier)`. `W:Kitgun` rev 2572408 has the column "Charge Rate Bonus" +59 %, +59 %, +0 %, -27 %, -43 % for the same
  grips. Unmodded this gives the page's 0.5, 0.5, 0.8, 1.1, 1.4 s. GS computes its five modifiers from the charge times (`0.8 / 0.5 - 1` and so on), so they are no separate evidence; the page's +59 % is (added by verifier). No current page says how it combines with mods.
- Effect (calculated): charge time with +60 % fire rate: Brash 0.364 s (spec 0.313), Tremor 0.683 s (spec 0.875); with +150 %: 0.258 (0.200) and 0.386 (0.560). Charge plus shot interval: the spec is 10 to 16 % too fast with Brash and Palmaris, and too slow by 10 to 15 % with Steadyslam and 20 to 30 % with Tremor.
- Proposed correction: `CT = 0.8 / max(0.1, 1 + ΣFR + g)`, g by grip as above. Only this chamber has a charge trigger, so nothing else changes.
- Confidence: medium (the author is explicit, but undated and without a reading; the page's word "bonus" fits). Test T-B.
- Verification: confirmed (2026-12-29) at medium confidence: note and formula read in GS (H202, K142), column read in rev 2572408; charge times and intervals recomputed (interval of the spec against the rule: -9 to -16 % with Brash and Palmaris, 0 with Shrewd, +10 to +15 % Steadyslam, +20 to +30 % Tremor). It is an inference by decisions.md §2.3, so flag it.

### R3-KZ-05 Pax Charge has no recharge rate and no reload bonus in the spec
- Severity: major. New. Answers the third part of OQ-617.
- Spec location: 06 §11.1 ("rate from the `04` catalogue"), §5.7 E-6.9; 04 §5.4 line 1366 ("no weapon damage"), which has no rate
- Evidence (stated): `W:Pax_Charge` §Notes: "Recharge rate is not affected by mods or abilities. Recharge rate depends on the chamber part": per second, primary / secondary: Catchmoon 5 / 50, Gaze 50 / 50, Rattleguts 50 / 50, Sporelacer 5 / 25, Tombfinger 50 / 50, Vermisplicer 50 / 25. "base recharge delay is equal to the reload time"; the arcane gives +50 % reload
  speed at rank 3 (12.5 % per rank), "stacking additively" with reload mods: 2.1 / 1.5 = 1.4 s. "Prevents the weapon from receiving benefit from reload-triggered mods or Arcanes". GD and GS give 5 for both Catchmoons and both Sporelacers and 50 elsewhere; the page is maintained and split by slot, so it wins.
  Kind of evidence (added by verifier, from the page's history): 50 for Tombfinger, Gaze and Rattleguts is **tested** on secondaries (rev 1933665, 2019-04-22, Rattleguts: 45 rounds in 0.9 s; rev 2014447, 2019-10-17, "Corrected recharge rate to tested numbers"). Until 2021 the page had 5 for Catchmoon, written before primary kitguns existed. The split by slot came with rev 2557600 (2022-10-30, no comment),
  which entered both 25s as "25?"; the question marks were dropped in March 2023 without a stated test.
- Effect (1.7 s loader, no mods): refill of an empty magazine: Tombfinger 1.593 s, Catchmoon primary 3.333 s (both equal to GS E185, E184), Catchmoon secondary 1.353 s, Vermisplicer secondary 2.853 s. Sustained damage against the normal reload: Catchmoon and Sporelacer primary (Tremor) -23 %, Vermisplicer secondary -12 %, the others -8 to +3 %.
- Proposed correction: a table of the twelve rates in 06 §11.1; with Pax Charge: style regenerate, δ0 = R0, RS + 0.125 · (rank + 1), n_regen / rate as in E-6.9, the infinite reserve, and no reload events for conditions.
- Confidence: high for the rule and the tested 50s, medium for Catchmoon secondary's 50, low to medium for the two 25s. Test T-C.
- Verification: corrected (2026-12-29): table, delay and additive rule confirmed on the page; refills and sustained changes recomputed (-23 %, -11.5 %, the rest -8 to +3 %, equal to GS E184, E185); the grep of 04 and 06 finds no rate. Corrected: the evidence behind the rates.

### R3-KZ-06 The parts module lacks children, counts and forced procs; the structure must come from `Weapons/data/modular`, with five traps
- Severity: major. Extends AC-09.
- Spec location: 06 §11.1 ("ForcedProcs = chamber values"), §9.1, §9.2 (E-6.24); 09 E-9.1
- Evidence: in `Module:Modular/data` only Catchmoon has `ForcedProcs`. `Module:Weapons/data/modular` has `ForcedProcs = { "Impact" }` on the direct hit of both Tombfingers too, and `W:Tombfinger` says "with a guaranteed Impact proc" (secondary; `W:Internal_Bleeding` names the primary's "direct hit"). The spec already has this proc by hand: 02 §4.7 line 781 lists "direct hit (... Tombfinger ...)", so only 06 E-6.30 misses it (corrected by verifier). Traps when the children are taken from there:
  1. **Sporelacer bomblets**: "split into 3 smaller bomblets", but the module has `Multishot = 1` on "Bomblet Impact", so E-6.24 yields one. It must be 3 on "Bomblet Impact"; "Bomblet Explosion" is its child and inherits the 3. Their impact reads 9 (tested: PB22 r66, 9 → 166 = 9 · 3.2 + 57 · 2.4). The row names no grip; the row above it, apparently the same gun, has Haymaker, so the grip offset (+204) does not seem to reach the bomblets. T-G checks it.
  2. **Gaze primary "Area of Effect"** repeats the beam's full damage. By E-6.24 it adds a second full instance per tick on the target. Whether the game does that is the open question of AC-117 (IGT-76); until it is answered the child must not count on the struck target.
  3. **Vermisplicer primary "Tendril"** (70 %) and the chains of Gaze secondary (0.2^n) never hit the main target ("Chain beams will not target an enemy that has already been hit by the primary beam"; for Gaze `W:Continuous_Weapon`: "Enemies cannot be targeted more than once in a single chain"): multi-target only.
  4. **Tombfinger primary** lists "Quick Shot Explosion" and "Charged Shot Explosion" as children of the same "Normal Attack". By E-6.24 every shot would fire both: with Tremor 116 + 108 + 490 = 714 instead of 224 or 606. The record needs two attacks, each with its own explosion (KZ-19) (added by verifier).
  5. **Sporelacer's direct hits** have `Reduction = 0` in this module; the parts module has 0.922 (primary) and 0.9 (secondary, a placeholder, KZ-13) (added by verifier).
- Effect: Tombfinger secondary, Haymaker, Splat: Impact procs per shot 0.056 without the forced proc, 1.056 with it, which decides Hemorrhage and Internal Bleeding builds; this only happens if the engine takes the procs from 06 alone. Gaze primary: factor 2. Bomblet impacts: factor 3. Tombfinger primary charged, Tremor: 714 / 606 = +18 %.
- Proposed correction: assemble = structure (attacks, parents, forced procs, radii, falloff) from `Module:Weapons/data/modular`, numbers from the rule of KZ-02, with an override table for the five points.
- Confidence: high for forced procs, bomblet count, chains and trap 4; the Gaze point is open.
- Verification: corrected (2026-12-29): both modules read field by field; E-6.24 read; 0.16 · 32/91 = 0.056 recomputed; PB22 r66 read (9 · 3.2 + 57 · 2.4 = 165.6, observed 166). The claim that the spec lacks Tombfinger's forced Impact was wrong; traps 4 and 5 added.

### R3-KZ-07 Exodia Contagion: only the direct hit has a damage value in our documents
- Severity: major. New (the register has only its buckets and copies; 04 knows that an embed and an explosion exist, §2.10 line 430, line 1818, EC-04-46 and EC-04-85, but gives neither damage, type nor count) (corrected by verifier).
- Spec location: 07 §9.9 ("an aim-glide attack outside the default plans"); 04 §2.14 row 155, §3.4, §5.4 line 1363, EC-04-92
- Evidence (stated, `W:Exodia_Contagion` §Mechanics, §Bugs):
  - direct hit "**2x** the zaw's damage", a third each Impact, Puncture and Slash (the page names a forced Impact for the embed's seconds and for the explosion, not for this hit; corrected by verifier);
  - embed "**1x** the zaw's damage ... 100% Blast", with a forced Impact proc "each second for 4 seconds, after which it explodes on the 5th second", if the target survives the hit;
  - explosion "**5x** the zaw's damage ... 100% Viral", 8 m, not affected by range mods, forced Impact (Ragdoll after 30 m);
  - "Weapon Stance affects the Explosion Damage Scaling": table below;
  - after 30 m the projectile's damage is increased by 0 / 100 / 200 / 300 % by rank plus `(combo level - 1) / 4`;
  - crit chance, crit multiplier and status from the zaw with its mods; flight speed from attack speed mods, not from the zaw's own speed;
  - CO multiplies on direct hits only, "Embed and explosion are unaffected"; physical mods raise only the direct hit; the stealth multiplier applies; the explosion is a heavy attack only while the player is in a heavy animation, and the heavy multiplier on the projectile was removed in 33.6.9;
  - one use per airborne phase (U30.5), after a bullet or double jump, while aim gliding.

| Explosion multiplier | Stances |
|---|---|
| 100 % | dagger without stance, Homing Fang, Stinging Thorn; Stalking Fan, Reaping Spiral; every polearm and staff case; machete, nikana, sword and rapier without stance; Tranquil Cleave; Vulpine Mask |
| 200 % | Pointed Wind; scythe without stance; hammer without stance; Sundering Weave; Decisive Judgement |
| 300 % | heavy blade without stance, Cleaving Whirlwind, Tempo Royale; Cyclone Kraken; Blind Justice; Crimson Dervish, Iron Phoenix, Swooping Falcon, Vengeful Revenant |
| 400 % | Rending Crane; Crushing Ruin, Shattering Storm |

- Effect: Dokrahm + Peye + Vargeet II Jai (301 damage, scythe) without mods or stance, below 30 m: direct 602, embed 4 × 301 = 1,204, explosion 301 · 5 · 2 = 3,010; together 4,816, eight times what our row gives.
- Proposed correction: three data attacks for zaws with this arcane, a stance table, an input "flew 30 m or more", and a plan "Contagion" that the user selects. Buckets: `two_bucket` for the direct hit, as now. The page speaks of "the projectile" there, and `W:Eclipse` says it "Applies twice on Exodia Contagion"; use the same for the explosion (`guess`).
- Added by verifier:
  - Second source for the multipliers: WF r433 (and RA38 r331) gives the contact hit 0.25 of the total ("Contact / totalDamage"), which is 2 / (2 + 1 + 5), the embed counted once and no stance factor.
  - The stance table is contested. An editor discovered the effect in April 2024 (rev 2616220); another reported in June 2024 that Contagion "deals 2x damage with Pointed Wind only" and more with a stanceless scythe (rev 2621063). On 2026-10-29 an anonymous edit removed the table ("Just tested it, exodia contagion damage does not change based upon the stance"); it was restored the same day ("It does
    indeed work for daggers, not for staffs tho", rev 2822322). The two scythe stances changed between 100 % and 300 / 400 % four times in 2026, Flailing Branch went from 300 % to 100 % with the restoring edit. The current table stands by decisions.md §2.1 (c).
  - The table is not arbitrary: 34 of its 35 rows equal the multiplier of the first hit of the neutral combo (`Module:Stances/data`) when that first input is a single strike, and 100 % when it is several strikes (for Rending Crane and Shattering Storm the 100 % slam after the strike is not counted). The one exception is the hammer without a stance (first hit 400 %, table 200 %).
    This is an observation that supports the table, not a rule to implement; the page dropped an earlier "first hit" statement because it failed for Homing Fang, which has several strikes.
- Not stated: whether the first damage of the embed coincides with the hit (4 or 5 ticks); whether the 30 m bonus also raises the explosion and the embed; whether the stance factor multiplies the 5x or is contained in it. Test T-D.
- Confidence: high for the attacks and multipliers, medium for the stance table, low for the three open points.
- Verification: corrected (2026-12-29): every bullet and all 35 table rows compared with the page; 602 + 1,204 + 3,010 = 4,816 = 8.0 × 602 recomputed. Corrected: what our documents already hold, and the forced proc of the direct hit; added: second source, history of the stance table.

### R3-KZ-08 Eclipse does not raise Catchmoon
- Severity: major. New.
- Spec location: 04 §3.1 (line 797, "all weapons of the caster"), §5.6
- Evidence (stated): `W:Catchmoon` §Bugs: "Catchmoon Kitguns are not affected by the damage buff from Eclipse, but Pax Seeker's projectiles are affected normally." The line stood there in November 2020 (rev 2173351) and stands today; no patch note on the page says it was fixed. `W:Eclipse` has no such exception.
- Effect: the spec is ×3.00 too high on Mirage at 100 % Strength, ×1.30 with the subsumed ability.
- Proposed correction: G_F without Eclipse for both Catchmoon chambers, as a `known_bug` that the user can switch off (decisions.md §2.1 (b): the weapon's page beats the general text).
- Confidence: medium (old bug note, no numbers; it is older than the present form of Eclipse and names no slot). Test T-E.
- Verification: confirmed (2026-12-29) at medium confidence: line read today and in rev 2173351 (2020-11-25); no kitgun or Catchmoon entry in `W:Eclipse`; no fix in the page's patch list or by a search of the wiki; factors 3.00 and 1.30 follow from 04 line 797.

### R3-KZ-09 Vermisplicer secondary: is 25 % the status chance of one tendril or of all five?
- Severity: major if the guide is right. New. UNVERIFIED.
- Spec location: 06 E-6.30 (SC0), 02 §4.6
- Evidence: the module has `StatusChance = 0.25` with `Multishot = 5`, which our convention reads per pellet; `W:Kitgun` rev 2697056 lists 25 % without comment. GS A238 note: "DIVIDED BY THE 5 INNATE MULTISHOT IN ARSENAL (Secondary Only)", so the arsenal showed 5 % per tendril. GS itself then calculates with 25 % for the whole gun.
- Effect: status procs per second five times too many if the guide is right (5 % per tendril).
- Proposed correction: keep the wiki's 25 %, flag it, offer 5 %. One look at the arsenal settles it.
- Confidence: low. Test T-F.
- Verification: confirmed (2026-12-29) as an open question, not as an error of the spec: note and formulas read in GS (A238, C238 to H238: 17 to 39 % without a division), module and rev 2697056 read. GS N212 to N216 = 70 to 90 also agrees with five tendrils of 14 to 18 damage.

### R3-KZ-10 "Pax and Residual (kitgun) arcanes: no weapon damage" is not true
- Severity: minor (all need a kill).
- Spec location: 04 §5.4, line 1366
- Evidence (stated): (a) **Pax Bolt** "On Headshot Kill: +7.5%/30% Ability Efficiency and +7.5%/30% Ability Strength on the next Ability used within 4s", "additive with other mods"; channelled abilities keep it. It raises Roar, Eclipse, Xata's Whisper and the like. (b) **Pax Seeker**: 4 projectiles, half Puncture, half Slash, forced Impact, the gun's status
  mods, aimed at heads (no head bonus on Catchmoon); damage `k · [B · (1 + damage bonuses) · (1 + multishot bonuses)] + N` with k = 2 for Gaze, Rattleguts and Tombfinger, k = 1 for Catchmoon, B = chamber base, plus N inside the bracket for Gaze and Rattleguts (`W:Pax_Seeker` §Notes; its caveat: none for Sporelacer and Vermisplicer). (c) The four **Residual** zones deal fixed damage (2.2). The B of Tombfinger is supported by U24.0.2, "Increased Damage from 80 to 84" (added by verifier).
- Effect: Roar at 100 % Strength ×1.50, with Pax Bolt ×1.65: +10 % damage. Tombfinger Haymaker with +220 % damage and +120 % multishot, if B = 84: 2 · 84 · 3.2 · 2.2 + 48 = 1,231 per projectile.
- Proposed correction: Pax Bolt as a user switch "next cast +0.30 Strength" (off by default); Pax Seeker and the zones listed as multi-target effects outside the default metric, not as "no damage".
- Confidence: high for (a) and (c), medium for (b) (what "Barrel Base Damage" contains is not said).
- Verification: confirmed (2026-12-29): the three pages, `Module:Arcane/data` and 04 line 1366 read; formula transcribed correctly; 1,231 and +10 % recomputed. For Gaze and Rattleguts the formula adds N twice, inside and outside the bracket, as written on the page.

### R3-KZ-11 Catchmoon's forced Impact ends at 9 m, not 10 m
- Severity: minor. Spec location: 02 §4.7 line 781 ("Catchmoon within 10 m").
- Evidence (stated): `W:Catchmoon` intro: "a guaranteed Impact proc against enemies within 9 meters"; `W:Weapons/Passives`: "within 9m". Only the tip list of `W:Hemorrhage` says "within 10 meters". `W:Catchmoon` §Tips: projectile speed mods "also increase the distance".
- Effect: only for a target between 9 and 10 m: a guaranteed proc or none.
- Proposed correction: 9 m, both slots, times the projectile speed factor. Confidence: high.
- Verification: confirmed (2026-12-29): both pages read; `W:Stagger` and `W:Damage/Impact_Damage` also list "Catchmoon Kitguns (within 9m)"; 02 line 781 has 10 m. The module lists the proc without a distance.

### R3-KZ-12 Rattleguts holds 67 rounds with a 1.7 s loader, not 64
- Severity: minor. Spec location: data for 06 E-6.30 (`Magazine.High`).
- Evidence: the module has 64 in both slots, in every revision I opened since 2021. `W:Kitgun` rev 2697056 lists 67 for all five loaders of the tier (Deepbreath, Bashrack, Splat, Sparkfire, Ramflare), GS E222 has 67. `W:Pax_Charge` had it in 2019 in the edit that brought "tested numbers": "needs ~2.47 seconds in total to fully recharge the magazine of 67 ammo" (rev 2014447; 1.7 / 1.5 + 67 / 50 = 2.473) (added by verifier).
- Effect: sustained damage 0.4 to 1.4 % low; magazine mods scale it.
- Proposed correction: 67, flagged. Confidence: medium to high (three older sources against the maintained module). Test T-A reads it.
- Verification: confirmed (2026-12-29): module 64 in both slots in 2021 and today; the other sources read; +0.4 to +1.4 % recomputed.

### R3-KZ-13 Distance: Sporelacer secondary's direct hit does not seem to fall off
- Severity: minor. Spec location: 06 §8, §11.1.
- Evidence: the module gives 13 to 26 m with `Reduction = 0.9 -- TODO: Unknown falloff reduction`, `W:Sporelacer` "from 100% to ?%". The sheets say "Listed Falloff as no effect" for the direct hit (RA31.1 r141, repeated to RA38 r235); GD says "Only the direct-hit damage seems to fall off at long range", without separating the slots.
- Effect: at 26 m the module's value would leave 10 % of the direct hit.
- Proposed correction: no falloff, flagged; for the primary the page's 7.8 % at 16 m. Falloff distances of both Catchmoons and both Sporelacers scale with projectile speed (pages). Confidence: low to medium. Test T-G.
- Verification: confirmed (2026-12-29), low confidence: module comment, page and sheet rows read (also WF r311, today's list). The sheet's words stand in a list about Condition Overload and could mean only that the CO part ignores falloff, which the same list says of every adding attack (r4). For the primary the falloff is tested (127 to 10, rev 2631856).

### R3-KZ-14 Primary Compression on kitguns (answers OQ-1014 of document 10)
- Severity: minor (the rules of document 10 already lead there, but as `inferred`).
- Spec location: 10 §3.6 and rows at lines 588, 1157, 1222, 1284.
- Evidence (listed, `W:Primary_Compression` table): Sporelacer "Primary Fire + AoE" 100 %, Multiplicative, Snapshot, 2.1 m, +168 %, "Shotguns cannot equip mod" (Primed Firestorm); Tombfinger "Primary Fire Fully Charged + AoE" 100 %, Multiplicative, Snapshot, 6.2 m, +496 %, +714.24 % with Primed Firestorm, "UI incorrectly shows the compression factor from the
  uncharged + AoE"; Gaze "Primary Fire + AoE" 0 %, "Doesn't Work". The quick shot has no row; the WFCD tab from before 43.0.5 has it at "100% / 365%" (aimed / aimed during a charged shot).
- Effect: Tombfinger full charge ×5.96 at rank 5 (0.8 · 6.2 m = 4.96 m).
- Proposed correction: record level `listed` for the three rows; quick shot 100 % on its own 1.7 m (+136 %), `inferred`. The bonus applies to direct hit and explosion ("Primary Fire ... + AoE"). Ammo efficiency is granted on Gaze too ("always granted based on radius lost"). Confidence: high for the three rows, medium for the quick shot.
- Verification: confirmed (2026-12-29): the three rows and the notes read; 0.8 · 6.2 = 4.96 and 7.1424 recomputed; WF *Compression* r75 (Sporelacer) and r80 (Tombfinger, one row, 100 %, Snapshot) agree. The old tab's 365 % is 6.2 / 1.7, the radius of the other shot; the current tab has no such split.

### R3-KZ-15 Exodia Epidemic: the page settles its buckets
- Severity: minor. Spec location: 04 §3.4 M3; 10 line 406 (`single_bucket`, `guess`, "no statement found"); register AC-93 ("no statement found"; added by verifier).
- Evidence (stated, `W:Exodia_Epidemic` §Notes). Two attacks: (a) the wave, 10 Blast, 0 % crit, 0 % status, "unaffected by most modded Damage increases", "Multiplicative damage scaling when Condition Overload and Universal Damage Bonuses are combined", no combo; (b) the explosion after about 31 m, "~30% damage", all Viral, crit and status of the zaw, melee mods
  apply, "scales additively with Universal Damage Bonuses", no combo, no CO, elemental mods "have no effect".
- Effect: both small: a 301 zaw's explosion deals 90 before mods, once per bullet jump. With Pressure Point +120 % and Arcane Arachne +150 % the wave deals 25 (universal only), not 37.
- Proposed correction: explosion `single_bucket`, now `stated`, CO `none`, element mods off; wave `universal_only`, CO `multiplying`. The page is marked as needing an update. Confidence: medium.
- Verification: confirmed (2026-12-29): both attacks read on the page; 90, 25 and 37 recomputed. The page's sentence that the effect "does not add damage to weapons via Condition Overload" is about its suspend effect not counting as a status, not about the wave's own damage. Flat bonuses (Arcane Avenger, Proton Snap) do apply to the wave, against its 0 % base.

### R3-KZ-16 Zaw slides, walls and slams: the class rules are right, except the slam type of polearms and the proc of hammers
- Severity: minor. Spec location: 07 §9.9 (OQ-719), §9.2, §9.3.
- Evidence: (a) the module's `Slide = 2.142857`, `Wall = 3 ...` are leftovers: the revision of 2018-12-09 (1865596), before Update 26 rebuilt melee and tripled zaw damage, already holds the same numbers (Balla), and rev 2054078 (2020-01-20, "trying to enter U26 zaw stats change") changed only damage and the two-handed factor. The current per-class table of
  `W:Melee` §Wall Attack agrees with the class combos on nine of the ten zaw classes in 2.3 and with the module on none of the one-handed 4x values. ZC, a list from before Update 26, has the same slide numbers (2.143 for daggers, 2.222 for polearms, 3 for machetes) (added by verifier). (Sword: page 2.0x, stance data 300 %: a wiki conflict that is not about zaws.) (b) All 112 non-zaw weapons of the ten classes have slams of exactly 2x and 3x, 93 with 10 % status.
  (c) The normal slam is **Blast, not Impact**, on 9 of 15 polearms, and the forced proc of 14 of 16 hammers is **Knockdown**, not Impact. No page says which a zaw has; `W:Melee` calls Impact typical.
- Effect: (a) none, the spec's decision stands: the module would give 214 % against 200 % (Balla dagger), 300 % against 200 % (Cyath, Kronsh, Rabvee machetes). (c) only the type and proc of a slam.
- Proposed correction: remove UNVERIFIED from the slide decision; let the slam proc of a Rabvee hammer be Knockdown; keep Impact for polearm zaws, flagged. Confidence: high for (a) and (b), low for (c). Test T-H.
- Verification: confirmed (2026-12-29): revisions 1865596 and 2054078 dated through the API, the module of 2021 and today read; slides, walls and all slam counts rebuilt from the two modules (112 weapons, 2.0x and 3.0x without exception, 93 normal and 91 heavy slams at 10 %).

### R3-KZ-17 Two-handed zaws: is the factor applied to grip and link too?
- Severity: minor. Spec location: 07 §9.9 E-7.42.
- Evidence: `W:Zaw` §Final Stats: "calculated by adding values of the Strike, Grip, and Link ... the Damage value is further multiplied by a factor"; the module's code does the same. ZS computes `2-H base + grip + link`, with the two-handed bases of the Update 26 patch note (244, 248, 250, 252, 230, 262, 286); the page's factors are these numbers divided by the one-handed ones, so they
  carry no information of their own about grip and link. Also: the patch note says Plague Keewar 309 and 262 and Dokrahm 308 and 286, page and module 306 (260.1) and 309 (287.4).
  Added by verifier: (1) ZC prints finished zaws from before Update 26; in its 512 two-handed rows the damage is 1.18 · (strike + grip + link), within 0.05 for 448 rows and within 0.6 for the 64 of Mewan, e.g. Cyath + Kroostra + Ruhang II 134.5 = 1.18 · (72 + 14 + 28), so the factor then covered grip and link, as the page says now. (2) With the page's two-decimal factors the patch note's pairs fit each other when
  truncated (0.85 · 309 = 262.65, 0.93 · 308 = 286.44), while 306 and 309 do not give 262 and 286. So the patch note's 309 (Keewar) and 308 (Dokrahm) may be the true strikes; page and module agree on 306 and 309 and stay the default, flagged (difference 1.0 % and 0.3 %).
- Effect: largest with Shtung and a Ruhang II link (+56): +1.4 to +1.7 % on polearms and hammer, -0.7 % on Dokrahm, -3.2 % on Plague Keewar if the patch base is right. With the usual fast parts (-8) below 0.5 %.
- Proposed correction: keep the page (it has the final say), note the alternative. Confidence: medium to high for the factor on the whole sum, medium for the two strikes. Test T-I.
- Verification: confirmed (2026-12-29): page, patch note and ZS formulas read; differences recomputed for eight strikes (+1.4 to +1.7 %, Dokrahm -0.75 %, Keewar -3.2 %; at -12 all below 1 %); ZC downloaded and fitted by script.

### R3-KZ-18 Full stats come at rank 30, not with gilding
- Severity: minor. Spec location: 09 §2.2 ("gilding ... assumed installed"); register AC-198 (a).
- Evidence (stated): Update 32: "Instead of upon Gilding, modular weapons will now have their full stats available upon ranking up to Level 30" (`W:Kitgun`, `W:Zaw` §Patch History). PB22's readings of ungilded guns (Tombfinger 75 instead of 116, Catchmoon 420 instead of 460) were taken before that, in February 2022.
- Effect: none for a gun of rank 30.
- Proposed correction: state "rank 30" as the assumption and drop the ungilded rule from AC-198. Confidence: high.
- Verification: confirmed (2026-12-29): patch text read on both pages; PB22 Primaries r110 and Secondaries r13 read (75 and 420; the sheet names Update 31.1.0).

### R3-KZ-19 Tombfinger primary: quick and charged shots split the direct hit differently
- Severity: minor. New. Spec location: 06 §11.1; `audit-2026-12-ranged.md` AUD-RG-02 ("with the same direct hit"), the finding behind AC-09, which itself names the two variants without a split (corrected by verifier).
- Evidence: (tested) PB23 Primaries r132, r133, Palmaris: uncharged **16 Impact, 14 Puncture, 13 Radiation**, charged **32.5 Impact, 10.5 Radiation**, both 43. `W:Tombfinger`: fully charged projectiles are "without any Puncture damage"; "the only change to the projectile is damage distribution". The module stores only the charged split, although `Tombfinger/Table` says "Data for the Quick
  Shot Damage only". Without a grip (derived) the quick hit is 21 / 19 / 18 and the charged one 40 / 0 / 18.
- Effect: total equal; Impact share 37 % instead of 76 %, Puncture 33 % instead of 0, which changes procs and physical mods.
- Proposed correction: two direct attacks with the splits of record 2.2.9. Confidence: high.
- Verification: corrected (2026-12-29): PB23 r132 and r133 read; their unmodded damage on the target (36 and 38) equals the splits with the Radiation halved, and 250 and 259 were observed with mods; 37 %, 76 % and 33 % recomputed. Corrected: where the quoted words stand.

### 3.1 OQ-617, point by point

| Point | Answer |
|---|---|
| Are loader offsets added on every chamber? | **Answered: yes.** Three patch notes removed the exceptions, and each corrected value is chamber + loader: U24.4.4 Thunderdrum on Catchmoon "13% to 17%" crit (21 - 4) and "35% to 28%" status (21 + 7); U24.2 Killstream on Catchmoon status "11 to 13%" (21 - 8); U24.2 Splat on Gaze "1.9 to 1.7 secs". `W:Kitgun` rev 2697056 lists the finished values for all 20 loaders and four chamber groups; GS rows 229 to 240 agree. PB23 shows the crit multiplier 3.0 for Sporelacer secondary and 2.0 for the primary |
| Are Sporelacer and Tombfinger split? | **Answered: yes** (AC-09, KZ-02, KZ-19) |
| Pax Charge recharge rate? | **Answered: table by chamber and slot** (KZ-05) |
| New: how do grips combine? | Damage: added per attack and spread over its types (KZ-02). Fire rate: looked up per chamber and grip (beams: constant, KZ-01). Charge: adds to fire-rate mods (KZ-04, medium) |

**Verified (2026-12-29):** row 1 confirmed (three patch notes read; the module's 20 loaders reproduce the 80 finished rows of rev 2697056 by script, except the crit multiplier of Sporelacer secondary, see 2.1, and the 67 rounds of KZ-12). Row 2 confirmed. Row 3 corrected: the table exists, but the two 25s and Catchmoon secondary's 50 have no test behind them (KZ-05). Row 4 confirmed, charge as an inference.

### 3.2 OQ-719, point by point

| Point | Answer |
|---|---|
| Slam and heavy slam size | **Answered by the general rule**: "Slam attacks deal 2x weapon damage (3x for Heavy Slams)" (`W:Melee` §Slam Attack), true for all 112 weapons of the zaw classes. No page prints a zaw's slam |
| Slam status, crit, falloff | 10 % status is the usual value (93 of 112), not a rule: **assumed**. Crit = the weapon's own (110 of 112 normal slams): assumed. Falloff 100 to 50 % and 70 %: stated for all |
| Slam type and proc | **Open for polearm and hammer zaws** (KZ-16, T-H). Lifted on heavy slams: stated for all; the U26.1.3 note confirms it for zaws |
| Slide | **Answered: class combo** (KZ-16); the module's number predates Update 26 |
| Wall | **Answered: class combo**, same reason |
| Wind-up | **Inferred, high confidence**: no source gives a zaw's, but each class has one value on all or nearly all of its weapons (nine classes: 95 of 96 weapons have the class value; hammer 13 of 16), and it is the value of table 9-A. T-H checks it |

**Verified (2026-12-29):** all six rows confirmed against `W:Melee` §Slam Attack and §Heavy Attack, the two modules and 07 §9.1, §9.9. "Crit = the weapon's own" is true for 110 of 112; 0.5 and 0.7 at the edge without exception. `W:Melee` adds that the radius grows with the height of the fall to 150 %, which changes the falloff at a given distance (added by verifier).

## 4. In-game tests

General setup unless stated: gilded, rank 30, no mods, Simulacrum, unarmoured target neutral to the types used, body shots, non-crit numbers. T-A, T-F and T-I need only the arsenal or the build preview at Rude Zuud and Hok, which shows parts one does not own (`W:Kitgun` §Building, `W:Zaw` §Forging).

### T-A Fire rate, damage and magazine of beam kitguns and Rattleguts (KZ-01, KZ-03, KZ-12)

- Status: **needed** for the primary beams; a check for the rest
- Settles: R3-KZ-01, R3-KZ-03, R3-KZ-12
- Impact: factor 1.5 on Gaze and Vermisplicer primary (8 or 12 ticks per second)
- Setup: preview Gaze and Vermisplicer, primary and secondary, with two grips each (Vermisplicer primary with Steadyslam and Tremor), loader Splat; then Rattleguts with Splat. Read fire rate, damage, magazine.
- Expected:
  - primaries 8.0 (page until 2025, guide) or 12.0 (module until 2026-12-02); secondaries 12.0; never 16 to 40
  - Vermisplicer primary 39 and 41 (rule, guide); 33 and 39 (module)
  - Rattleguts 67 (page until 2025, guide); 64 (module)
- Source: R3-KZ-01, -03, -12
- Result:

### T-B Tombfinger's charge time with fire-rate mods

- Status: **needed**: no current page states it
- Settles: R3-KZ-04
- Impact: 10 to 30 % on the shot interval of charged shots
- Setup: Tombfinger primary with Tremor and with Brash; Speed Trigger (+60 %). Read the charge time in the arsenal, or film ten charged shots.
- Expected:
  - Tremor 0.68 s, Brash 0.36 s (grip adds to mods)
  - Tremor 0.88 s, Brash 0.31 s (spec)
- Source: GS H202; `W:Kitgun` rev 2572408
- Result:

### T-C Pax Charge recharge on secondary Catchmoon, Sporelacer and Vermisplicer

- Status: a check: `W:Pax_Charge` has a row; an older guide disagrees
- Settles: R3-KZ-05
- Impact: refill 1.35 or 3.33 s on Catchmoon secondary
- Setup: rank 3 Pax Charge, 1.7 s loader (delay 1.13 s), empty the magazine, time the refill.
- Expected:
  - Catchmoon 1.35 s, Sporelacer 1.57 s, Vermisplicer 2.85 s (page)
  - 3.33 s, 3.33 s, 1.99 s (guide)
- Source: `W:Pax_Charge`; GD
- Result:

### T-D The parts of Exodia Contagion

- Status: **needed** for the three open points of KZ-07
- Settles: R3-KZ-07
- Impact: up to factor 4 (30 m) and 4 (stance) on the explosion
- Setup: any zaw of known damage B; rank 3 arcane; a target that survives, hit in the body. (a) Under 30 m, no stance; note every number until the explosion. (b) The same from beyond 30 m. (c) (a) with a 200 % or 400 % stance (e.g. dagger with Pointed Wind). (d) (a) with Arcane Arachne or Vigorous Swap and Pressure Point.
- Expected:
  - (a) 2B, then 4 or 5 times B, then 5B times the no-stance factor of the class
  - (b) direct 8B; explosion ×4 or unchanged; embed ×4 or unchanged
  - (c) explosion 10B (factor on top of 5x) or another value; 5B if stances do nothing, as one editor reported; for a staff with Flailing Branch 5B (table) or 15B (table until October 2026) (added by verifier)
  - (d) explosion with both bonuses multiplied (two buckets) or added
- Source: `W:Exodia_Contagion`
- Result:

### T-E Eclipse on Catchmoon

- Status: a check of an old bug note
- Settles: R3-KZ-08
- Impact: factor 3
- Setup: Mirage, Solar Eclipse; Catchmoon primary and secondary, one shot with and one without.
- Expected: same number (page); ×3 at 100 % Strength (spec)
- Source: `W:Catchmoon` §Bugs
- Result:

### T-F Status chance of Vermisplicer secondary

- Status: **needed**
- Settles: R3-KZ-09
- Impact: factor 5 on procs
- Setup: preview Vermisplicer with any secondary grip and a neutral loader (Slap); read status chance.
- Expected: 25 % (module) or 5 % (guide)
- Source: GS A238
- Result:

### T-G Sporelacer secondary: falloff and bomblets

- Status: **needed**: the page has "?%", and nobody states the bomblet explosion
- Settles: R3-KZ-13, open point 1
- Impact: up to factor 10 on the direct hit at 26 m; an unknown share of close-range damage
- Setup: Sporelacer with Haymaker and with Ramble. (a) Direct hit at 5 m and at 26 m or more. (b) Shoot the ground at a target's feet and list all numbers. (c) The same on a target weak to Toxin, to see the type of the 9 (added by verifier).
- Expected:
  - (a) 261 at both (sheets); 26 at 26 m (module)
  - (b) one 403 (Haymaker) or 151 (Ramble), up to three 9s, up to three equal unknown numbers; do they change with the grip?
- Source: RA31.1 r141; `W:Sporelacer`
- Result:

### T-H Slams, wind-up and slide of a zaw

- Status: a check, except the slam type of polearms and hammers (**needed**)
- Settles: R3-KZ-16, OQ-719
- Impact: type and proc of slams; the rest confirms rules
- Setup: Balla + Peye + Jai as a dagger (216 damage), any polearm zaw, Rabvee as a hammer. Slam and heavy slam at a target's feet; slide; film one heavy attack at normal speed.
- Expected:
  - dagger: slam 432, heavy slam 648 at combo 1; slide 432 (class combo), not 463 (module)
  - polearm slam: Impact or Blast; hammer slam: knockdown or stagger
  - wind-up 0.4 s dagger, 0.9 s polearm, 1.2 s hammer
- Source: `Module:Stances/data`; `Module:Weapons/data/melee`
- Result:

### T-I Does the two-handed factor reach grip and link? And Rattleguts Palmaris

- Status: **needed** (small)
- Settles: R3-KZ-17
- Impact: up to 1.7 %; 3 % on Plague Keewar
- Setup: preview Dehtat + Shtung + Ruhang II; Plague Keewar + Jayap + Ruhang II; Rattleguts with Palmaris.
- Expected: Dehtat 305 (page) or 300 (sheet); Plague Keewar 284 (page), 286 (page's rule with the patch note's 309) or 290 (sheet); Rattleguts 17.5, 18.0 or 18.1
- Source: `W:Zaw` §Final Stats; ZS; ZC
- Result:

Existing tests that also settle points here: IGT-63 (Tombfinger, a check), IGT-66 (how often bouncing shots explode on one target: Sporelacer primary, 1 to 3 explosions), IGT-76 (beam and blast: Gaze primary).

## 5. Checked and found correct

**Finished weapons, recomputed with python3 from the parts.** For kitguns the comparison values are arsenal values typed into PB23 by the tester ("Impact" ... "Radiation", "Crit Multiplier"). For zaws no source prints a finished weapon with today's damage (`W:Zaw_Stats` is generated from the module, ZC is from before Update 26); the only comparison is ZS, which calculates from its own copy of the parts, so it is weaker.

| Weapon | From the parts | Elsewhere | Difference |
|---|---|---|---|
| Catchmoon + Lovetap + Flutterfire (secondary) | IMP 140, HEA 218 = 358 | PB23 r24: 140, 218 = 358 | 0 |
| Catchmoon + Brash + Stitch (primary) | IMP 37, HEA 73 = 110 | PB23 r30: 110 | 0 |
| Tombfinger + Palmaris + Arcroid, quick / charged, direct | 16 / 14 / 13; 32.5 / 10.5 | PB23 r132, r133: the same | 0 (the quick base was read from this row; the charged one was not) |
| Tombfinger + Lovetap + Zipneedle (secondary), direct | 24 / 17 / 26 = 67 | PB23 r76: 24, 17, 26 | 0 |
| Sporelacer + Haymaker + Macro Thymoid (secondary), direct | 261, CM 3.0 | PB23 r67: 261, 3.0; seen on a target: 261 (PB22 r65) | 0 |
| Sporelacer + Tremor + Macro Thymoid (primary), direct | 127, CM 2.0 | PB23 r119: 127, 2.0 | 0 |
| Cyath + Peye + Ekwana II Jai (machete), damage x speed x mean crit | 222 · 1.083 · 1.10 = 264.47 | ZS S37 264.469 | 0.00 % |
| Dokrahm + Peye + Ekwana II Jai (scythe) | 301 · 1.166 · 1.10 = 386.06 | ZS S50 384.78 | +0.33 % (309 or 308, KZ-17) |
| Plague Kripath + Seekalla + Ekwana II Jai (polearm) | 221.4 · 1.116 · 1.168 = 288.59 | ZS S42 289.374 | -0.27 % (factor on the link, KZ-17) |
| Sepfahn + Peye + Ekwana II Jai (nikana) | 218 · 1.083 · 1.12 = 264.43 | ZS S55 264.425 | 0.00 % |

**Verified (2026-12-29):** confirmed. All ten rows recomputed and the sheet cells opened. In PB23 the base values are typed in, but the readings beside them on an Infested Charger agree with them (358 with Heat x1.25 gives 414, observed 414; Tombfinger 36 and 38), so the comparison is more than a copy. The zaw rows compare two calculations and prove only that the parts agree.

**Rules of the spec that hold.**

- Loader offsets additive, reload replaced, magazine by tier (3.1). Grips change beam range, not the tick rate, as 06 §11.1 says in words.
- CO rows 17, 71, 77, 107, 136, 137, 144 and 155 of 04 §2.14 agree with the page and with the sheets. For Exodia Contagion an older Rainy tab says "Adds" (31.2.0 r240), the newer ones and WF r433 "Multiplies"; the page says multiplying. Rows without a tested number: Gaze, Rattleguts, Vermisplicer (`adding`, from the Testing page's ticks; WF names Gaze second-hand).
- 1x headshots of Catchmoon and of both Sporelacer direct hits (register AC-161); radial rules for the explosions.
- Zaw: class by strike and hand (all 110 strike and grip pairs agree with the table of `W:Zaw` §Zaw Combos), equal split on the two Plague strikes (module code), base values of 07 table TV-07-07 recomputed.
- Table 9-A's wind-ups for the ten zaw classes; `ComboDur` 5 s on all but three of the 112 class weapons.
- **Verified (2026-12-29):** confirmed: CO rows compared with 04, `W:Condition_Overload_(Mechanic)` L243 to L507, the Testing page L1213 to L1235 (its column "Tested by the community?" is ticked for all twelve chambers, no numbers) and the sheets; TV-07-07 recomputed (216, 289.85, 300); dispositions 1.2 on all 23 records. `W:Sporelacer` rev 2757746 (2026-04-03) removed the word "multiplicative" with the comment "galvanized CO is additive on direct hit", naming no slot; the CO page, maintained later, keeps multiplying for the primary and adding for the secondary, as do the readings.
- Kitgun rivens use the pistol column and zaw rivens the melee column; all dispositions are 1.2 (module, U44).
- 09: the Class "Launcher" of Tombfinger primary must still accept rifle mods ("Uses Rifle mods", `W:Tombfinger`); Catchmoon and Sporelacer primary "Uses Shotgun mods". 09 §3.1 does so: its table maps Primary / Launcher to the chain Primary, Rifle, Assault Rifle (line 377; checked by verifier).

## 6. Open points

1. **Damage of Sporelacer's bomblet explosions.** Not on the page, in the module (0) or in a sheet. WF r312 and RA38 r236 assume "bomblet damage is ~1/10 of normal contact dmg"; their percentages come from 32.4, 46 and 66.4 (Ulnaris, Lovetap, Haymaker), a tenth of direct hit plus explosion, so they mean the whole bomblet and let it grow with the grip (corrected by verifier). It is an assumption, not a reading. T-G. Until then: 0 and a warning, not a guess.
2. How many of Sporelacer secondary's four explosions reach one target (GS assumes 2 of 4) and how often the primary's bounces do: IGT-66.
3. Beam start value and ramp of the four beam kitguns: no page gives one; the default 20 % applies. The guide only says "damage-ramping".
4. Gaze primary: beam and sphere on one target: IGT-76.
5. The three points of Exodia Contagion in KZ-07: T-D.
6. Primary beams 8 or 12 ticks per second: T-A. This is the largest number still open.
7. Vermisplicer secondary's status chance: T-F.
8. The CO page lists 18 for Tombfinger secondary's direct hit; the rule gives 19 with Gibber, the smallest grip. No grip is named. Without effect (100 %, multiplying).
9. `W:Kitgun` rev 2697056 gives Rattleguts Gibber 12.0 shots per second, module and GS 11: I keep 11.
10. Whether Pax Bolt's Strength applies twice from two kitguns (GD says so, with a forum link; not verified).
11. Zaw range and follow-through: `W:Zaw` lists ranges and asks for follow-through ("Include blocking angle and follow through stats"). The other weapons of the ten classes have one value per class in `Module:Weapons/data/melee`: dagger 0.9; machete, rapier, nikana 0.7; scythe, sword, polearm, heavy blade 0.6; staff 0.5; hammer 0.4 (14 of 16) (added by verifier). For zaws that is an inference, as
    with the wind-up. It matters only for several targets and Blood Gambit copies (`FollowThrough^i`, register AC-45).
12. (added by verifier) The spec lets the page beat the module where they differ. For the values of KZ-03 and KZ-12 the page's own table is gone since September 2025, so our corrections rest on an older revision against the current module: keep the module value beside each correction in the data.

**Verified (2026-12-29):** points 1 and 11 corrected, 12 added. Point 8 recomputed: the rule's direct hit is 19 with Gibber and 43 without a grip; the Radiation part without a grip is 18, a possible origin of the page's number. Point 9 read on both sides (12.0000 in rev 2697056; 11 in GS H212 and the module). Point 10 not checked: the forum is not cached.

## Refuted during verification

No finding was refuted as a whole. These statements of the first pass were, and are corrected in place:

- "`FireRate` now holds the beam range since 2026-12-02" (KZ-01, title and evidence): it has held the range since at least June 2020, with the comment "actually beam range"; only between 2026-06-22 and 2026-12-02 did it hold 12.
- "Exodia Contagion: only the direct hit exists in our documents" (KZ-07): 04 names the embed and the explosion in four places; what is missing is their damage, type and count.
- "The spec lacks Tombfinger's forced Impact" (implied by KZ-06): 02 §4.7 line 781 lists it.
- "Residual Viremia has 20 % status chance" and "Malodor is unmodded" (2.2, arcane table): the pages say otherwise.
- "The sheets' 1/10 for Sporelacer's bomblets means the impact only" (open point 1): it means the whole bomblet, a tenth of direct hit plus explosion.
- "Bomblet impact: 9 Impact" (2.2.8): the type is not known.
- "Auto-aimed tendrils hit the body", as the whole rule (2.2.12): tendrils can headshot when aimed above the target.
- "Follow-through is stated nowhere" (open point 11): the class values are in the module.
- "Contagion's direct hit has a forced Impact" (KZ-07): the page says so only of the embed and the explosion.
- The words "with the same direct hit" are not in register AC-09 but in AUD-RG-02 (KZ-19).
- Gaze secondary's range of 40 / 37 / 24 / 21 m as the value to use (2.2.4): the page's numbers are the default by decisions.md §2.3.

## Verification

One pass on 2026-12-29 by a second agent, against spec commit `0298af3`.

**By script** (own code, not the researcher's):

| What | Rows | Differences |
|---|---|---|
| Loaders against the parts module, both slots | 20 | only the 67 of KZ-12 |
| Parts against the finished rows of `W:Kitgun` rev 2697056 | 80 | the 67, and 2.0x for Sporelacer secondary (module, PB23 and GS: 3.0x) |
| Grip rows: rule against file, rule against module, fire rate, charge time, range | 60 | 0 against the rule; 3 against the module, as stated; 4 ranges changed to the page's values |
| Crit, multiplier and status before the loader | 12 | 0 |
| Pre-built guns against the parts | 1,200 | 380 on fire rate, as stated; also 20 on range (Gaze with Ulnaris, 29 against 30) and 100 on multishot (Vermisplicer secondary 1 against 5) |
| Zaw grips and links | 26 | 0 |
| Strikes, hand rows with class, factor, damage, slams, slide, wall | 11 and 22 | 0 against the parts module; Dokrahm's two shares corrected from the other module |
| Strike and grip pairs against `W:Zaw` | 110 | 0 |
| Class table 2.3 | 10 classes, 112 weapons | 0 |
| Contagion's stance table | 35 | 0 |
| All numbers under "Effect" and the ten finished weapons | - | 0 |

**By hand:** every page, module field, revision and sheet row cited in section 3, 3.1, 3.2 and 5; the edit history of `Module:Modular/data`, `Exodia_Contagion`, `Pax_Charge`, `Sporelacer`, `Kitgun`, `Zaw`; the revision ids of section 1 against the API; for each "the spec lacks" a grep of `docs/mechanics/` and the register.

**Verdicts:** 14 findings confirmed (KZ-02, -03, -04, -08 to -18; KZ-09 as an open question), 5 corrected (KZ-01, -05, -06, -07, -19), none refuted as a whole. Conclusions (2.1 to 2.4, 3.1, 3.2, 5, 6): confirmed, with the corrections listed above.

**Not checked:** anything in the game; `semlar.com` (refused by the proxy); forum threads, including the one behind open point 10; crafting and rivens beyond the disposition; how the data build will read the fields (`crates/wfd-datagen` does not name `Modular/data` today). Of the code only `KitgunChamber` and `ChamberGrip` in `crates/wfd-model/src/weapon.rs` were read: the type has room for one damage map per grip and one chamber record.
