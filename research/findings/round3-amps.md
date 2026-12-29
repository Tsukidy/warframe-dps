Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: Operator and Drifter amps

## 1. Scope and method

**Question.** The spec leaves out "operator and amp damage" (`00` §1.3). This file collects what the wiki, its data modules and the community sheets say, so that amps can become a calculated weapon.

**Short answer.** Amps fit the existing per-hit chain (`00` E-1 to E-12) with few changes. They need: a new item with three parts, their own list of bonuses (Warframe mods do nothing), an energy model that recharges **between shots**, and enemy layers that only operator Void damage can hurt. The part stats are complete. The buckets of most bonuses are stated on the wiki; section 8 lists the ones that are not.

- Verification: corrected (2026-12-29): the four needs hold. Wording: the attack stats at rank 30 are complete; for several parts page and module differ (R3-AMP-13), and stats below rank 30 are not published. The buckets that are not stated are listed in section 9 (point 1), not in section 8.

**Read.**
- All 16 amp records (7 prisms, 7 scaffolds, Mote Amp, Sirocco) in `Module:Weapons/data/modular` (cached 2026-12-28 18:00 UTC, after its last edit, revision 2838304 of 2026-12-26), parsed with `lupa`. Braces have no record in the weapon modules; their values are from their own pages.
- Pages: `Amp`, `Amp_Guide`, every prism, scaffold and brace, all 13 amp arcanes, the operator arcanes that touch damage, `Tektolyst_Artifact` with its arcanes and mods, the five `Focus/*` pages, `Void_Beam`, `Void_Sling`, `Void_Mode`, `Damage/Void_Damage`, `Overguard`, `Sentient`, `Condition_Overload_(Mechanic)` with `/Testing`, `Buffing_Fields`, `Damage_Vulnerability`, `Multishot`, `Ammo`, `Battery_Weapon`, `Continuous_Weapon`, and the pages of the enemies in section 5.
- Sheet WF (`co_d.883121879`), the amp rows r489 to r506 as counted in `round2-2026-12-community-sheets.md`.
- A script searched the cached wiki pages for lines that name operators or amps together with damage words. It found the Warframe-side effects of section 4.6. Effects worded differently can be missing.

**Calculated.** Section 6 comes from a small python model (assumptions stated there). Nothing was tested in the game.

**Not covered.**
- Drifter melee weapons, Drifter abilities and most Duviri decrees. Duviri effects that name the Sirocco or amps are listed in 4.7.
- Stats of an amp below rank 30: no source gives them (section 8).
- `semlar.com/ampcalc`, linked on `W:Amp`, and the forum thread behind finding R3-AMP-03: the network policy refuses both hosts.
  Tried again by the verifier: both still refused (403).
- Conclave.

**Citations.** `W:<Page>` = `research/external/cache/wiki/<Page>.wiki`, `M:` = data module, `WF` = the sheet above. Kinds of evidence: **tested** (a sheet or page reports a test), **stated** (the wiki says it; most page notes give no test), **assumed** (my inference, marked UNVERIFIED).

## 2. How an amp is put together

| Part | What it decides | Source |
|---|---|---|
| Prism | the primary fire: a complete attack with its own damage, crit, status, fire rate and energy cost | `W:Amp` "Components": "The prism determines the main firing mode of the amp" |
| Scaffold | the alternate fire: a second complete attack, independent of the prism | same: "the scaffold determines the alternative fire (alt-fire)" |
| Brace | energy, recharge, crit and status changes for the amp; no attack | same: "the brace modifies certain stats" |

- **There is no assembly arithmetic.** Unlike kitguns and zaws, no stat of one part scales another. An amp is the list of prism attacks plus scaffold attacks plus the brace's modifiers. 7 × 7 × 7 = 343 combinations (`W:Amp` Notes).
- **Mote Amp and Sirocco** are complete amps: no scaffold, no brace choice, no alternate fire (`W:Mote_Amp` Notes; `W:Sirocco`: "it lacks an Alternate Fire function").
- **One energy pool** feeds both fire modes ("their own separate energy gauge", `W:Amp`).
- **Rank.** "Instead of upon Gilding, modular weapons will now have their full stats available upon ranking up to Level 30" (`W:Amp`, 32). The module holds the rank-30 values: Rahn has 30 % crit and 4 % status there, which `W:Rahn_Prism` gives as the gilded values.
- **No mods, no forma, no riven.** "Mods of any kind equipped on a Warframe or its weapons do not affect the Operator in any way" (`W:Operator` Notes).
- **Slots.** Two amp arcanes and two operator arcanes, no duplicate on one item (`W:Arcane_Enhancement` L22). The second amp slot needs an adapter. The active focus school's Tektolyst Artifact adds five mods and one arcane (`W:Tektolyst_Artifact` "Modding"; the Update 41 note on `W:Focus` says six mods, the current page wins).
- **Focus.** One school is active. Its nodes apply, plus the "way-bound" nodes of every school once unbound.
- Operator and Drifter use the same amps and can carry different sets (`W:Drifter` Notes).
- Verification: confirmed (2026-12-29): every row and bullet read against `W:Amp`, `W:Operator` L72, `W:Arcane_Enhancement` L22, `W:Tektolyst_Artifact` "Modding", `W:Antique_Mods`, `W:Focus` L95 and L599. Added: the artifact works only when its school is the active one (`W:Tektolyst_Artifact` Notes). Its mods have no polarity and use no capacity (`W:Antique_Mods`), so there is no capacity check.

## 3. Parts

### 3.1 Prisms and scaffolds (`M:Weapons/data/modular`, rank 30)

Common to all parts except Sirocco: energy 100, recharge delay 2 s, recharge 30 per second. Cost is per shot or beam tick. "Falloff" gives the distance range and the loss at its end. PT = punch-through.

| Code | Part | Attack | Trigger / shot | Damage | Crit | Crit x | Status | Fire rate | Cost | Range m | Falloff | Other |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1xx | Raplak Prism | Normal Attack | Semi-Auto / Hit-Scan | 3,000 Void | 38 % | 2.6 | 10 % | 2 | 10 | 300 | - | - |
| 2xx | Shwaak Prism | Normal Attack | Semi-Auto / Projectile | 3,500 Void | 10 % | 1.6 | 20 % | 1.33 | 10 | 32 | 15 to 30 m, -53.57 % | forced Impact |
| 3xx | Granmu Prism | Direct Hit | Burst / Projectile | 1,000 Void | 26 % | 2 | 12 % | 1 | 5 | - | - | burst 3, 0.15 s |
| 3xx | Granmu Prism | Explosion | Burst / AoE | 1,400 Void | 26 % | 2 | 12 % | 1 | - | 3.5 | 0 to 3.5 m, -30 % | - |
| 4xx | Rahn Prism | Normal Attack | Auto / Projectile | 1,000 Void | 30 % | 2 | 4 % | 5.67 | 3 | - | - | - |
| 5xx | Cantic Prism | Normal Attack | Burst / Hit-Scan | 1,460 Void | 34 % | 2.2 | 10 % | 2.67 | 3 | 100 | - | burst 3, 0.08 s |
| 6xx | Lega Prism | Normal Attack | Held / Hit-Scan | 600 Void | 8 % | 1.6 | 34 % | 7.5 | 0.8 | 28 | - | - |
| 7xx | Klamora Prism | Normal Attack | Held / Hit-Scan | 600 Void | 38 % | 2.4 | 10 % | 12 | 2.5 | 14 | - | - |
| x1x | Pencha Scaffold | Normal Attack | Charge / Hit-Scan | 9,000 Void | 14 % | 1.6 | 18 % | 2 | 10 | 40 | - | charge 0.8 s; PT 2 m |
| x2x | Shraksun Scaffold | Direct Hit | Semi-Auto / Projectile | 3,000 Void | 20 % | 2 | 20 % | 1.33 | 10 | 9 | - | forced Impact |
| x2x | Shraksun Scaffold | Explosion | Semi-Auto / AoE | 4,500 Void | 20 % | 2 | 30 % | 1.33 | - | 5 | 0 to 5 m, -40 % | forced Impact |
| x3x | Klebrik Scaffold | Normal Attack | Held / Hit-Scan | 320 Void | 16 % | 1.6 | 14 % | 12 | 3 | 25 | - | - |
| x4x | Phahd Scaffold | Direct Hit | Semi-Auto / Projectile | 3,000 Void | 34 % | 2.6 | 12 % | 1.67 | 20 | 300 | - | - |
| x4x | Phahd Scaffold | Explosion | Semi-Auto / AoE | 1,100 Void | 34 % | 2.6 | 12 % | 1.67 | - | 5 | 0 to 5 m, -40 % | - |
| x5x | Exard Scaffold | Direct Hit | Burst / Projectile | 200 Impact | 17 % | 1.9 | 33 % | 1 | 20 | - | 40 to 60 m, -82.5 % | burst 3, 0.12 s; forced Impact |
| x5x | Exard Scaffold | Explosion | Burst / AoE | 2,600 Void | 17 % | 1.9 | 33 % | 1 | - | 2.5 | 0 to 2.5 m, -30 % | - |
| x6x | Dissic Scaffold | Direct Hit | Semi-Auto / Projectile | 15 Impact | 3 % | 1.5 | 37 % | 1 | 50 | - | - | - |
| x6x | Dissic Scaffold | Explosion | Semi-Auto / AoE | 6,600 Void | 3 % | 1.5 | 37 % | 1 | - | 7 | 0 to 7 m, -60 % | - |
| x6x | Dissic Scaffold | Explosive Fragments | Semi-Auto / none given | 300 Void | 10 % | 2 | 37 % | 1 | - | - | 0 to 3 m, -100 % | 9 fragments |
| x7x | Propa Scaffold | Explosion | Semi-Auto / AoE | 9,000 Void | 30 % | 2 | 0 % | 2 | 40 | 8 | 0 to 8 m, -70 % | - |
| prebuilt | Mote Amp | Normal Attack | Held / Hit-Scan | 240 Void | 20 % | 1.5 | 0 % | 12 | 3.5 | 30 | - | - |
| prebuilt | Sirocco | Normal Attack | Semi-Auto / Projectile | 2,000 Void | 40 % | 2 | 20 % | 3 | - | - | - | reload 2 s |
| prebuilt | Sirocco | Overcharged Shot | Semi-Auto / Projectile | 3,600 Void | 80 % | 2 | 50 % | 0.833 | - | - | - | reload 0.5 s |

- Verification: confirmed (2026-12-29): rebuilt from the module with an own script: 23 rows (16 parts), all cells equal, no attack missing. These are module values; R3-AMP-13 lists where a page differs.

Notes from the part pages that the module does not carry:

| Part | Note | Source |
|---|---|---|
| Shwaak, Klamora | infinite body punch-through (module: 0). Shwaak: 3 m wide; Klamora: 2 m wide | part pages |
| Shwaak, Shraksun direct hit | may hit one Eidolon several times with one shot; "hits after the first will have halved base damage and critical multiplier". Not on normal enemies | part pages |
| Shraksun | the projectile passes through enemies and explodes at the end of its flight or on a surface. "It is possible to hit the same enemy with both components"; the two crit separately | `W:Shraksun_Scaffold` |
| Phahd | up to 10 bounces and 4 enemies; explodes on every bounce; guaranteed knockdown; "does not bounce to nearby Eidolon limbs, only applying damage once", and the explosion hurts an Eidolon limb only with a direct hit on it (added by verifier); since Update 41 counts only as an operator weapon | `W:Phahd_Scaffold` |
| Exard | "will continue firing until the Amp's energy is spent": 5 shots at 100 energy | `W:Exard_Scaffold` |
| Pencha | fires by itself at full charge (can be cancelled by dodging or reloading); energy recharges during the charge; about 1 m thick | `W:Pencha_Scaffold` |
| Klebrik | homing beam, bends up to 45 degrees; infinite punch-through of surfaces, none of bodies (module: 0) (added by verifier); ammo efficiency works since Update 42 | `W:Klebrik_Scaffold` |
| Lega, Klamora | beam ramp from 20 % to 100 % over 0.6 s. WF states it for Lega; for Klamora it gives only the first tick, 31.11 %. Klebrik and Mote: assumed, `W:Continuous_Weapon` lists them as beams | WF r495, r496; R3-AMP-12 |
| All explosions | headshot multiplier 1, no headshot triggers, damage through walls | part pages |
| Granmu | the cost is per grenade: 15 per burst; with 5 or 10 energy it fires one or two | `W:Granmu_Prism` |

- Verification: corrected (2026-12-29): all 14 part pages and `W:Mote_Amp` read. The beam row said "tested" for both prisms; three details added.

### 3.2 Braces

| Code | Brace | Effect | Resulting energy / delay / recharge | Source |
|---|---|---|---|---|
| xx1 | Clapkra | +40 energy | 140 / 2 s / 30 | `W:Clapkra_Brace` |
| xx2 | Juttni | -1 s delay | 100 / 1 s / 30 | `W:Juttni_Brace` |
| xx3 | Lohrin | +12 % crit chance and +12 % status chance, flat | 100 / 2 s / 30 | `W:Lohrin_Brace` |
| xx4 | Anspatha | +20 energy, +50 % recharge rate, +15/s operator energy | 120 / 2 s / 45 | `W:Anspatha_Brace` |
| xx5 | Suo | +100 energy, +2 s delay | 200 / 4 s / 30 | `W:Suo_Brace` |
| xx6 | Plaga | -20 energy, -1.5 s delay | 80 / 0.5 s / 30 | `W:Plaga_Brace` |
| xx7 | Certus | +20 % crit chance, flat | 100 / 2 s / 30 | `W:Certus_Brace` |

**The crit bonus does not reach most scaffolds** (R3-AMP-03).

- Verification: confirmed (2026-12-29): all seven brace pages read, all values and results equal. Added evidence that both Lohrin bonuses are flat: "a flat 12%" (`W:Lohrin_Brace`), and `W:Rahn_Prism` Notes: 30 % crit becomes 42 % with Lohrin and 50 % with Certus, 4 % status becomes 16 %.

### 3.3 Without an amp, and other operator damage

| Source | Damage | Source |
|---|---|---|
| Void Beam (no amp) | "roughly 2,000 Void damage per second", 20 m, 1.5x on crits; crit chance not given | `W:Void_Beam` |
| Void Sling | 30 Void, knockback; 25 operator energy, +10 back per enemy hit | `W:Void_Sling` |
| Magus Overload | on Void Sling through a robotic enemy: Electricity equal to 80 % of its max health to everything within 25 m; armor applies | `W:Magus_Overload` |
| Magus Phase (Update 45) | on Void Sling: 6 % of the victim's max health per Impact stack to others within 15 m | `W:Magus_Phase` |
| Tauron: Thara (Madurai) | 5,500 per arrow for 7 s; forced Blast and Puncture | `W:Focus/Madurai` |
| Tauron: Vexoric (Naramon) | 21,991, forced Slash | `W:Focus/Naramon` |
| Tauron: Cogron (Unairu) | 4,400 per shockwave, 4 waves, 4 s apart, 30 m | `W:Focus/Unairu` |
| Tauron: Lorak (Zenurik) | 4,400 Void per tick, 10 per second for 2 s | `W:Focus/Zenurik` |
| Tauron: Nidri (Vazarin) | 4,400, 20 m; leaves a vortex for 20 s (R3-AMP-15) | `W:Focus/Vazarin` |

Tauron damage is scaled by the enemy's level with the Sentient/unaffiliated health curve and appears to ignore damage attenuation (`W:Tauron_Strike` Mechanics, Notes).

- Verification: confirmed (2026-12-29): all rows read on their pages. "Ignore damage attenuation" is the page's own guess ("appear to").

## 4. Bonuses and their buckets

Values at max rank. Symbols are those of `00` §2.4. "Assumed" = the wiki gives the value but not the bucket.

### 4.1 Damage (one additive bucket, A)

| Id | Source | Value | Condition | Bucket evidence |
|---|---|---|---|---|
| A1 | Phoenix Talons (Madurai) | +0.30 (.05/.10/.20/.30) | passive | stated: "Operator damage buff is additive to other damage buffs such as Eternal Eradicate" |
| A2 | Void Strike (Madurai) | +0.10 per 1 % operator energy used, +10.00 at full | 8 s, cooldown 40 s that starts at once | stated: "additive to other Operator and Amp damage bonuses" |
| A3 | Unairu Wisp (Unairu) | +1.00 (.20/.40/.60/1.00) | 20 s after Caustic Strike hits; each wisp goes to the nearest ally in affinity range | stated (Void Strike and Vengeance notes) |
| A4 | Amp Spike (Naramon) | +1.00 | 40 s after transferring with an 8x melee combo | stated: "additive to arcanes like Eternal Eradicate" |
| A5 | Lethal Levitation (Naramon) | +0.50 per Lifted enemy attacked, 4 stacks, +2.00 | 60 s; also applies to Warframe weapons | stated: additive to Eternal Eradicate |
| A6 | Vengeance (Unairu, way-bound) | +1.00, +0.25 per second, cap +10.00 | during Last Gasp only | stated, names all of the above |
| A7 | Eternal Eradicate (arcane) | +0.60 (.10 per rank) | 8 s after an operator ability | stated |
| A8 | Virtuos Fury (arcane) | +0.30 (.075/.15/.225/.30) | 20 % chance per status effect, 4 s | stated: "additive before any multipliers" |
| A9 | Ubri-Kaneph (artifact mod) | +0.60, +0.10 per mod from a unique school | passive | assumed: same wording as A7 |
| A10 | Muscle Mass (Drifter Combat intrinsic, rank 9) | +0.25 | passive, also outside Duviri | assumed (R3-AMP-11) |

- Verification: confirmed (2026-12-29): values, ranks and quotes of all ten rows read. The eight "stated" rows are statements of the wiki, not tests. One contradiction the file did not name: `W:Damage/Void_Damage` Notes says that Void damage "receives no increases from" Phoenix Talons. The page of the node itself says "Operator damage buff is additive to other damage buffs" and wins as the specific page; read together, the Void page speaks of the physical bonus.

### 4.2 Critical chance and damage

| Id | Source | Value | Condition | Bucket |
|---|---|---|---|---|
| C1 | Certus, Lohrin | +0.20, +0.12 | not on most scaffolds | CC0+, before the relative bonuses. Stated by the example `(38% + 12%) × (1 + 0.6)` on `W:Virtuos_Shadow` |
| C2 | Virtuos Shadow | +0.60 (.15 per rank) | 40 % chance on headshot, 12 s | CC_rel, same example |
| C3 | Eternal Onslaught | +1.80 (.30 per rank) | operator energy at 25 or lower, held as long as it stays there; 8 s after that | CC_rel: "your Amp needs a minimum of 36% Critical Chance to reach 100%" (0.36 × 2.8 = 1.008) |
| C4 | Omn-Evi (artifact mod) | +0.60 | passive | CC_rel, assumed |
| D1 | Power Transfer (Madurai) | +1.00 (.45/.60/.75/1.00) | 20 s after switching to the operator | CD_rel, assumed |
| D2 | Virtuos Strike | +0.80 (.20 per rank) | 20 % chance on crit, 4 s | page: "The critical damage multiplier bonus is **multiplicative**"; read as CD_rel, assumed |
| D3 | Omn-Evi | +0.10 per Zenurik mod | passive | CD_rel, assumed |
| D4 | Tharros Lethality (Styanax augment, on the target) | +1.00 × Strength | 10 s | CD_rel, stated: "additive with Vital Sense ... also applies to Amp Critical Damage" |
| D5 | Zid-An Osbok (artifact arcane) | +3.0x (.5 per rank) | 15 s after Void Sling strips overguard | CD_abs, stated: "a flat amount, applied after all other sources" |
| D6 | Electric Shield, Energy Shell, Assimilate | ×2 | shooting through the field; not Phahd | M_cdf, stated |
| D7 | Mandonel field (added by verifier) | ×1.5 per field, with +0.10 flat crit chance | as D6 | M_cdf and CC_abs, stated ("multiplicative", "flat") |
| D8 | Mutalist Quanta orb (added by verifier) | +0.25 crit damage, additive; +0.25 flat crit chance per field; total damage ×0.66 per field | as D6 | CD_rel, CC_abs, stated |
| C5 | Shadow Haze (Sevagoth augment, on the target) (added by verifier) | +0.50 × Strength crit chance | target hit by Reap or Death's Harvest; not radial attacks | CC_abs, stated: "applied additively after mods", "The bonus will apply to Amps" (`W:Shadow_Haze`) |

- Verification: corrected (2026-12-29): all rows read. D2: `W:Arcane_Enhancement` calls Virtuos Shadow "Multiplicative Amp Critical Chance" and Virtuos Strike only "Increased Amp Critical Damage"; on the Shadow page "multiplicative" is explained by an ordinary relative bonus. That supports the reading CD_rel but does not prove it. D7, D8 and C5 were missing. `W:Buffing_Fields`: a field usually "will prevent the projectile from receiving benefits of buffing fields from other sources", so D6 to D8 do not combine with each other.

### 4.3 Status, multishot, fire rate, elements

| Id | Source | Value | Bucket |
|---|---|---|---|
| S1 | Lohrin | +0.12 status | before relative bonuses (assumed, like C1) |
| S2 | Virtuos Ghost | +0.60 status chance, 40 % on headshot, 12 s | SC_rel, assumed |
| S3 | Sil-Tabol | +0.60 status chance; +0.15 status damage per Vazarin mod | SC_rel, status damage; assumed |
| M1 | Hayan-Dabor | +0.60 multishot; the only source for amps (`W:Multishot`, `W:Amp_Guide`) | ΣMS |
| F1 | Virtuos Tempo | +0.60 fire rate, 60 % on kill, 8 s; also shortens Pencha's charge | ΣFR, assumed |
| F2 | Vikla-Safor | +0.30 fire rate | ΣFR, assumed |
| E1 | Magus Melt | +0.30 Heat per Void Sling, 7 stacks, +2.10, 15 s, all stacks end together | elemental bonus that **combines**: "can combine with other elements such as Electricity from Virtuos Surge to deal Radiation" |
| E2 | Virtuos Forge / Spike / Surge / Trojan | converts Void to Heat / Puncture / Electricity / Viral: .24/.48/.72/.96 | base damage, R3-AMP-07 |
| E3 | Anabolic Pollination (Pharaoh Predasite mod) (added by verifier) | +1.00 Toxin (.25 per rank), 15 s | elemental bonus that does **not** combine; "Affects Operator Amps" (`W:Anabolic_Pollination`); R3-AMP-17 |

- Verification: corrected (2026-12-29): all rows read; E3 was missing. S1 is better than assumed: `W:Rahn_Prism` gives 4 % + 12 % = 16 %, a flat addition; only its place before the relative bonuses is assumed. Magus Melt has "no effect against the spectral form" of Thrax enemies (its page); `W:Void_Angel` even says it "will impair Amp damage against Thrax enemies".

### 4.4 Independent multipliers and vulnerabilities

| Id | Source | Value | Rule |
|---|---|---|---|
| X1 | Hok-Kaal (artifact mod) | ×3.0 (×0.5 at rank 0, +0.5 per rank; so rank 0 halves the shot) | first shot after Void Mode; cooldown 5 s from gaining the buff. "multiplicative to sources of additive damage". Only the first shot of a burst, but every multishot pellet and every Phahd hit |
| X2 | Temporal Shot (Zenurik) | ×2.0 (1.4/1.6/1.8/2.0) | real headshots on enemies slowed by Temporal Drag, "after the headshot's normal damage"; operator damage only; not on other weak points |
| V1 | Contamination Wave (Madurai) | +0.50 taken | operator damage only, 20 s, cannot be refreshed |
| V2 | Distilled Contamination | +0.50 more per kill, 2 stacks | with V1 +1.50 if additive (assumed) |
| V3 | Magus Accelerant / Destruct | +0.65 per application, Heat / Puncture | already in the spec; helps amps only with Forge or Melt / Spike; not on Eidolons |

- Verification: confirmed (2026-12-29): all rows read. Hok-Kaal's cooldown: its page and the module say 5 s, `W:Amp_Guide` says "every 3 seconds"; the item's own page wins. V1: `W:Damage_Vulnerability` says such effects multiply with each other unless listed as additive, and Contamination is not in that list. That page settles V1 against other effects, not whether its own stacks add.

### 4.5 Energy

| Id | Source | Value | Source |
|---|---|---|---|
| N1 | Inner Gaze (Madurai, way-bound) | ×1.40 maximum, after the brace | `W:Vik-Anam` |
| N2 | Vik-Anam (artifact mod) | +30 % maximum, before the brace; +5 % recharge per Madurai mod | same: "(100 * 1.3 - 20) * 1.4 = 154" |
| N3 | Eternal Gaze (Madurai, way-bound) | +60 % recharge rate | `W:Focus/Madurai` |
| N4 | Virtuos Null | +20 % recharge, 4 s after a kill; does nothing during the delay. Not on the Mote Amp or Sirocco | `W:Virtuos_Null`, `W:Mote_Amp` Bugs, `W:Sirocco` |
| N5 | Ammo efficiency | Eternal Logistics .75 (8 s after Void Sling), Void Fuel .40 (while Void Strike is active), Vikla-Safor .30, Astral Bond .30 (5 s), Zid-An Haras .18; additive, cap .75 | `W:Eternal_Logistics`, `W:Vikla-Safor`, `W:Zid-An_Haras` |

Void Siphon, Void Flow, No Quarter and Emergence Renewed change the operator's own energy, not the amp's (`W:Focus/Zenurik`: "Does not increase Amp Energy regeneration").

- Verification: confirmed (2026-12-29): all values read, among them `W:Astral_Bond` (30 % for 5 s, when the companion deals Void damage) and the cap of 75 %, which "applies to all equipment that uses Ammo, including Necramechs and Amps" (44.1.3).

### 4.6 Warframe-side effects that do or do not reach amps

| Effect | Reaches amps? | Source |
|---|---|---|
| Electric Shield (+0.50 Electricity per shield, ×2 crit damage), Energy Shell (+0.50 Heat, ×2), Conductive Sphere, Mutalist Quanta and Simulor orbs, Mandonel field | yes, for shots through the field; **not** Phahd. Mandonel gives amps no bounce or punch-through. Simulor orbs "stop all projectiles like a wall", so only hit-scan parts can gain (added by verifier). Elemental bonuses of a field "do **not** improve Eidolon shield damage" | `W:Buffing_Fields` ("''Some'' operator Amps", Phahd exception); `W:Mutalist_Quanta` names amps |
| Symphony of Mercy (Jade) | yes; Deathbringer is +1.00 weapon damage | `W:Operator` Notes; `W:Symphony_of_Mercy` |
| Ripper's Wail (Temple), non-combining Heat | yes | `W:Operator` Notes; `W:Ripper's_Wail` |
| Omikuji decrees (Koumei) | yes | `W:Operator` Notes |
| Tharros Lethality (Styanax) | yes; also against Thrax spectral forms if it was applied to the physical form | `W:Tharros_Lethality` |
| True Master's damage blessing, +0.25 in the faction bucket | yes | `W:True_Master's_Font`: "Operators and their Amps are also affected" |
| "Most new/reworked Warframes after Dante can buff the operator if they have an ability that can buff allies" | not listed one by one | `W:Operator` Notes |
| Anabolic Pollination, +1.00 non-combining Toxin (added by verifier) | yes | `W:Anabolic_Pollination` |
| Shadow Haze (Sevagoth), +0.50 × Strength flat crit chance (added by verifier) | yes, not on radial attacks | `W:Shadow_Haze` |
| Tenacious Bond (added by verifier) | no | `W:Tenacious_Bond` |
| Provoked, for the operator during Last Gasp (added by verifier) | no | `W:Provoked` |
| Shooting Gallery | no | `W:Shooting_Gallery` |
| Mecha Empowered | no | `W:Mecha_Empowered` |
| Smeeta Charm crit buff | no, since 22.13.3 | `W:Charm` |
| Every other Warframe ability | no: "Warframe abilities have no effect on Operators", with the named exceptions | `W:Operator` Notes |

- Verification: corrected (2026-12-29): all rows read. An own search of the cached pages (113 candidate lines, all read) found four more effects, marked above. The general sentence "Warframe abilities have no effect on Operators" is contradicted by specific pages (Shadow Haze, Tharros Lethality), so the list of exceptions on `W:Operator` is not complete.

### 4.7 Duviri (Drifter)

| Effect | Value | Source |
|---|---|---|
| Deadly Decrees (Combat 1) | +0.10 damage per decree stack, additive to base damage | `W:Drifter/Intrinsics/Combat` |
| Weaponmaster (Combat 7) | +20 % crit chance "additively" | same |
| Overpowering Abilities (Combat 10) | +1.50 damage, 3 s after an ability | same |
| Persistent Attrition (decree) | target takes +10 % per shot; Sirocco included | `W:Decree` |
| Ranger's Reload (decree) | rolling reloads the Sirocco, without overcharge | `W:Decree` |
| Shattering Frost (decree) | +0.80/1.60/2.40 against Cold; the only Condition-Overload-type source for amps | `W:Condition_Overload_(Mechanic)` L41; R3-AMP-14 |

- Verification: confirmed (2026-12-29): `W:Drifter/Intrinsics/Combat` and the three rows of `W:Decree` read. Weaponmaster and Overpowering Abilities say "In Duviri"; Muscle Mass alone names the Origin System. Shattering Frost can also reach a normal mission through Koumei's Omikuji, which gives random decrees (added by verifier).

## 5. Void damage and special enemies

**The type.** Void is ×1.5 against Zariman enemies and overguard, ×1 against everything else (`W:Damage/Void_Damage`; `05` §5.1 agrees). Armor applies: Void is not among the types that ignore it, and `W:Void_Angel` recommends stripping armor to help amps. Its status effect is the bullet attractor, 3 s and 2.5 m, with no damage of its own. Phoenix Talons' physical bonus and sortie element rules do not touch Void.

**Operator Void does more than the type.** The Void page calls it "a second, hidden effect". Void from Xaku's abilities has only one part of it: Xata's Whisper and Deny reset Sentient adaptation, but do nothing to Eidolon and Ropalolyst shields or the Profit-Taker (`W:Damage/Void_Damage` Notes).

| Target | Rule | Source |
|---|---|---|
| Sentients that adapt, Shadow Stalker, Hokra Brothers | an amp or Void Beam hit removes the learned resistances. The amp pages say this also for parts with 0 % status chance (Propa, Mote), so it is per hit, not per status effect | `W:Sentient` L308, `W:Shadow_Stalker` L44, part pages |
| Eidolon Teralyst, Gantulyst, Hydrolyst: shield | only operator Void damages it; other elements do not. Shields at level 1: 50,000 / 60,000 / 70,000 | `W:Eidolon_Teralyst` L121, `W:Buffing_Fields`, `M:Enemies` |
| Eidolon body parts | body 2x with 2x crit damage, head 3x; explosions get neither on the head | `W:Eidolon_Gantulyst` "Damage Reduction"; already `05` EC-05-49 |
| Ropalolyst: shield | only operator Void | `W:Ropalolyst` L67 |
| Eidolon Vomvalyst, energy form | only operator Void; both forms have 50 % damage reduction; returns to full health after 20 s | `W:Eidolon_Vomvalyst` |
| Thrax Centurion / Legatus, spectral form | only Void; **×10** damage, **×100** while it consumes an enemy; 40 % of the physical form's health; no armor. Hollow variants have no spectral form. Companions with Astral Bond also work | `W:Thrax_Centurion`, `W:Thrax_Legatus` |
| Ethereal Void Angel | fought only as operator; health 1,500 at level 1, no armor or shield (module). At 75 % health it raises orbs that make it invulnerable. Shooting through the golden dome: +50 % Heat, 2x crit damage | `W:Void_Angel` L46-50; `M:Enemies` |
| Profit-Taker Orb | an operator hit changes the shield's weakness, at most every 5 s | `W:Profit-Taker_Orb` L64 |
| Hunhullus | Update 42 gave it a "vulnerability to Void damage" icon; its page gives no number | `W:Damage/Void_Damage` 42 |
| Prosecutor Guardsmen | Void always hurts them | `05` §7.6 |

- Verification: corrected (2026-12-29): every row read on its page; the health and shield numbers rebuilt from the module. One sentence was wrong and is corrected above ("Weapons that deal Void through Xaku do not have it"). Additions:
  - Amps are not the only thing that resets adaptation: a rank 40 Paracesis, Shedu's pulse and Radial Howl do it as well (`W:Sentient` L308, `W:Shadow_Stalker` L44; `05` E-5.23 has them as user marks).
  - Eidolon shields are also under damage attenuation (200 % of maximum health per hit, 100 % per second, `W:Eidolon_Gantulyst` "Damage Reduction"; `05` EC-05-49). It applies to amp hits too.
  - Open and worth a factor of 2 for amps: the Update 29.1 note says Eidolons, Amalgams and certain bosses "will still maintain" a 50 % resistance to Void. The current Void page says it "is not resisted by any faction". By the owner's rules the current page wins; `05` EC-05-78 already does so and marks it UNVERIFIED.
  - Thrax: ×100 needs a humanoid enemy near by that the form is consuming.

**Consequence for conversion arcanes:** 96 % of the damage loses the overguard bonus and does nothing to the Void-only layers. The arcane pages warn about Thrax.

- Verification: confirmed (2026-12-29): "Thrax enemies are immune to non-Void damage" on all four pages. That the converted part misses the Eidolon shields follows from "only … Void damage" and is an inference.

## 6. Reference numbers

Model: body hit on a neutral target without armor, no bonuses, explosion at its centre, Dissic with all 9 fragments hitting, brace crit only where R3-AMP-03 allows it, beam ramp ignored. Energy rule of R3-AMP-05, always recharging to full once empty. Exard uses the module's 3-shot burst; the proposed rule is "fires until empty" (R3-AMP-13), whose numbers stand below the table. Pencha starts its charge only when the energy is full. "Rate" is shots per second while firing.

| Part | Rate | Energy/s | Avg per shot | DPS while firing | Sustained, no brace | Clapkra | Juttni | Lohrin | Anspatha | Suo | Plaga | Certus |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Raplak Prism | 2.000 | 20.00 | 4,824 | 9,648 | 4,908 | 5,133 | 5,463 | 5,494 | 5,696 | 4,792 | 5,789 | 5,884 |
| Shwaak Prism | 1.330 | 13.30 | 3,710 | 4,934 | 3,067 | 3,160 | 3,344 | 3,275 | 3,443 | 2,978 | 4,453 | 3,414 |
| Granmu Prism | 2.308 | 11.54 | 3,024 | 6,978 | 4,556 | 4,615 | 4,927 | 4,990 | 5,162 | 4,395 | 6,979 | 5,279 |
| Rahn Prism | 5.670 | 17.01 | 1,300 | 7,371 | 3,922 | 4,116 | 4,316 | 4,284 | 4,507 | 3,890 | 4,501 | 4,525 |
| Cantic Prism | 5.612 | 16.84 | 2,056 | 11,537 | 6,281 | 6,475 | 6,919 | 6,924 | 7,084 | 6,173 | 7,171 | 7,352 |
| Lega Prism | 7.500 | 6.00 | 629 | 4,716 | 3,596 | 3,686 | 3,769 | 3,843 | 3,847 | 3,589 | 3,843 | 4,008 |
| Klamora Prism | 12.000 | 30.00 | 919 | 11,030 | 4,284 | 4,580 | 4,850 | 4,754 | 5,141 | 4,265 | 5,118 | 5,067 |
| Pencha Scaffold | 0.769 | 7.69 | 9,756 | 7,505 | 5,475 | 5,608 | 7,270 | 5,838 | 5,927 | 5,398 | 7,506 | 6,081 |
| Shraksun Scaffold | 1.330 | 13.30 | 9,000 | 11,970 | 7,440 | 7,665 | 8,112 | 7,440 | 8,352 | 7,224 | 10,802 | 7,440 |
| Klebrik Scaffold | 12.000 | 36.00 | 351 | 4,209 | 1,453 | 1,560 | 1,662 | 1,549 | 1,772 | 1,447 | 1,760 | 1,612 |
| Phahd Scaffold | 1.670 | 33.40 | 6,330 | 10,572 | 4,099 | 4,320 | 4,706 | 4,099 | 4,960 | 3,946 | 5,427 | 4,099 |
| Exard Scaffold | 2.419 | 48.39 | 3,228 | 7,811 | 2,413 | 2,471 | 2,836 | 2,413 | 3,153 | 2,245 | 3,306 | 2,413 |
| Dissic Scaffold | 1.000 | 50.00 | 9,684 | 9,684 | 3,060 | 3,060 | 3,633 | 3,060 | 3,709 | 2,836 | 4,471 | 3,060 |
| Propa Scaffold | 2.000 | 80.00 | 11,700 | 23,400 | 4,532 | 5,017 | 5,616 | 4,532 | 6,195 | 4,622 | 6,384 | 4,532 |
| Mote Amp | 12.000 | 42.00 | 264 | 3,168 | 984 | 1,065 | 1,135 | 1,038 | 1,215 | 983 | 1,206 | 1,074 |

- **Energy matters more than damage per shot.** With no bonus Propa fires 19 % of the time, Klamora 39 %, Raplak 51 %, Pencha 73 %. Plaga lets Granmu and Pencha fire without a pause in this model.
- Verification: corrected (2026-12-29): the table rebuilt with an own simulation: 15 rows, 180 numbers. 179 agree within 0.3 %. One was wrong: Exard with Plaga is 3,306, not 3,052. If Pencha charges while the energy refills, its values rise by up to 5 % (no brace 5,728).
- **The model and two pages disagree** (added by verifier). `W:Plaga_Brace` lists the parts that regain energy between shots (Shwaak, Pencha, Shraksun, Phahd, Dissic) and Granmu is not among them, while the model gives Granmu 15 per burst, exactly its cost. `W:Juttni_Brace` says Pencha can be fired "indefinitely" with Juttni; the model gives 9 back for 10 spent. Both are untested statements; T8 settles the first.
- **Sirocco** (magazine 10, reload 2 s): about 5,250 sustained with normal reloads. With a perfect reload every time between 6,100 and 7,300, depending on the pause after the overcharged shot (assumed).
- **Exard fired until empty** (5 shots at 0.12 s, then 5.33 s recharge): about 2,780. With the braces (added by verifier): Clapkra 3,059, Juttni 3,354, Anspatha 3,678, Suo 2,748, Plaga 3,662.
- Verification: confirmed (2026-12-29): recomputed: Sirocco 5,250; perfect reloads 6,092 to 7,311; Exard 2,777.

Test vectors (calculated with the quantized crit multiplier, 2.6 → 2.6022):

| Id | Case | Crit chance | Crit x | Average hit | Crit hit |
|---|---|---|---|---|---|
| TV-1 | Raplak | 0.38 | 2.6022 | 4,826.5 | 7,806.6 |
| TV-2 | Raplak + Certus | 0.58 | 2.6022 | 5,787.8 | 7,806.6 |
| TV-3 | TV-2 + Phoenix Talons .30, Eradicate .60, Power Transfer 1.00, Virtuos Strike .80 | 0.58 | 7.2862 | 26,482.0 | 41,531.1 |
| TV-4 | TV-3 + full Void Strike (A = 10.90) | 0.58 | 7.2862 | 165,861.1 | 260,115.7 |
| TV-5 | TV-4 through one Electric Shield | 0.58 | 14.5723 | 475,092.3 | 780,347.1 |
| TV-6 | TV-4 on a target with +1.50 contamination | 0.58 | 7.2862 | 414,652.8 | 650,289.2 |
| TV-7 | TV-2 + Zid-An Osbok | 0.58 | 5.6022 | 11,007.8 | 16,806.6 |

Checks against numbers on the wiki: Raplak + Certus + Virtuos Shadow = 0.58 × 1.6 = 92.8 % (`W:Raplak_Prism` says 92.8 %); maximum energy 280 (Suo), 196 (Clapkra), 168 (Anspatha), 112 (Plaga) with Inner Gaze, all as stated on the brace pages.

- Verification: confirmed (2026-12-29): all seven vectors recomputed, every digit equal (quantized multiplier 2.602198); the maxima and 92.8 % as well. TV-5 is for a body hit: on an Eidolon **shield** the Electricity part does nothing, so there the average is 316,728.

## 7. Findings

### R3-AMP-01 Amps have no place in the build model
- Severity: critical
- Spec location: `00` §1.3; `09` §2.1, §2.2, E-9.30 ("Operator, Amp, Tektolyst Artifacts → not equippable"); `docs/architecture/domain-model.md` (class `Amp` exists, no slot, no parts)
- Evidence: section 2.
- Proposed rule: a weapon class `amp` with prism, scaffold, brace (or a prebuilt amp), two amp arcanes, no mods, no riven; and an operator item with two operator arcanes, the active school with node ranks, unbound way-bound nodes, and one artifact (five mods, one arcane). The amp's attacks are the prism's plus the scaffold's. Prism and scaffold attacks are evaluated one at a time and share one energy pool.
- Legality: only the active school's nodes apply, plus unbound way-bound ones. Unairu Wisp and Contamination Wave may also come from a squad mate.
- Confidence: high.
- Verification: confirmed (2026-12-29): `00` §1.3, `09` E-9.30 (L855) and `domain-model.md` (L112, class `Amp` only) read; the register has no row for it.

### R3-AMP-02 Amps need their own damage bucket
- Severity: critical
- Spec location: `01` Table of A sources; `04` §5.10
- Evidence: 4.1. Eight of ten sources are stated to be additive with each other; none of the Serration-type mods reach amps.
- Proposed rule: use E-1 unchanged, with A filled only from 4.1 and the "yes" rows of 4.6. Tag each effect with the items it acts on (`warframe_weapons`, `amp`, both). Void Strike, Lethal Levitation and Void Fuel act on both; Phoenix Talons gives amps +0.30 in A but gives Warframe weapons a physical bonus.
- Confidence: high for A1 to A8; A9 and A10 UNVERIFIED.
- Verification: confirmed (2026-12-29): the eight statements read (4.1). The file's claim about Warframe mods is `W:Operator` L72.

### R3-AMP-03 Brace crit chance does not reach most scaffolds
- Severity: major
- Spec location: new rule
- Evidence: `W:Amp_Guide` (rewritten 2026-12-06): "Critical Chance bonuses from Braces, namely the Lohrin and the Certus, do not affect Scaffolds, except for the Pencha and the Klebrik". `W:Phahd_Scaffold` says the same for Phahd. Against it: the brace pages ("increases an Amp's critical chance") and `W:Amp` ("enhancements upon both the Prism and the Scaffold").
- Proposed rule: brace crit applies to prisms, Pencha and Klebrik; not to Shraksun, Phahd, Exard, Dissic, Propa. By the owner's rules the statement about the specific part and the more recent one win.
- Size: Phahd with Certus would average 7,642 per shot instead of 6,330 (+21 %).
- Confidence: medium. The guide's source, a forum thread, could not be opened. Whether Lohrin's **status** chance reaches scaffolds is not said; default yes, flagged.
- Verification: confirmed, rests on one source for four parts (2026-12-29): the guide's revision of 2026-12-06 says exactly this, but names no single part except the two exceptions. Only Phahd has a page of its own that agrees (last edit 2026-12-28); for Shraksun, Exard, Dissic and Propa the guide is alone. The file left out one contradiction: `W:Certus_Brace` Tips recommends the brace for the Phahd Scaffold (edited 2026-05). The Phahd page is about the attack and newer, so it wins. The thread is titled "Critical Chance bonus is not affecting certain Scaffolds"; whether it holds a test is unknown. 6,330 and 7,642 recomputed.

### R3-AMP-04 Crit and status buckets
- Severity: major
- Evidence: 4.2, 4.3.
- Proposed rule: `CC = (CC0 + brace) × (1 + ΣCC_rel)`; `CDM = (Q(CDM0) × (1 + ΣCD_rel) + ΣCD_abs) × M_cdf`; status like crit chance. These are the spec's E-2.4 and E-2.5 with the brace in CC0+.
- Open: "multiplicative" on Virtuos Strike. On the sister page Virtuos Shadow the same word means an ordinary relative bonus, so I read it that way. The other reading gives 9.37x instead of 7.29x on a Raplak with Power Transfer (+29 % on crits).
- Confidence: high for crit chance and Osbok; medium for Virtuos Strike with Power Transfer.
- Verification: corrected (2026-12-29): the formulas equal `00` E-4, E-5 and E-8. Two rounded numbers corrected (9.37, 7.29). The flat place of Lohrin's status chance has a source (`W:Rahn_Prism`).

### R3-AMP-05 Energy recharges between shots; the battery rule in `06` does not
- Severity: major
- Spec location: `06` E-6.9, E-6.10
- Spec says: the recharge starts only when the magazine is empty and after a lead of one shot interval.
- Evidence: the part pages give the energy regained between two shots with Plaga (delay 0.5 s): Shwaak and Shraksun 7.5, Phahd 3, Dissic 15, Pencha 24. The rule "the delay runs from the last shot, then 30 per second" gives 7.56, 2.96, 15 and 24. The lead rule would give 0.
- Proposed rule:

```text
E_max = (100 × (1 + ΣVikAnam) + brace) × (1 + InnerGaze)
delay = 2 s + brace;  rate = 30 × (1 + Σrecharge bonuses)
cost  = AmmoCost × (1 - min(0.75, ΣAE))
after each shot at time s: energy grows at `rate` from s + delay until the next shot or E_max
fire when energy ≥ cost; when it is not, recharge to full (default policy)
```

- Unverified: that recharge bonuses add up; that the player waits for full energy; that `06` E-6.8's rounding rule applies.
- Also check for `06`: whether ordinary battery weapons recharge between slow shots too. `W:Battery_Weapon` 30.7 says "Battery cannot begin regenerating if the weapon is between shots" (about the Shedu), so amps may differ.
- Confidence: high for the maximum and the timing.
- Verification: confirmed, confidence of the timing lowered to medium-high (2026-12-29): `06` E-6.9 and E-6.10 read; the four regained amounts recomputed (7.56, 2.96, 15, 24). They match a formula so closely that the wiki authors probably calculated them; no page reports a test. Two brace pages do not fit the model exactly (section 6). The maximum is well supported: one written formula and four stated results.

### R3-AMP-06 Temporal Shot and Contamination Wave: move, do not delete
- Severity: major
- Spec location: `04` §5.7, §5.10; register AC-48
- Evidence: AC-48 deletes both because operator damage was out of scope. It is in scope now.
- Proposed rule: keep AC-48's result for Warframe weapons and add both to the amp catalogue (X2, V1, V2). Temporal Shot is a separate ×2 after the part multiplier, not a member of `sum_hs_mult`. Contamination is a multiplicative vulnerability limited to operator damage; it is not in the additive group listed on `W:Damage_Vulnerability`.
- Value conflict: `W:Focus/Madurai` gives +50 % per stack, 2 stacks; the Update 31.5 note +25 %, 4 stacks. The current page wins. Both reach +100 % if stacks add.
- Confidence: high for the values, medium for additive stacking.
- Verification: confirmed (2026-12-29): both Focus nodes, the 31.5 note (+25 %, maximum 4 stacks) and AC-48 read; AC-48's only reason was the scope. `W:Enemy_Body_Parts` L142 also says "Amp damage only" for Temporal Shot.

### R3-AMP-07 Conversion arcanes
- Severity: major
- Spec location: new rule in `01` (base composition)
- Evidence: `W:Virtuos_Forge` and its three sisters: "Rank 3 conversion percent is actually 96%, not 98% as shown in-game", with a formula for two arcanes.
- Proposed rule: with S = sum of the conversion shares, type i receives `base × share_i / S × min(S, 0.98)`; the rest stays Void. It changes base damage, so it comes before every bonus. Example (Rahn, Forge r3 + Trojan r2): 560 Heat, 420 Viral, 20 Void.
- Details: only the Void part converts (assumed), so Exard's and Dissic's Impact stays. A converted element combines with Magus Melt's Heat as a base element does. After 1/32 quantization a single r3 arcane gives 31/32 and 1/32.
- Confidence: high for the formula; quantization on amps assumed.
- Verification: confirmed (2026-12-29): the four arcane pages read; formula and example recomputed (560, 420, 20). The module and the game text still say 98 %; the page explains the difference, so 96 % stands. For quantization, 0.96 × 32 = 30.72 rounds to 31.

### R3-AMP-08 Tektolyst artifact mods and arcanes
- Severity: major
- Spec location: `09` E-9.30 (artifact arcanes "not equippable"); `04` catalogue
- Evidence: 4.1 to 4.5. Seven of the 20 artifact mods change amp damage or energy: Ubri-Kaneph, Sil-Tabol, Hayan-Dabor, Vikla-Safor, Omn-Evi, Hok-Kaal, Vik-Anam. Of the arcanes, Osbok and Haras. They fit any school's artifact.
- Proposed rule: add them as data. Count the schools of the equipped mods for the "per mod" bonuses. The bonus values do not grow with rank.
- Open: whether "each Mod from a unique School" counts the mod's own school (maximum +0.40 or +0.50 for Ubri-Kaneph).
- Confidence: high for values.
- Verification: confirmed (2026-12-29): the nine pages and the module descriptions of all 20 artifact mods read: seven change amp damage or energy, the other 13 do not. Three artifact arcanes also change **Warframe weapons**: Uskos (secondary Heat up to +2.50), Haras (ammo efficiency +0.48 for 30 s), Asheir (status chance up to +3.00). They are not missing: register AC-32 has them. Once the artifact is an equipment slot, they belong to it and not to external buffs.

### R3-AMP-09 Layers only operator Void can damage
- Severity: major
- Spec location: `05` §10.6 (E-5.26), §15.4, EC-05-79
- Evidence: section 5. The spec skips these layers ("shields removed by operator / phase skipped").
- Proposed rule: a damage source flag `operator_void`, set for the Void part of amp, Void Beam and Void Sling damage. (a) Eidolon and Ropalolyst shields and the Vomvalyst energy form accept only it. (b) Add phases to the enemy record: Thrax spectral (0.4 × health, no armor, ×10 or ×100 for Void, 0 for the rest), Vomvalyst energy form, Ethereal Void Angel. (c) Every amp hit clears Sentient, Shadow Stalker and Hokra Brothers adaptation; the spec ties the reset to a Void status proc, which stays right for Xata's Whisper.
- Open: whether Thrax's ×10 multiplies with the Zariman ×1.5; whether damage left over from the physical form carries into the spectral one.
- Confidence: high.
- Verification: corrected (2026-12-29): `05` §10.6, E-5.23, E-5.26 and EC-05-79 read, and all enemy pages. (c) needs a list, not only amps: rank 40 Paracesis, Shedu's pulse and Radial Howl reset adaptation without a Void proc too; `05` E-5.23 already lets the user mark them. Companions with Astral Bond count as `operator_void` for Eidolon shields and Thrax spectral forms (`W:Astral_Bond` Notes).

### R3-AMP-10 Few Warframe-side buffs reach amps
- Severity: major
- Spec location: `04` §5.6 to §5.11 (no field says so)
- Evidence: 4.6.
- Proposed rule: a flag per buff with three values: yes (the "yes" rows of 4.6), no (the "no" rows) and "not stated" for the rest, which is treated as no and shown to the user (corrected by verifier).
- Open: which newer frames count as "after Dante".
- Confidence: high for the named rows.
- Verification: corrected (2026-12-29): the named rows are right; four were missing (4.6). The default "does not affect amps" is right by `W:Operator`, but that page's list of exceptions is incomplete, so a buff without a statement should be shown as "not stated" and not as a certain no.

### R3-AMP-11 Muscle Mass: +25 % operator damage outside Duviri
- Severity: major
- Spec location: missing (the spec names no intrinsics)
- Evidence: `W:Drifter/Intrinsics/Combat` rank 9: "Drifter deals +25% damage. In the Origin System, both Drifter and Operator receive this boost."
- Proposed rule: a toggle, +0.25 in A until tested. As a separate factor it would be worth ×1.25 instead of about ×1.13 at A = 0.90.
- Confidence: high that it exists, low for the bucket.
- Verification: confirmed (2026-12-29): the quote is exact. The spec and the register name no intrinsic. ×1.13 recomputed (2.15 / 1.90 = 1.1316).

### R3-AMP-12 Beams deal their first tick after one interval, not at 20 %
- Severity: minor, but it concerns **every** beam weapon
- Spec location: `06` E-6.15 (tick k is multiplied by the ramp at its start, so the first tick is 20 %); OQ-013
- Evidence, tested: WF, Klamora: "first tick is at 31.111....% after ~0.11s of firing"; Lega: "starting at 20% (though it ramps over 0.6s and only deals damage after being held for 0.15s, which is at 40% warm)". A linear ramp gives 0.2 + 0.8 × (1/12)/0.6 = 31.11 % for Klamora at 12 ticks per second, exactly the reading.
- Proposed rule: `L_k = min(1, s + (1 - s) × (k + 1) / (0.6 × FR))` with s = 0.2, for beams whose page gives no start value. Where a page gives one (register AC-78), read that value as the level of the first tick and do not add the offset to it (corrected by verifier; this reading is an inference, reasons below). The time of the first tick stays open. This also confirms the linear shape and the 20 % start.
- Caveat: Lega's 0.15 s and 40 % differ slightly from 1/7.5 = 0.133 s and 37.8 %.
- Confidence: medium to high; two weapons, one tester.
- Verification: corrected (2026-12-29): both WF rows (r495, r496) read; 31.11 % recomputed. The reading fits, but three things limit it.
  - **It must not be added to the page values of AC-78 (added by verifier).** Register AC-78 gives 21 beams the "start value" of their page. For 12 of them that value is within 0.02 of what this rule gives for the **first tick** from a 20 % start (Embolist 30 %): 0.30 against 0.311 at 12 ticks per second (Amprex, Cycron, Tenet Cycron, Glaxion Vandal, Quanta, Quanta Vandal, Synoid Gammacor), 0.33 against 0.311 (Cortege), 0.35 against 0.367 at 8 per second (Atomos, Ignis, Ignis Wraith), 0.45 against 0.446 (Embolist). Nukor, Kuva Nukor and Tenet Quanta are close (0.30 against 0.333); Flux Rifle, Gammacor, the Spectra pair (0.25) and the Phantasma pair (0.15) do not fit. So the pages probably give the first tick, not the start of the ramp (my inference). Using both the page value and the offset would count the same effect twice.
  - Proposed rule, revised: where a page gives a value, take it as the level of the first tick (`k` = 0). The pages literally say "ramps up from 30% to 100%", so AC-78's reading is also possible; the register's test IGT-77 or T14 decides. Where the page is silent, the first tick is `s + (1 - s) / (0.6 × FR)`.
  - When the first tick falls is in conflict: `W:Continuous_Weapon` says "Damage ticks are instantaneous upon holding trigger", WF says after about 0.11 s and 0.15 s. The sheet's first-hand reading comes before an untested statement (it carries no date of its own), but 0.11 s is not 1/12 s = 0.083 s. The level is well supported, the time is not.

### R3-AMP-13 Page and module disagree on several parts
- Severity: minor
- Evidence and proposed value (`docs/project/decisions.md` §2.3 makes the page value the default, flagged, not yet confirmed by the owner):

| Part | Page | Module | Comment |
|---|---|---|---|
| Dissic | 12 m radius, 10 fragments | 7 m, 9 | the module was edited on 2026-12-26, the page's last edit is from March; I would take the module |
| Shraksun | explosion 7 m, range 10 m | 5 m, 9 m | radius has no effect at the centre |
| Exard | explosion 1 m; fires until empty | 2.5 m; burst of 3 | take the page's firing rule: 0.12 s × 20 energy = 167 per second, the page says 165 |
| Shwaak | full damage to 16 m, 46 % at 25 m, range 32.5 m | 15 m, 30 m, 32 m | |
| Klebrik | 20 energy/s | 3 × 12 = 36 | the page has no calculation; test |
| Pencha | charge 0.75 s | 0.8 s | the page's own 7.7 energy/s fits only 0.8 s |
| Cantic, Granmu | 14.64 and 10.35 energy/s | 16.84 and 11.54 by `06` E-6.26 | the pages add a burst delay after the last shot; `W:Fire_Rate` says there is none |

- Confidence: high that they differ.
- Verification: corrected (2026-12-29): every row read on page and in module; dates checked in the page histories (module 2026-12-26, whose note names Dissic's fragments, Propa's radius and Phahd's falloff; Dissic page 2026-03-25). The table has eight parts. Added: Klebrik (page: infinite surface punch-through, module 0), Shwaak and Klamora (page: infinite body punch-through, module 0); here the module's 0 is an empty field, take the page. "Edited more recently" is true for the Dissic record, but the note speaks of the fragments, not of the 7 m radius, so the module's advantage there is weaker than the file says.

### R3-AMP-14 Condition-Overload rows for amps
- Severity: minor
- Spec location: `04` table rows 199 to 201
- Evidence: the rows for Shwaak, Phahd and Shraksun (multiplying) match the wiki and WF. WF also says every other prism, scaffold and the Sirocco add, and that Dissic's fragments and Propa get nothing. The Mote Amp is not in WF; the wiki's testing page lists it as additive. The only source is Shattering Frost.
- WF's ratios of 40 % (Shraksun), 73 % (Phahd), 42 % (Granmu), 7 % (Exard) and 0.23 % (Dissic) are the direct hit's share of direct plus explosion damage (3000/7500, 3000/4100 and so on). They are no weaker bonus on the direct hit.
- Proposed rule: add the remaining parts as `adding`, ratio 1 on the direct hit; `none` for Dissic's fragments, Propa and all explosions.
- Confidence: high.
- Verification: confirmed (2026-12-29): the 17 WF rows r490 to r506, the three wiki rows and the ticks on the testing page read; all five ratios recomputed (0.400, 0.732, 0.417, 0.071, 0.0023). The `04` rows 199 to 201 are right. "No weaker bonus" is the file's reading of the ratios and fits all five.

### R3-AMP-15 Tauron effects that act on ordinary weapon fire are missing
- Severity: major (Warframe weapons, and partly amps)
- Spec location: `04` §5.10 has Overwhelming Power and Eroding Rapids only; a grep finds none of the names below
- Evidence, `W:Focus/*`: **Rain of Arrows** (Madurai): for 30 s, dealing damage fires an arrow for 550 (level-scaled) with forced Blast and Puncture, every 0.3 s. **Cogron** (Unairu): for 30 s "all attacks will strip 25% of a target's armor and shields". **Spectral Blades** (Naramon): for 30 s, 4 copies of the equipped melee weapon strike along, each with up to 100 % chance to strike twice.
- Proposed rule: user-enabled entries with a 30 s duration. Cogron belongs with the armor strips in `05`.
- Confidence: high that they exist; how the blades scale is not described.
- Verification: corrected (2026-12-29): the Focus pages read; a grep of `docs/mechanics/` and the register finds none of the three. "Not amps" was wrong and is corrected: Rain of Arrows is "a buff applied to the Warframe and Operator" and fires from amp and Void Sling hits; Cogron says "all attacks", and `W:Amp_Guide` names it as the only Tauron Strike that affects amps. Missing in the file (added by verifier):
  - **Nidri** (Vazarin): for 20 s (40 s with Swelling Deluge) 50 % of the damage dealt to an enemy in the vortex "is also inflicted upon all other enemies within it"; **Rift Waters** strips 25 % of enemy overguard per second. The spec has only Eroding Rapids.
  - Rain of Arrows upgrades: 5 m radius (Surging Storm) and 4 more targets (Downpour). Its arrows can use Arcane Avenger and Cat's Eye, so they can crit.
  - Spectral Blades are given to all players in affinity range, and their hits raise the combo counter.

### R3-AMP-16 Sirocco's perfect reload
- Severity: minor
- Evidence: pressing reload between 44 % and 56 % of the reload finishes it at once and overcharges the next shot (3,600 Void, 80 % crit, 50 % status). Inner Gaze, Eternal Gaze and Virtuos Null do nothing (`W:Sirocco`).
- Proposed rule: ordinary magazine (10, 2 s) with a toggle "perfect reload": reload time 1.0 s (assumed, the middle of the window), first shot overcharged. The module lists 0.5 s for that attack; its meaning is unclear.
- Confidence: medium.
- Verification: confirmed (2026-12-29): `W:Sirocco` read. The page is ambiguous on the time: the introduction says the press "will immediately finish the reload", the list says it "will significantly increase reload speed". 1.0 s follows from the first wording; with the second and the module's 0.5 s the total would be longer. Update 38 added a grace period; Update 44 fixed the mechanic outside Duviri.

### R3-AMP-17 Anabolic Pollination is missing from the spec (added by verifier)
- Severity: major (every weapon, and amps)
- Spec location: missing; `04` §5.11 (companion mods). A grep of `docs/`, the register and `research/findings/` finds no mention.
- Evidence: `W:Anabolic_Pollination`: a mod of the Pharaoh Predasite, +100 % Toxin at rank 3 (25 % per rank) for 15 s after touching its spores, cooldown 16 s. "Toxin damage bonus does **not** combine with other elements"; it "affects all players' weapons, archguns (when used as a heavy weapon), all players' companions, summons", and "Affects Operator Amps". Bug: "Doesn't affect Exalted Weapons".
- Proposed rule: user-enabled elemental bonus E[TOX] +1.00, non-combining, for weapons and amps, not for exalted weapons.
- Confidence: high.
- Verification: found by the verifier (2026-12-29), page read once, no second check.

### R3-AMP-18 The Void Angel's status cap is on the wiki (added by verifier)
- Severity: minor
- Spec location: `05` table row on L422 and OQ-515 ("only in the inspiration's data ... not applied without a wiki source")
- Evidence: `W:Void_Angel` "Behavior": "the Void Angel can only receive up to 4 stacks of any Status Effect with the exception of Impact which can stack up to 6 times".
- Proposed rule: cap 4 for every status, 6 for Impact, on the Void Angel records. "Like some special bosses" suggests that others have it too, but the page names none.
- Confidence: high.
- Verification: found by the verifier (2026-12-29), page read once, no second check.

## 8. In-game tests

In the Simulacrum, against an unarmored target, unless stated.

| Id | Question | How |
|---|---|---|
| T1 | Brace crit and status on scaffolds | Phahd with and without Certus, count crits in 100 shots; Dissic with and without Lohrin, count status effects |
| T2 | Virtuos Strike with Power Transfer | crit hit of a Raplak with neither, each, both |
| T3 | Muscle Mass and Ubri-Kaneph buckets | non-crit hit with each, alone and with Eternal Eradicate |
| T4 | Ubri-Kaneph's school count | read the stat with one mod, then with two of the same school |
| T5 | Contamination stacks | hit after 0, 1 and 2 kills: ×1.5, ×2.0, ×2.5 or ×1.5, ×2.25, ×3.375 |
| T6 | Temporal Shot with a crit | headshot, crit and non-crit, with and without Temporal Drag |
| T7 | Recharge bonuses | time a full recharge with Anspatha, with Eternal Gaze, with both (45, 48, 63 or 72 per second) |
| T8 | Granmu and Cantic burst spacing | film 10 bursts; also shows whether Granmu recharges between bursts with Plaga |
| T9 | Klebrik's cost | time a full pool: 2.8 s means 36 per second, 5 s means 20 |
| T10 | Phahd on one enemy | number of damage numbers per shot |
| T11 | Thrax spectral form | one Raplak hit: ×10 or ×15 |
| T12 | Quantization on amps | Rahn with rank 3 Virtuos Forge: share of Void 1/32 or 4 % |
| T13 | Void resistance of Eidolons (added by verifier) | one Raplak non-crit hit on a Teralyst's shield: 3,000 × body factor, or half of it |
| T14 | First beam tick (added by verifier) | Klamora and Amprex on a fresh target: first two damage numbers, and whether the first comes at once |

- Verification: confirmed (2026-12-29): the numbers in T5, T7, T9 and T11 recomputed (45, 48, 63, 72 per second; 2.8 s and 5 s). Not covered by any test: Omn-Evi, Virtuos Ghost, Sil-Tabol and the fire-rate bonuses.

## 9. Open points

1. **Buckets assumed, not sourced:** Ubri-Kaneph, Muscle Mass, Omn-Evi, Power Transfer with Virtuos Strike, Virtuos Ghost, Sil-Tabol, the fire rate bonuses, recharge bonuses.
2. **Stats below rank 30** are not documented. Proposal: calculate rank 30 only.
3. **Void Beam without an amp:** only "roughly 2,000" per second; no crit or status chance.
4. **Warframes after Dante:** the wiki does not say which abilities buff operators.
5. **Single-target hits of Phahd, Dissic fragments and Shraksun** depend on geometry. Proposed defaults: one direct hit and one explosion; Dissic's fragments as an option.
6. **Ordinary battery weapons** may recharge between slow shots as amps do; `06` should be checked.
7. **Hit-scan or projectile:** WF lists Rahn as hitscan, the module as projectile. The wiki's testing page lists Rahn and Sirocco as hitscan, the module both as projectile. This affects travel time only; both sources agree that the bonus adds.
8. **The owner's page-before-module default** (decisions §2.3) decides R3-AMP-13 and is not confirmed yet.

- Verification: confirmed (2026-12-29): all eight points are still open after this pass. Point 1: the wiki gives no clear bucket for any of them. Point 7: WF marks Rahn as hitscan; it says nothing for the Sirocco.
9. **Status effects on the target** (added by verifier): the wiki does not say whether Cold's crit damage and Puncture's crit chance on the enemy help amp hits. `W:Amp_Guide` only speaks of priming enemies with Puncture or Viral by amp. Default: yes, like any attack; flagged.

## 10. Verification

One pass on 2026-12-29 by a second agent; nothing was tested in the game.

**Rebuilt by script**

| What | Rows or numbers | Differed |
|---|---|---|
| Part table 3.1 from `Module:Weapons/data/modular` | 23 rows, 16 parts | 0 |
| Reference table in section 6 (own simulation) | 15 rows, 180 numbers | 1 (Exard with Plaga: 3,306, not 3,052) |
| Test vectors | 7 | 0 |
| Energy maxima, regained energy, conversion example, CO ratios, ramp level, Sirocco and Exard figures | all in the text | 0 |
| Shields and health of the enemies in section 5 from `Module:Enemies/data` | 4 records | 0 |
| WF rows r489 to r506 | 17 rows with data | 0 |
| First tick against the page values of AC-78 | 21 beams | new, see R3-AMP-12 |

**Read by hand:** all part, brace, arcane and artifact pages used, the five Focus pages, the enemy pages of section 5, the Warframe-side pages of 4.6, the spec sections named in each finding, and register rows AC-32, AC-44, AC-48, AC-78. Dates of 15 pages and the module come from the page histories.

**Verdicts on the 16 findings:** 10 confirmed (01, 02, 03, 05, 06, 07, 08, 11, 14, 16), 6 corrected (04, 09, 10, 12, 13, 15), none refuted. 03 and 05 are confirmed with reservations. Two findings added: 17 and 18.

**Could not be checked**
- The forum thread behind R3-AMP-03 and `semlar.com/ampcalc` (network policy).
- Every bucket marked "assumed", and every statement of the wiki that gives no test. In the whole file only the WF rows are first-hand test reports.
- Whether further Warframe effects reach amps on pages that are not in the cache.

## 11. Refuted during verification

- "Weapons that deal Void through Xaku do not have it [the second effect]" (section 5): they have one part of it, the reset of Sentient adaptation.
- "For Warframe weapons, not amps" (R3-AMP-15): Rain of Arrows and Cogron also work with amps.
- Exard with Plaga, 3,052 sustained (section 6): 3,306.
- "Beam ramp from 20 % to 100 % (tested)" for Klamora (3.1): the sheet gives only its first tick.
