Status: cross-checked (2026-12-28, one verifier pass)

# Audit 2026-12-28: Ranged weapon edge cases and detection patterns

## 1. Scope and method

**Covered:** primary, secondary, arch-gun, companion (robotic), kitgun and exalted ranged weapons: 434 weapon records
with 893 attacks (`Slot` in Primary, Secondary, Archgun, Archgun (Atmosphere), Robotic).

**Spec read:** `06` in full except the test vectors (only TV-06-20 to 22), plus the sections of `00`, `02` and `04` that
the grep hits pointed to (`02` §4.1, §4.5, §4.7.2, §4.10; `04` §2.5, §2.14, §3.2, §5.12; `00` §1.4, §6.1, §6.2).
Every weapon, mod or effect that this file calls "missing" was searched by name in all of `docs/mechanics/`.

**Data:** a python3 Lua-table parser over `Module_Weapons_data_{primary,secondary,archwing,companion,modular,misc}.lua`
and `Module_Modular_data.lua`. I counted every field, listed fields used by 40 attacks or fewer, ran the spec's rules for
triggers (4.2), parents (E-6.23) and child counts (E-6.24) as code, and printed every attack for reading by eye. I also
downloaded the module revisions that were live before the spec's review (primary 2824271, secondary 2820918, archwing
2822807, companion 2820921, modular 2821326) and diffed them against the current files.

**Wiki pages:** I fetched the raw text of every ranged weapon page linked from the modules and all ranged Incarnon Genesis
pages (about 490 pages, now in the shared cache). I did not read them all in full. A script removed boilerplate and printed
the lines that match mechanic words (stack, on kill, gauge, ramp, multishot, headshot, fire rate and so on); I read that
output and opened the flagged sections. A mechanic described in unusual words can therefore still be missing here.

**Citations:** `W:<Page> L<n>` is a line of `research/external/cache/wiki/<Page>.wiki`. `M:` is a data module.
`JS(v5.07)` is the new inspiration bundle. "Page text older than the spec" means that I checked through the MediaWiki API
that the quoted text was already in the last revision before 2026-11-24, so the spec missed it; it did not go stale.

**Not covered:** operator amps (24 records in `modular` and `Sirocco`, not a spec scope item I could find), railjack
weapons, melee, the Incarnon evolution perks II to V (only the form itself, EVO 1), weapon augment mods, Condition
Overload ratios (another audit), and the full Update 45 change list (I read only lines that concern ranged weapons).
Nothing here was tested in game.

**Verification pass (2026-12-28):** a second agent opened the cited page lines, re-parsed the cached modules with python3,
re-downloaded the old module revisions and repeated the diff, and reran the calculations. All 32 findings have a verdict; no
finding was refuted as a whole, five sub-claims were (section 8), and AUD-RG-33 was added. "Confirmed" means that the source
says it and the spec does not; it does not mean tested in game.

## 2. Findings

### AUD-RG-01 Weapon passives are almost entirely missing from the effects catalogue
- Severity: critical
- Kind: gap
- Spec location: `04` §5.12 (line 1654), "Weapon passives and Incarnon perks owned here"; `06` 7.2 (line 844) delegates
  "their counters are weapon passives, `04`"; `06` 6.7 (line 759) "the 3-charge damage multiplier is a `04` passive"
- Spec says: §5.12 has rows for Cedo, Gotva Prime, Sagek Prime and zoom levels as innate ranged weapon passives. AX-52
  aimed crit, Synapse, Chakkhurr and Knell are in `02`, Reconifex in `04` §6.
- Evidence: the wiki pages describe innate combat passives on many more weapons; Table 3.A lists them with the quote line
  and a proposed bucket. grep of `docs/mechanics/` finds no value for any row marked "no". The largest:
  - Dread, normal form: "After landing 2 consecutive hits ... within 5 seconds, all subsequent shots will deal 2x total
    damage. After 90 consecutive hits, this is increased to 3x total damage" (`W:Dread` L19). The Incarnon form does not
    use it (L20). Read literally ("subsequent shots"), the spec's Dread number is half of this from the third hit on; whether the
    second hit itself already counts is test 6.2.
  - Dual Toxocyst: Frenzy, 3 s after a headshot, "+150% Fire Rate ... multiplicative to other sources of fire rate",
    "Infinite Ammo", "+100% Toxin damage" (`W:Dual_Toxocyst` L11-18). The data `FireRate` is 1, the unbuffed value.
  - Two references dangle: Battacor's charge multiplier ("3 charges does 3x damage", `W:Battacor`) and Arca Scisco's
    Target Analysis are delegated to `04`, which has neither.
  The inspiration has a generic mechanism for this: `getStatFromUnique`, with a `WITH_COND` branch
  (JS(v5.07) L12395-12402), reads keys such as `flat_crit_chance`, `speed_mult`, `ammoEff` and `reloadTime` from its weapon
  data. Which weapons use them is not visible, because that JSON is served remotely.
- Proposed correction: add the rows of Table 3.A to `04` §5.12, keyed by weapon slug and attack filter, each with a T-02
  class ((b) own events or (c) external). The condition framework of `00` §6.2 already handles them. Add a data-build
  check that every weapon page whose text matches pattern P-12 (section 4) has a record or an explicit "no combat effect".
- Confidence: high that they are missing; medium on individual buckets (marked in the table). Page text older than the
  spec for Dread; not checked row by row.
- Verification: corrected (2026-12-28): opened every page of Table 3.A and grepped `docs/mechanics/` for each name; the values are absent as
  claimed (AX-52 aimed crit, Knell's crit part and Reconifex's extra hit are the only parts present). Fixed: the Dread start
  point, and in the table Athodai Prime's duration, Nagantaka's duration, Cantare's trio bonus and Enkaus's ammo refund. The
  Dread rule is an uncited editor note, added to the page on 2026-03-14 (revision 2741006 and following), so its confidence is
  medium until test 6.2. Pattern P-12, on which the proposed build check relies, was much weaker than claimed and is replaced.

### AUD-RG-02 Kitgun Tombfinger and Sporelacer lose their explosion
- Severity: critical
- Kind: flaw
- Spec location: `06` 11.1, E-6.30 (line 1274) and lines 1292-1293; D-604 (line 1469); OQ-617 (line 1506)
- Spec says: "The parts data hold one attack per chamber; whether Sporelacer and Tombfinger should be split into a direct
  attack and a radial child is unknown". The engine uses the single parts attack.
- Evidence, six sources agree on a split:
  1. `M:Weapons/data/modular` has the attack structure (with zero stats): Sporelacer (Primary) "Normal Attack" {Impact}
     plus "Explosion" {Toxin}; Sporelacer (Secondary) the same plus "Bomblet Impact" and "Bomblet Explosion"; Tombfinger
     (Primary) "Normal Attack" {Impact, Radiation} plus "Quick Shot Explosion" and "Charged Shot Explosion" {Radiation};
     Tombfinger (Secondary) "Normal Attack" plus "Explosion" {Radiation}.
  2. Pages: `W:Sporelacer` L49-50 "Shots explode in a 2.1 meter radius ... Initial hit and explosion apply status
     separately"; `W:Tombfinger` L52 "fully charged shots have a base explosion radius of 6.2 meters".
  3. The CO page measured the direct hit alone: Sporelacer (Primary) (Tremor) listed damage 127, Tombfinger (Primary)
     (Brash) 38 (`W:Condition_Overload_(Mechanic)` L351, L363). The parts data give Sporelacer Tremor {Impact 127,
     Toxin 175} and Tombfinger Brash {Impact 30, Radiation 8}: 127 is Impact only, and 30 + 8 = 38.
  4. JS(v5.07) L8073-8168 and L8338-8382 (`kitgunGrips`) hold both parts.
  So the parts data mean different things per chamber: for Sporelacer (both slots) and Tombfinger secondary the explosion is
  merged into the map (Tombfinger Ramble: parts Radiation 43 = JS 14 direct + 29 explosion). For **Tombfinger primary the
  explosion is absent**: JS adds 412 Radiation (Brash), 417 (Palmaris), 422 (Shrewd), 461 (Steadyslam), 490 (Tremor). The
  spec's number is 38 where direct plus charged explosion is 450 (factor 11.8); Tremor 116 against 606 (factor 5.2).
  5. The wiki has the same values per grip (`W:Tombfinger` L44-48), as Radiation AoE, quick shot / charged shot, with the charge
     time: Brash 30 / 412 (0.5 s), Palmaris 35 / 417 (0.5 s), Shrewd 40 / 422 (0.8 s), Steadyslam 79 / 461 (1.1 s), Tremor
     108 / 490 (1.4 s). "While charging significantly affects the explosion's characteristics, the only change to the
     projectile is damage distribution" (L50).
  6. Tombfinger secondary: "a kitgun built with Tombfinger with 180 base damage deals 91 is on direct hit and 89 with the
     splash" (`W:Tombfinger` §Secondary). 180 is Haymaker (32 + 25 + 123), and 91 / 89 is the JS split (Radiation 34 + 89).
- Proposed correction: assemble these chambers as a direct attack plus a radial child, with structure from
  `M:Weapons/data/modular`. Sporelacer: Impact to the direct hit, Toxin to the explosion. Tombfinger secondary: keep Impact
  and Puncture on the direct hit and split Radiation R by explosion = 0.75·R − 3.25, direct = 0.25·R + 3.25 (a fit that
  reproduces all five JS grips: 17, 29, 65, 89, 49; the page confirms Haymaker). Tombfinger primary: two firing variants, quick
  shot and charged shot, with the same direct hit and the explosion of the wiki list above (charged Reduction 0.7, radius
  6.2 m; quick 0.25, 1.7 m). Sporelacer secondary also splits into 3 bomblets (`W:Sporelacer` §Secondary).
  Radial rules (body part, no headshot, no CO) then apply to the explosion only.
- Confidence: high for the split and for the Tombfinger primary numbers (wiki page and inspiration agree). Medium for the
  secondary split: the page also says "~19.5% of the Radiation" is direct, which contradicts its own 91 / 89 example. The module's
  Palmaris charge time of 0.5 s is right (the page agrees; JS has 0.8). JS Gibber secondary Puncture 19 is probably a typo for the
  module's 1: the CO page lists the direct hit as 18, and 8 + 1 + 10 = 19 while JS gives 37. The Sporelacer bomblet explosion
  value is unknown; the CO page lists 9 for "Bomblet Impact" (grip not stated).
- Verification: corrected (2026-12-28): confirmed the split in `M:Weapons/data/modular`, the parts data, the pages, the CO page (L351, L363)
  and JS `kitgunGrips`; the spec leaves it open (D-604, OQ-617). Refuted the sub-claim that only the inspiration has Tombfinger's
  explosion values: the wiki page lists them per grip, quick and charged, so no arsenal reading and no copied data are needed.
  Added those values, the quick-shot variant and the secondary split formula. `M:Weapons/data/modular` still has zero stats.

### AUD-RG-03 The data modules changed after the spec was reviewed
- Severity: major
- Kind: outdated
- Spec location: `06` 4.1 to 4.3, 9.1 (lines 1015-1050), 9.2 (line 1089); all `D:` citations
- Spec says: the overrides and counts were "checked on the cached data" of 2026-11.
- Evidence: my diff of the old and current modules. Wiki edits of 2026-12-08 and 2026-12-26 changed:
  - **Parent links.** `AttackParentIndex` was added to Opticor and Opticor Vandal, the Braton and Burston families,
    Zylok, Ferrox, Tenet Ferrox, Trumna, Ambassador, Evensong, Stug, the Kuva Bramma, Zarr, Kuva Zarr, Phantasma and Kulstar
    clusters, and corrected on Battacor (1 to 2) and Onos (2 to 3). Of the 12 rows of the override
    table, Battacor, Onos and Stug "Blob Explosion" are now redundant; the 4 cluster rows and the Stug bounce now differ from the
    data; Komorex, Zymos, Paracyst and the Quanta cubes still have no link and still need their row.
  - **Different parent than the spec's override.** Cluster contacts now point to the *explosion* (Kuva Bramma contact to
    "Radial Attack", Zarr, Kuva Zarr, Phantasma and Kulstar likewise), and Stug's bounce explosion to "Incarnon Form Blob
    Explosion". Child counts do not change, but `04` rule D5a (line 351) needs a projectile parent and
    takes the CO reference from it: with the data link D5a no longer matches (an uncatalogued cluster would fall to D6, ratio 1),
    and catalogue row 202 (`co_ref = parent`), if computed from the link, gives 839/49 instead of 187/49 = 3.8163. **Do not
    delete the cluster overrides** unless D5a and `co_ref = parent` are reworded to "nearest non-AoE ancestor".
  - **Triggers.** 30 attacks gained their own `Trigger` (all fire modes of Tiberon Prime, Stradavar, Argonak, Fulmin,
    Pandero and others); `Semi` became `Semi-Auto` everywhere on attacks. The spec's name and position steps (4.2 steps 3
    and 4) now decide only Stug and Mausolon "Charged Shot Laser" (and the unscheduled Quanta cubes).
  - **Cluster counts.** Phantasma explosion `Multishot` 1 to 5, Kulstar 1 to 3. The once-per-chain rule still gives 5 and 3.
  - **New keys** `CalcIgnoresFireRate` (Lanka) and `CalcIgnoresReload` (Epitaph, Epitaph Prime).
  - **Values:** Opticor quick shot `ChargeTime` 0.8 and Opticor Vandal 0.24 (were absent), Tenet Detron reload 1.0,
    EFV-8 Mars 1.667, Riot-848 1.24, Laser Rifle 1.0; `EmbedDelay` no longer exists (renamed `ExplosionDelay`); the
    `Hitscan` and `Ammocost` typos are fixed.
- Proposed correction: pin a module revision per slot in the data build, regenerate the 4.2, 4.3 and 9.1 tables against it,
  and make the build fail when an override contradicts or repeats the data, so that the tables shrink as the wiki improves.
- Confidence: high.
- Verification: corrected (2026-12-28): re-downloaded revisions 2824271, 2820918, 2822807 and 2820921 and diffed them against the cache. All
  listed changes are there: 33 changed parent links, 30 attacks that gained a `Trigger`, 3 cluster counts, 3 `CalcIgnores*` keys,
  5 reloads, 2 Opticor charge times, the renamed keys. Fixed two statements: "most override rows are redundant" (3 of 12 are) and
  what D5a does with an explosion parent. New records since then: Rauta Prime, Vondar, Corecracker, Stena-Zix.

### AUD-RG-04 Lanka: the "infinite fire rate" marker is gone from the data
- Severity: major
- Kind: outdated
- Spec location: `06` 4.1 (line 146), E-6.12 CHARGE (line 612), EC-06-06, TV-06-22
- Spec says: Lanka "`FireRate = math.huge`", so `τ_{i+1} = s_i` and EFR = 1/CT.
- Evidence: current `M:Weapons/data/primary` Lanka has `FireRate = 1` on both attacks and `CalcIgnoresFireRate = true` on the
  weapon (revision 2827736 of 2026-12-08, "Updated Lanka to use CalcIgnoresFireRate key"). The game rule is unchanged:
  "Calculation for true fire rate for Lanka which does not have a delay between charged shots" (`W:Fire_Rate` §Fire Rate and
  Charge Time). An engine that reads the data as specified computes a cycle of 1 + 1 = 2 s instead of 1 s: half the DPS.
- Proposed correction: field map row "`CalcIgnoresFireRate = true` → the 1/FR term is 0 on CHARGE attacks"; keep FR0 = 1 for
  anything that needs a number (Internal Bleeding). Also map `CalcIgnoresReload = true` → no-reload weapon (replaces the
  Epitaph hand entry). "Charged Shot" now also has the 400-600 m falloff.
- Confidence: high.
- Verification: confirmed (2026-12-28): Lanka has `FireRate = 1` on both attacks and `CalcIgnoresFireRate = true` (old revision: `math.huge`);
  `W:Fire_Rate` L108 states the no-delay rule. E-6.12 with FR = 1 gives 1 + 1 = 2 s per shot instead of 1 s.

### AUD-RG-05 Child count is squared when the data repeats the parent's pellet count
- Severity: major
- Kind: flaw
- Spec location: `06` 9.2, E-6.24 (line 1058), `f(a)` rule
- Spec says: `n_child = n_inst(parent) · f(a)`, `n_inst = p_i` for a projectile parent, and `f(a) = m_a` when the child's
  data `Multishot` is above 1 and "no child between a and the firing attack has applied its own".
- Evidence: some records store the parent's innate pellet count on the child too. The rule then multiplies twice.
  - Kompressa and Kompressa Prime: "Normal Attack" `Multishot` 4, "Explosion" `Multishot` 4. E-6.24 gives 4 × 4 = 16
    explosions per shot. The page says "Innate multishot of 4 bubbles" and each bubble explodes, so 4. The CO table agrees:
    Kompressa Prime radial listed as 184 = 4 × 46 (`04` line 701). Base damage per shot 680 instead of 176 (×3.9).
  - Coda Catabolyst reload grenades: impact 3, explosion 3 → 9. Page: "Reload throws 3 grenades" (`W:Coda_Catabolyst`).
    From empty 5,955 instead of 2,007 (×3.0).
  - Cortege and Cortege (Atmosphere) "Grenade Impact" 3, "Radial Attack" 3. Page: "a trio of grenades" (`W:Cortege` L19).
- Proposed correction: `f(a) = m_a` only if `m_a > 1` **and** the firing attack's own data `Multishot` differs from `m_a`;
  if they are equal, `f(a) = 1`. This keeps every cluster weapon right (their firing attack has `Multishot` 1). I checked
  all chains with a repeated count: they are the 6 chains above (5 weapon records) and Zymos's spore pair. Zymos hangs off
  "Normal Attack" (`Multishot` 1) through the hand override, so it stays a true split and is already right.
- Confidence: high.
- Verification: confirmed (2026-12-28): scripted all parent chains; exactly these 6 chains (5 records) repeat the firing attack's count.
  Pages: "Innate multishot of 4 bubbles" (`W:Kompressa` L16), "Reload throws 3 grenades" (`W:Coda_Catabolyst` L15), "trio of
  grenades" (`W:Cortege` L19). Recomputed 680 / 176 and 5,955 / 2,007. The proposed rule keeps all 6 cluster weapons right.

### AUD-RG-06 Child count is undefined for parents without a `ShotType`
- Severity: minor
- Kind: ambiguity
- Spec location: `06` 9.2, E-6.24 (lines 1058-1061)
- Spec says: `n_inst` is defined for `Hit-Scan`/HELD and for `Projectile` parents only.
- Evidence: six gauge-gated firing attacks with explosion children have no `ShotType` in the data: Trumna and Trumna Prime
  "Grenade Impact", Cortege ×2 "Grenade Impact", Morgha ×2 "Charged Shot".
- Proposed correction: hand value `Projectile` for these six (all are grenades or mortars on their pages), and a build error
  for any new parent without `ShotType`.
- Confidence: high on the data. Whether multishot multiplies these grenades is not stated for the alt-fires (UNVERIFIED).
- Verification: confirmed (2026-12-28): the script finds exactly these six among the in-scope weapons (Thermian RPG is outside the scope and
  has a parent index without an attack).

### AUD-RG-07 Larkspur alt-fire and Lizzie waves are classified as beams
- Severity: major
- Kind: flaw
- Spec location: `06` 4.2, resolution step 2 (line 196); 7.1 "ramp is applied by trigger class regardless of `ShotType`"
- Spec says: "a weapon string without `/` applies directly", and only otherwise is `ChargeTime` checked.
- Evidence: weapons whose simple weapon trigger does not fit a second attack:
  - Larkspur and Larkspur Prime (space and atmosphere, 4 records): `Trigger = "Held"`; "Alt-Fire Projectile Impact" is a
    `Projectile` with `ChargeTime` 0.5, cost 10 and no own trigger → HELD, so no charge time and a beam ramp. Page: "Alternate
    Fire charges and releases an energy grenade" (`W:Larkspur`). Rate 1.0/s instead of 0.667/s (Prime 2.0 instead of 1.0),
    then multiplied by a ramp that does not exist.
  - Lizzie "Viral/Magnetic/Cold/Corrosive Wave": `Projectile`, inherits `Held` → a 5.33/s beam. They are fired by casting an
    ability while aiming (`W:Lizzie` L16: "While aiming, casting abilities fires a Viral (1)
    ... sonic projectile").
- Proposed correction: move the `ChargeTime` test before "a weapon string without `/` applies directly", and require
  `ShotType = Hit-Scan` (or an explicit attack `Trigger = Held`) for an *inherited* HELD class. Onos "Incarnon Form Held
  Damage" keeps HELD because it has its own `Trigger`. Lizzie waves: hand entry, class "ability-triggered", scheduled like a
  gauge-gated attack (one use, further uses from T-42).
- Confidence: high.
- Verification: confirmed (2026-12-28): the four Larkspur records are the only firing attacks with `ChargeTime` under a simple non-charge
  weapon trigger, and with the Lizzie waves the only inherited HELD projectiles besides the Catabolyst reload grenades, which 9.5
  already handles. Rates recomputed: 0.667/s and 1.0/s. `W:Larkspur` L18, `W:Lizzie` L16 as quoted.

### AUD-RG-08 Scyotid's alternate fire becomes a child of its primary
- Severity: major
- Kind: flaw
- Spec location: `06` 9.1, E-6.23 third rule (lines 1017-1018)
- Spec says: an AoE attack without `AmmoCost` and without a parent field is a child of the nearest earlier non-AoE attack.
- Evidence: running the rule on current data leaves two implicit links. Scyotid "Semi" (`AoE`, own `Trigger` "Semi-Auto",
  `FireRate` 1.6, no `AmmoCost`, `AttackParentIndex` removed by the 2026-12-26 edit) is attached to "Auto", so every primary
  shot (4 projectiles) would also spawn 4 instances of 40 Toxin. The page describes a separate mode: "Alternate Fire throws a
  webbed snare", "Consumes 4 ammo per shot", "Damage is not affected by mods" (`W:Scyotid` L9-13). The other implicit link is
  Simulor "Orb Merging Damage" → "Orb Launch": the page says orbs "must be combined at least once to deal any damage".
- Proposed correction: an attack with its own firing `Trigger` (anything but `DoT`) and no `AttackParentIndex` is always a
  firing attack. With current data the third rule then decides only Simulor "Orb Merging Damage" (no `Trigger`, no parent), so
  give that attack a hand record before deleting the rule, or it becomes a firing attack. Hand
  data: Scyotid alt cost 4, `unmoddable_damage = true`.
- Confidence: high.
- Verification: corrected (2026-12-28): the script leaves the same two implicit links; the old module revision had `AttackParentIndex` 1 on
  "Semi", so the error existed before too. Page L9-13 as quoted ("Damage is not affected by mods"). Fixed the conclusion:
  deleting the rule needs a Simulor record first.

### AUD-RG-09 Five attack modes with a time or hit gauge are scheduled as continuous fire
- Severity: major
- Kind: gap
- Spec location: `06` 6.7 (lines 741-760), hand list in 4.3 (line 238); 11.3 (line 1309) "Glory, Noctua | infinite |
  data trigger"
- Spec says: gauge-gated attacks are Trumna, Battacor, Higasa, Sepulcrum, Mausolon, Morgha and Cortege alt-fires, all filled
  by kills, "because kills are external events not modelled by the schedule".
- Evidence:
  - Noctua "Active Attack" (2,750 base): "Requires a fully filled meter ... takes 60 seconds to completely recharge. Hitting
    enemies with the primary fire reduces recharge time by 1 second per hit" (`W:Noctua_(Weapon)` L15). The spec fires it at
    the data rate, 1 per second.
  - Grimoire "Active Attack": the same with 45 s (`W:Grimoire` L23). The data's 350 damage is 280 in game (L19), and the
    orb strikes once per second, not affected by fire rate (L16, L28).
  - Nunchasa "Alt-Fire" (new in 44.1): 5 charges; "direct hits generating half a charge and weak point hits one charge",
    multishot counts (`W:Nunchasa` L7-8).
  - Vondar "Alternate Fire" (new in 45): "Requires 18 primary fire hits to charge a gauge ... Does not use ammo"
    (`W:Vondar` L10-11). The data give it `AmmoCost = 1`.
  - Glory "Alternate Fire": "detonates Judgments", which each shot applies with 10 % chance (`W:Glory` L17-19). The spec
    schedules it at 1.67/s.
- Proposed correction: extend E-6.14a with a fill model: `gauge = { size, per_hit, per_weak_point_hit, per_second }`. These
  gauges fill from the player's own hits, so unlike kills they **can** be computed: with the primary firing, uses per second
  = (per_second + per_hit · hits per second)/size. Report "damage per use" and, when T-42 is 0, offer the computed rate as
  the default. Noctua: size 60, 1 per second, 1 per hit. Grimoire: 45. Nunchasa: 5, 0.5 per hit, 1 per weak-point hit.
  Vondar: 18, 1 per hit (whether each of the 6 projectiles counts is not stated; UNVERIFIED).
- Confidence: high that they are gated.
- Verification: confirmed (2026-12-28): all five page statements are as quoted (`W:Noctua_(Weapon)` L15, `W:Grimoire` L16-28, `W:Nunchasa` L7,
  `W:Vondar` L10-11, `W:Glory` L17-19), and none of the five is in the 4.3 list. Grimoire multishot hits also fill the meter (L24),
  its explosions do not (L26). Nunchasa's charge also counts Blast procs (L8). Glory's alt-fire scaling is AUD-RG-33.

### AUD-RG-10 Noctua's four seeking fragments are not modelled
- Severity: major
- Kind: gap
- Spec location: `06` 11.3 (line 1309); no hit for "fragment" with Noctua anywhere in `docs/mechanics/`
- Spec says: nothing; one projectile of 250 Slash per shot.
- Evidence: "On impact with an enemy, the shot splits into 4 fragments that seek enemies within 20 meters at a 60 degree angle.
  Multiple fragments may target the same enemy if fewer than 4 enemies are within seeking range ... Fragment damage and other
  stats appear to be identical to the main projectile" (`W:Noctua_(Weapon)` L10-12). One fragment set per main hit, so
  multishot 2 gives 8 fragments. No data attack exists. If all four return to the single target, damage per shot is 5×.
- Limit: "While Punch Through is above 0, the projectile will not create page fragments on striking a target, and will only
  spawn page fragments if it pierces through and hits a second target" (L42).
- Proposed correction: hand child "Fragment", 4 per parent projectile, same stats as the parent, with a hit-count toggle
  (TG-RG-03); count 0 on a single target when the modded punch through is above 0.
- Confidence: high that the fragments exist; low on whether they can hit the enemy that was struck.
- Verification: corrected (2026-12-28): L10-12 as quoted and no hit in the spec. Added the punch-through exception, which the researcher
  missed and which turns the fragments off for single-target use.

### AUD-RG-11 Tenet Plinx alt-fire is ten times too low
- Severity: major
- Kind: contradiction
- Spec location: `04` §3.2 (line 845) `1 + x·(Mag_mod − Mag_base)`; `04` row 129 (line 710) base 1000; `06` TV-06-21(b)
- Spec says: the magazine factor is 1 at the base magazine and `x` comes from "data".
- Evidence: the module has "Alt-Fire" Impact 100 and "Alt-Fire AoE" Radiation 100 (old and new revisions). The page: "the
  attack deals 100 Impact on contact and 100 Radiation on explosion, multiplied by the magazine capacity", "Damage bonus is
  multiplicative to other damage buffs" (`W:Tenet_Plinx` L11, L40, L45-46). At the base magazine of 10 this is 1000 + 1000;
  the spec gives 100 + 100. No module field `x` exists; the formula was taken from JS(v5.07) L14616-14620, which works on the
  inspiration's own (already multiplied) base damage. The spec's CO row for the same attack lists 1000, so the two parts of
  `04` disagree with the module by a factor of 10.
- Proposed correction: G factor = `Mag_mod` (modded magazine, 10 at base) on both the impact and the AoE of the alt-fire,
  relative to the module damage. Also: "will only fire if the magazine is full" (L39).
- Confidence: high. Page text older than the spec.
- Verification: confirmed (2026-12-28): module 100 / 100, page L11, L40, L45-46 as quoted ("10x and 2x higher damage than what is
  respectively listed"). The JS formula is not wrong in itself: with its base of 1000 and x = 0.1 it equals `Mag_mod`/10 · 1000;
  only the combination with the module's base 100 is. Row 129 (1000) is the value after the factor.

### AUD-RG-12 Phenmor's Incarnon form spools *down*
- Severity: major
- Kind: gap
- Spec location: `06` 7.3 and 6.6 ("a form never spools"); no hit in `docs/mechanics/`
- Spec says: "Phenmor Incarnon Form" is AUTO at 13.33/s for 408 rounds.
- Evidence: "Incarnon Form's fire rates spools down from 100% to 60% over 51 shots as the trigger is held. Spool resets once the
  player stops firing" (`W:Phenmor` §Evolutions, EVO1 notes). Calculation with a linear decline: 172 shots in 20 s instead of
  267 (spec 55 % too high); the whole form lasts 49.5 s instead of 30.6 s.
- Proposed correction: allow a spool curve with `s_sp > s_end`: `r_k = FR · max(0.60, 1 − 0.40·k/50)`. Flag that burst firing
  avoids it (TG-RG-11).
- Confidence: medium-high: the page is specific about the ends and the count; the linear shape is an assumption. Page text
  older than the spec.
- Verification: confirmed (2026-12-28): `W:Phenmor` L58 as quoted; the spec has no spool-down. Recomputed 267 and 172 shots in 20 s, 30.6 s
  and 49.5 s per form. The linear shape stays UNVERIFIED (test 6.3).

### AUD-RG-13 Crossbows do get the doubled fire rate
- Severity: major
- Kind: flaw
- Spec location: `06` 5.1 (lines 283-284), EC-06-02 (line 1355), OQ-613 (line 1502)
- Spec says: crossbows "behave more similarly to rifles" (`W:Bow` L3) and get weight 1, UNVERIFIED.
- Evidence: five weapon pages say the opposite in the same words: "Counts as a bow in regards to fire rate mods, doubling the
  fire rate bonus" (`W:Attica` L12, `W:Nagantaka` L18, `W:Nagantaka_Prime` L16, `W:Zhuge` L12, `W:Zhuge_Prime` L16). The
  `W:Bow` sentence is a general remark. Attica with Speed Trigger (+60 %): 8.07/s instead of 5.87/s (spec 27 % too low).
- Proposed correction: `w_src = 2` when `Slot = Primary` and `Class ∈ {Bow, Crossbow}` (or the bow hand list). The bow
  *magazine and nock* rules stay limited to Class `Bow`, because crossbows have real magazines. The Ballistica family is also
  Class `Crossbow` but Slot Secondary; pistol mods carry no "(x2 for Bows)" text, so it is unaffected.
- Confidence: high. Page text older than the spec (checked for Attica and Zhuge Prime).
- Verification: confirmed (2026-12-28): all five lines read as quoted, and these are all the primary crossbows in the data. Recomputed
  5.872/s and 8.074/s. The five statements are identical editor text without a cited measurement, so test 6.7 stays useful.

### AUD-RG-14 Beam ramp start values are wrong for 21 weapons
- Severity: major
- Kind: contradiction
- Spec location: `06` 7.1, E-6.15 (line 800), EC-06-16 (line 1369), OQ-013
- Spec says: start 0.2 except Convectrix 0.6/0.8, Phage 0.7, Embolist 0.3, from the U22.14 patch note.
- Evidence: each weapon page has the sentence "Damage ramps up from X% to 100% over Y seconds when firing". Extracted by
  regex (33 pages). Values that differ from the spec: Table 3.B. Examples: `W:Ignis` L13 35 %, `W:Embolist` L11 45 %,
  `W:Phantasma` L31 15 %. The same pages also quote the U22.14 note in their patch history, and I found no later patch note
  that changes the values. By `00` §1.4 a DE patch note (rank 2) outranks a wiki page (rank 3), but the note is many updates
  older than the pages, and it cannot speak for the 8 weapons released after it: Phantasma, Phantasma Prime, Spectra Vandal,
  Tenet Cycron, Glaxion Vandal, Kuva Nukor, Tenet Quanta, Cortege. Only the other 13 are a real conflict. The Embolist page was
  changed on 2018-08-25 with the comment "Corrected damage ramp up value from 20% to 45%", after the patch.
  Size of the effect: mean over the 0.6 s ramp is (1 + s)/2, so 0.6 at 20 % and 0.725 at 45 %. Over a 20 s window the ramp
  costs 1.2 % at 20 % and 0.8 % at 45 %. So DPS changes by less than 0.5 %, but damage in the first 0.6 s, and with it TTK on
  weak targets, changes by up to 12.5 % (Ignis 0.675 against 0.6; Embolist 0.725 against the spec's 0.65).
- Proposed correction: take the per-weapon page values, record the conflict with the patch note in the register, keep 0.2 for
  beams without a statement (Incarnon beam forms, Enkaus, Lizzie, companion beams, kitguns). Add `ramp_time` per weapon
  (0.6 s, Basmu 0.5 s: `W:Basmu` L54).
- Confidence: medium: consistent page statements, no measurement cited.
- Verification: corrected (2026-12-28): re-extracted the values; all 21 match Table 3.B. Narrowed the conflict to 13 weapons and added the
  Embolist edit. `W:Continuous_Weapon` L20 still says "For most weapons, this lower percentage is 20%". Because taking the page
  values overrides the source ranking of `00` §1.4 for those 13, the manager should record it as an explicit decision. The effect
  is small (below 0.5 % of window DPS; up to 12.5 % in the first 0.6 s).

### AUD-RG-15 Onos: the held beam ramps up to 2.5×, not from 20 % to 100 %
- Severity: major
- Kind: flaw
- Spec location: `06` 7.1 (lines 811-813), OQ-616
- Spec says: the ordinary beam ramp (start 0.2) applies to "Incarnon Form Held Damage".
- Evidence: "Beam damage scales linearly up to 2.5x damage. Resets after releasing the trigger or firing a charged shot"
  (`W:Onos` L64). Also "Once fully charged, the Arm Cannon releases a powerful Heat shot": the held beam *is* the charge phase
  of the charge attack, and "Onos consumes 1 round per tick of damage, then 50 rounds upon releasing" (L65). "The charged beam
  will deal full damage even if there is less than 50 charges remaining".
- Proposed correction: factor `1 + 1.5 · t/T_charge`, capped at 2.5, instead of E-6.15; combine both attacks into one cycle
  (beam ticks during the charge, then the shot). The spec's "7 charge attacks per form" (350/50) ignores the beam rounds.
- Confidence: medium. The charge duration is not on the page; the data `FireRate` 0.25 of the charge attack suggests 4 s
  (UNVERIFIED). Whether a separate 20 % ramp also exists is unknown.
- Verification: confirmed (2026-12-28): `W:Onos` L63-65 as quoted; module rates 2/s (beam) and 0.25/s (charge attack). The 4 s charge time and
  a separate 20 % start remain unverifiable (test 6.14).

### AUD-RG-16 Spool data: Coda Bubonico is missing, Kuva Kohm is now sourced
- Severity: major
- Kind: gap
- Spec location: `06` 7.3 table (lines 874-894), 4.2 overrides
- Spec says: Coda Bubonico is AUTO by data (`Auto / Burst`, no `Spool`); Kohm and Kuva Kohm have "no page step".
- Evidence: "Requires a spool-up of 7 shots ... Fire rate starts at 30% of the listed value, and increases by 11.67% per shot"
  (`W:Coda_Bubonico` L9-10). A magazine of 36 takes 7.80 s instead of 6.75 s. Kuva Kohm: "Requires a spool-up of 5 and 12 shots
  before optimal fire rate and multishot", "Fire rate starts at 20% ... and increase by 20% per shot" (`W:Kuva_Kohm` L23-24),
  which confirms the spec's fallback for the family. The plain Bubonico page has no spool sentence.
- Proposed correction: override row Coda Bubonico "Auto" → SPOOL, S_sp 7, s_sp 0.30, Δ_sp 0.1167; cite `W:Kuva_Kohm` for the
  Kohm step (part of OQ-603 closed).
- Confidence: high.
- Verification: confirmed (2026-12-28): `W:Coda_Bubonico` L9-10 and `W:Kuva_Kohm` L23-24 as quoted; recomputed 7.80 s and 6.75 s.

### AUD-RG-17 Battery delays when emptied: Bubonico family and Haalvu
- Severity: major
- Kind: gap
- Spec location: `06` E-6.9 (lines 417-420), EC-06-32
- Spec says: δ0 = `ReloadDelayEmpty` if present, else `ReloadDelay`; the data have `ReloadDelayEmpty` on three weapons only.
- Evidence: Bubonico and Coda Bubonico: "1.5 second delay ... If the magazine is completely emptied, the reload delay is shortened
  to 0.1 seconds" (`W:Bubonico` L14-15, `W:Coda_Bubonico` L17-18). Under continuous fire every recharge is from empty, so T_rel
  is 0.1 + 27/9 = 3.1 s, not 4.5 s; the Bubonico cycle is 10.15 s instead of 11.55 s (sustained DPS +14 %). Haalvu: "If ammo is
  fully depleted, the weapon will enter a reload animation of 2 seconds" (`W:Haalvu` L15) against 0.5 + 150/300 = 1.0 s
  in data (cycle 13.5 s against 12.5 s if the 2 s replace the recharge).
- Proposed correction: hand `ReloadDelayEmpty` = 0.1 for both Bubonicos; Haalvu from-empty reload fixed at 2 s.
- Confidence: high for the Bubonicos: both pages state the exception twice (Characteristics and Notes, `W:Bubonico` L53-54,
  `W:Coda_Bubonico` L62-63). Medium for Haalvu: whether the 2 s include or replace the recharge is not stated.
- Verification: corrected (2026-12-28): the pages repeat the 0.1 s exception in their Notes; the researcher had said that they do not, so the
  confidence goes up. Recomputed 10.15 s against 11.55 s (+13.8 %) and Haalvu 13.5 s against 12.5 s.

### AUD-RG-18 Deployed fields overlap although only one can exist
- Severity: major
- Kind: flaw
- Spec location: `06` 6.4 returning projectiles (lines 622-625) with 9.4 E-6.25 (line 1111: "each spawned effect ticks
  independently")
- Spec says: Ferrox throws every T_ret = 2 s, and each throw's "Attraction Field" ticks for its `EffectDuration` of 30 s.
- Evidence: this makes 15 fields active at once. Pages: "Only one spear can be deployed at a time. Throwing the spear again will
  remove existing spears" (`W:Ferrox` L20; also Afentis, Afentis Prime, Scourge, Scourge Prime), "Any existing terrain-embedded
  spears are removed" (`W:Tenet_Ferrox` L17), "Can only have one deployed sphere at a time" (`W:Alternox` L10). The Ferrox field
  is also overstated in quality: "cannot deal critical hits", "flat, unmoddable 50% status chance", "not affected by
  multishot", and "Fire Rate affects the damage frequency" (`W:Tenet_Ferrox` L20-22), while the spec uses data crit 4 % × 2 and
  an unmodded tick rate.
- Proposed correction: per-child fields `max_active` (1 for these), `no_crit`, `sc_fixed`, `tick_rate_scales_with_FR`. With
  `max_active = 1` a new throw ends the old field. Two exceptions: Tenet Ferrox spears "embedded in a unit's body are not"
  removed (L17), so its limit holds only for spears in terrain; a second Alternox alt-fire does not replace the sphere but
  "will immediately detonate" it (L10).
- Confidence: high.
- Verification: corrected (2026-12-28): all "only one" lines confirmed (Scourge pages: "Only one field can be deployed"). Added the Tenet
  Ferrox and Alternox exceptions; the finding had quoted only half of the Tenet Ferrox line. "Cannot deal critical hits" and the
  fire-rate scaling are stated for Tenet Ferrox only; `W:Ferrox` L37 confirms just the flat 50 % status, so for the plain Ferrox
  they are by analogy (UNVERIFIED). Data crit 4 % × 2 on both.

### AUD-RG-19 Throw attacks ignore the magazine
- Severity: major
- Kind: flaw
- Spec location: `06` 6.4 (line 623) "no cost from the gun magazine"; EC-06-65
- Spec says: the thrown spear costs nothing and cycles at the attack `Reload`.
- Evidence: Javlok: "Throwing the spear consumes the entire magazine, then reloads the weapon", "Explosion deals 20% additional
  damage per round in the magazine", `300 × (1 + 0.2 × ammo)`, "independent of other modifiers like Serration" (`W:Javlok`
  L11-13, L47-49): 660 at the base magazine of 6, against 300 in the spec, and it grows with magazine mods. Ferrox, Scourge,
  Scourge Prime, Afentis and Afentis Prime: "consumes 1 ammo, then reloads the weapon". Only Tenet Ferrox "consumes no ammo".
- Proposed correction: Javlok throw: G factor `1 + 0.20 · Mag_mod` on "Spear Throw Explosion" (new `04` row). Cycle: attack
  `Reload` if it is the reload after the throw; for Javlok the data 0.6 s contradicts "then reloads the weapon" (1.9 s).
  The page also says "the separate reload time for the alt-fire does nothing" (`W:Javlok` L80), so use the weapon reload, 1.9 s,
  for Javlok. The alt-fire ignores ammo efficiency (L59).
- Confidence: high on the damage factor, medium on the Javlok cycle time, low on the others.
- Verification: corrected (2026-12-28): L11-13, L46-49 as quoted (660 = 300 × 2.2), "consumes 1 ammo" confirmed on Ferrox, Scourge ×2 and
  Afentis ×2, "consumes no ammo" on Tenet Ferrox. Added L80, which settles the 0.6 s question for Javlok.

### AUD-RG-20 Vadarya Prime lightning strikes have no trigger rule
- Severity: major
- Kind: gap
- Spec location: `04` row 82 (line 663, CO `none` only); `06` EC-06-79 (Primed Chamber bug only)
- Spec says: nothing on how often strikes happen; there is no data attack.
- Evidence: "Damaging an enemy has a 70% chance to spawn a lightning strike"; it can chain twice at 50 %; "If no other enemies are
  in range of the initial target, lightning that spawns will hit the initial target but then cannot chain"; "guaranteed to
  spawn after failing to trigger it after 3 hits"; damage, crit and status "identical to the primary fire"; each multishot hit
  rolls (`W:Vadarya_Prime` L14-19 and §Notes). Single target: the long-run rate with the pity rule is
  1/(1 + 0.3 + 0.09 + 0.027) = 0.706 strikes per hit, about +71 % damage. The page's two descriptions agree (0.7 · 1.75 = 0.35 +
  2·0.175 + 3·0.175 = 1.225 strikes per hit with enough enemies). Its zoom data are missing too: second zoom "+50% critical
  damage"; first-zoom shots "do not build shot combo".
- Proposed correction: hand child "Lightning Strike": one instance per parent hit with probability 0.7 plus the pity counter
  (EV 0.706), full modded parent stats without CO and without the Primed Chamber flag. Add zoom CD_rel +0.50.
- Confidence: high.
- Verification: confirmed (2026-12-28): L14-22 and L35-40 as quoted; recomputed 0.7057 and 1.225. "none" for CO is right (L17). Two details
  for the ticket: strikes from a head hit target the weak point, strikes from a body hit the centre of mass (L20-22), and
  first-zoom shots do not build combo "but do benefit from the damage increase" (L11).

### AUD-RG-21 Vectis Incarnon form: wrong number of orb hits
- Severity: major
- Kind: flaw
- Spec location: `06` 9.2 (lines 1094-1095): "Headshot AoE" headshot-only, one instance; "Embed AoE" by the general rule
- Spec says: head hit = direct + 1 headshot AoE + 1 embed; body hit = direct + 1 embed.
- Evidence: "embed an orb which instantly deals an additional 25 Cold AoE damage ... On body shots, the orb remains embedded for
  2.5s, dealing another 2 ticks of 25 ... On headshots, the orb instead explodes after a 0.4s delay, dealing 2 simultaneous hits
  of 150 Cold damage" (`W:Vectis_Incarnon_Genesis` L47). Vectis Prime base: head 150 + 25 + 2·150 = 475 (spec 325); body
  150 + 3·25 = 225 (spec 175). The forced Cold procs scale the same way.
- Proposed correction: hand counts: headshot AoE ×2 at +0.4 s; embed ×1 at once, plus ×2 more on non-head hits (spacing not
  stated; assume 1 s).
- Confidence: high. Page text older than the spec.
- Verification: corrected (2026-12-28): L47 as quoted; 475 / 325 and 225 / 175 recomputed from the Vectis Prime record. Two additions. The page's
  150 / 25 fit only Vectis Prime: the module gives plain Vectis 5 Cold on all three form attacks (old and new revision), so the
  counts apply to both weapons but the base values differ and plain Vectis's are UNVERIFIED. The page gives the headshot AoE 70 %
  falloff (L54), the module `Reduction` 0.

### AUD-RG-22 Reload-recall weapons: Riot-848 and Cantare
- Severity: major
- Kind: flaw
- Spec location: `06` 9.2-9.3 (Riot-848 "Radial Attack", data parent 1); 9.5 (only Catabolyst is reload-triggered);
  EC-06-77 (Cantare: "not modelled")
- Spec says: Riot-848's 48 Blast explosion follows each shot at once.
- Evidence: "Bullets lodge into surfaces. Upon reloading, the bullets explode in a 1.5 meter radius before flying back"
  (`W:Riot-848` L8), up to 32 embedded; "only the explosions from the final shot benefit from Synth Charge" (L32). The explosion
  is 80 % of the listed damage (48 of 60), and it happens at reload, only near lodged rounds; whether rounds that hit an enemy
  explode is not stated. Cantare: "Upon reloading, the blades return and damages anything in their path ... with an enhanced
  Critical Chance set to 300%", up to 30 blades, multishot included, and Synth Charge "will affect all returning blades if
  reloading from empty" (`W:Cantare` L10-15). This second hit of every knife is absent from the spec's damage.
- Proposed correction: a `recall` child class: instances = rounds (× multishot for Cantare) fired since the last reload, all at
  reload start, multiplied by a recall hit fraction (TG-RG-04). Cantare recall: CC set to 3.00, same rule as Gotva Prime.
- Confidence: high on the timing; the hit fraction cannot be known.
- Verification: confirmed (2026-12-28): `W:Riot-848` L8-14, L32 and `W:Cantare` L10-15 as quoted; module Riot-848 12 + 48. Add to the rule: with
  32 rounds embedded, each further round "will cause the earliest round to automatically detonate" without a reload (L13), so with
  enough multishot part of the explosions come during the magazine.

### AUD-RG-23 Knell's status bonus is in the wrong bucket
- Severity: major
- Kind: flaw
- Spec location: `02` §4.6 (line 681): "Knell Death Knell (bucket UNVERIFIED)" in ΣSC_rel
- Spec says: the status bonus is relative to base.
- Evidence: "increasing the *final* critical multiplier by +0.5x and increasing *final* status chance by 20%. Buffs can stack up
  to 3 times" (`W:Knell` L9). The page's crit formula shows what "final" means: `1.5 × (1 + mods) + 0.5 × stacks`, and `02`
  already treats the crit part as absolute. For Knell (SC 5 %) at 3 stacks: absolute 65 %, relative 8 %.
- Proposed correction: ΣSC_abs +0.20 per stack, max 3; also infinite ammo while active. Trigger: weak-point hit, 2 s,
  `shared_lose_one`; applies to Knell and Knell Prime.
- Confidence: high.
- Verification: confirmed (2026-12-28): `W:Knell` L9, L26-29 and `W:Knell_Prime` L9, L26 as quoted ("final"); `02` line 389 already has the crit
  part in ΣCD_abs, marked UNVERIFIED, and line 681 the status part in ΣSC_rel. The crit formula on the page is explicit; for
  status the reading of "final" as absolute is by analogy with it (test 6.8).

### AUD-RG-24 Stug: stacking model missing
- Severity: major
- Kind: gap
- Spec location: `06` 9.1 (lines 1048-1049), EC-06-73
- Spec says: each shot is one blob that explodes once for 75 after 1.5 s; multishot adds blobs.
- Evidence: "After reaching 10 stacks or the lifespan running out, the blob will detonate and deal 75 - 750 damage", "Multishot
  will not shoot additional blobs, but will instead shoot blobs with an equivalent amount of extra stacks" (`W:Stug` L11-12).
  Linear totals agree in the normal form (10 × 75 = 750), so the main effects are timing (each new stack refreshes 1.5 s) and
  status rolls (one explosion per 10 stacks). In the Incarnon form, stacks cap at 5 and "A 1 / 2 / 3 / 4 / 5 stack shot will
  release 2 / 2 / 3 / 4 / 5 secondary projectiles", each bouncing up to 3 times (`W:Stug_Incarnon_Genesis` L42-44); the flat
  base damage perk applies "only once ... regardless of the number of stacks" (L55). The charged alt-fire (10 stacks, 10 ammo,
  2 s on the page, 3 s on `W:Fire_Rate`) has no data attack.
- Proposed correction: hand-modelled weapon: stack counter per target, multishot adds stacks, explosion at the cap or 1.5 s
  after the last stack.
- Confidence: medium.
- Verification: confirmed (2026-12-28): `W:Stug` L11-18 and `W:Stug_Incarnon_Genesis` L42-44, L55 as quoted; `W:Fire_Rate` L166 says 3.00 s. Also:
  a stuck blob deals 4 to 36 embed damage at once and every second (L16), which scales with the stacks and is not a single 4.

### AUD-RG-25 Phage and Phantasma multishot scales from one beam less
- Severity: major
- Kind: gap
- Spec location: `02` §4.1, E-2.1 (line 177): `MS = (MS0 + MS0+)·(1 + ΣMS)`
- Spec says: 7 × 2.2 = 15.4 for Phage with Hell's Chamber.
- Evidence: "Instead of scaling off of an innate value of 7.0, they scale off of a value of 6.0. This means that Hell's Chamber
  will increase the value from 7.0 to 14.2. This behavior is shared with the Phantasma" (`W:Phage` L41); Phantasma 6.0 → 12.0
  (`W:Phantasma` L55). The spec is 8.5 % and 10 % too high, and beam DoT scales with multishot twice.
- Proposed correction: per-weapon `ms_scaling_base` = MS0 − 1 for Phage, Phantasma and, by analogy (UNVERIFIED), Phantasma Prime: MS = MS0 +
  (MS0 − 1)·ΣMS.
- Confidence: medium: the pages say "appear to", but the Phage note was edited on 2026-07-10 "to ensure accuracy to phage". The general page `W:Multishot` does not mention it.
  Test 6.6.
- Verification: corrected (2026-12-28): both lines are as quoted and the arithmetic holds (15.4 / 14.2, 13.2 / 12.0). The note is dated, and it is
  absent from the Phantasma Prime page. The game behaviour itself is not settled by these sources; do test 6.6 before changing E-2.1.

### AUD-RG-26 New weapons need rules the spec does not have
- Severity: major
- Kind: outdated
- Spec location: `06` 6.8 (volley, Arbucep only), 11.3 (line 1313: Neutralizer is "the one exalted weapon that uses both")
- Spec says: nothing on Vondar, Corecracker, Rauta Prime.
- Evidence (Update 45, 2026-12-09):
  - **Vondar** (primary shotgun): six projectiles at once, cost 6; "Multishot increases the weapon's damage rather than
    increasing projectile count" (`W:Vondar` L13), the Arbucep rule. Alt-fire: gauge (AUD-RG-09), 6 projectiles that home for "3
    additional hits". The module's falloff (20-30 m, reduction 0) and `Range = 0` are placeholders by the editor's own comment
    (revision 2830076: "Unknown values (e.g. falloff reduction cap) set to 0"). "Galvanized Savvy mod doesnt work on Alternate
    Fire" (L26).
  - **Corecracker** (Brysko, exalted secondary): magazine 8, reload 2 s, 5 energy per shot, so Neutralizer is no longer the only
    exception. Damage multiplier 1/1.08/1.15/1.25 × Strength "additive with damage bonuses like Hornet Strike" (model 2 of `01`).
    Alt-fire is a MAG_BURST (`BurstDelay` 0.1, `BurstReloadDelay` 1); Blood Gambit's multishot is doubled for
    Corecracker (both fire modes). On-kill
    oversphere (3 beams, 7,500 Tau, 10 forced procs). The ability page calls the primary hitscan; the module says `Projectile`.
  - **Rauta Prime**: Rauta rules with a combo cap of 36 per shot instead of 28 (`W:Rauta_Prime` L9).
  - Also in Update 45: "Fixed Arbucep's passive not working with sources of dynamic multishot" and "Fixed Primary
    Compression not applying when equipped on Archguns", "... on weapons with an area of effect Alt-Fire (ex: Stahlta and Tenet
    Tetra)" (`W:Update_45:_Tau` L3902-3905).
- Proposed correction: add the three weapons; make `ms_as_damage` a data flag (Arbucep ×2, Vondar); replace the "one exalted
  weapon" sentence by the rule "exalted with `Magazine > 0` and `Reload > 0` uses both".
- Confidence: high; Vondar's falloff is unknown.
- Verification: corrected (2026-12-28): `W:Vondar`, `W:Corecracker`, `W:Rauta_Prime` L9 and `W:Update_45:_Tau` L3902-3905 as quoted; module values
  match. Fixed: the Blood Gambit doubling is for the weapon, not only the alt-fire. The Rauta cap is in `07` (line 493, EC-07-08),
  so that part of the correction belongs there. Vondar's falloff is unverifiable.

### AUD-RG-27 Aim-only and hip-only fire modes are not tied to T-38
- Severity: major
- Kind: gap
- Spec location: `00` T-38 (line 1059, aiming on by default); `06` 5.9 (line 493)
- Spec says: with aiming on, every `while_aiming` bonus applies to every attack.
- Evidence: some modes exist only in one state. Aim only: Kuva Quartakk "Burst-Fire While Aiming", Quatz "Burst", Tenet Diplos
  "Lock-on Mode". Hip only: Kuva Quartakk "Full-Auto" ("Hip-fire shoots fully-automatic rounds", L8), Quatz "Auto" (L11), Tenet
  Diplos normal attack. Aiming impossible: Pandero and Pandero Prime alt-fire ("Aiming will be disabled ... cannot benefit from
  Acolyte Mods", `W:Pandero` L39), Tenet Detron burst (L43), Athodai alt-fire ("Prevents zoom ... prevents the buffs from
  Hydraulic Crosshairs and Sharpened Bullets", L17-18), Vasto Incarnon form ("cannot Zoom"). For these the spec grants bonuses that the game
  does not. AX-52 is the reverse: "When hip-firing, the weapon has +75% ammo efficiency" (`W:AX-52` L8), not in the spec.
- Proposed correction: attack field `aim_state ∈ {any, aim_only, hip_only}` (hand list above). It overrides T-38 for that
  attack: hip_only → all `while_aiming` effects off; aim_only → on.
- Confidence: high.
- Verification: corrected (2026-12-28): every quoted line confirmed. Removed Regulators: `09` (lines 428-434) already makes the on-aim mods
  illegal there through the `NO_AIM` tag. The other modes share a weapon with a mode that can aim, so build legality cannot help
  and the per-attack field is needed.

### AUD-RG-28 Charge and burst timings that fire rate does not change
- Severity: minor
- Kind: gap
- Spec location: `06` 5.3, E-6.4 (line 315: only Phantasma) and 5.4, E-6.5
- Spec says: only Phantasma's charge time is fixed; every burst delay shrinks with fire rate.
- Evidence: Aeolak alt-fire: "Charge time is not affected by fire rate mods" (`W:Aeolak` L12). Burst Laser: "Actual fire rate of
  this weapon is not affected by fire rate mods. Instead, these mods affect delay between bursts" (`W:Burst_Laser` L25), so BD
  stays 0.4 s: 2.47 shots/s at +60 % instead of 3.27 (spec 33 % too high). Mutalist Cernos cloud: "5 Toxin damage per second,
  unaffected by Fire Rate" (agrees with the spec).
- Proposed correction: `ct_fixed` for Aeolak "Alt-Fire"; `bd_fixed` for Burst Laser, and by analogy Prisma Burst Laser and Burst
  Laser Prime (UNVERIFIED for those two).
- Confidence: high for Aeolak, medium for Burst Laser (page last edited 2025-05).
- Verification: confirmed (2026-12-28): both lines as quoted; recomputed 2.47 and 3.27 shots/s.

### AUD-RG-29 Ammo costs where page and module disagree
- Severity: minor
- Kind: contradiction
- Spec location: `06` 5.6, field map `AmmoCost`
- Spec says: use the data value.
- Evidence: Kuva Nukor: module 1, page "Consumes 0.5 ammo per tick" (`W:Kuva_Nukor` L12): magazine 7.7 s against 15.4 s of fire,
  sustained DPS about +11 % with the page value. Enkaus alt-fire: module 1, page "consumes 15 ammo". Buzlok beacon: absent
  (default 1), page 1. Bubonico burst: "Each shot in the burst consumes 3 rounds (9 rounds per burst)" (`W:Bubonico` L47)
  confirms the spec's per-shot reading and closes that part of OQ-605.
- Proposed correction: hand overrides Kuva Nukor 0.5 and Enkaus "Alt-Fire" 15, flagged; close OQ-605's Bubonico part.
- Confidence: medium (Kuva Nukor), high (Enkaus, Bubonico).
- Verification: confirmed (2026-12-28): `W:Kuva_Nukor` L12, `W:Enkaus` L9, `W:Bubonico` L47 and the module values as stated; Kuva Nukor sustained
  +11.5 %. The U32 patch text "increased the alt fire ammo requirement per projectile" (`W:Bubonico` L125) supports per shot.

### AUD-RG-30 Headshot-only and 1×-headshot lists need new entries
- Severity: minor
- Kind: outdated
- Spec location: `06` 9.2 headshot-only children (line 1094); `02` §4.5 list (lines 621-633)
- Spec says: headshot-only: Zymos and Vectis. 1× list includes "Ignis and Ignis Wraith".
- Evidence:
  - Artemis Bow and Prime: "Concentrated Arrow (Un)Charged Headshot Explosion" (500 Blast) is a headshot-only child by name and
    page ("on headshots, ... releases a Blast explosion", `W:Artemis_Bow_(Weapon)` L16) but not in the hand table. The attacks
    "Concentrated Arrow ..." exist only with that augment, and then the 7-arrow "Base" attacks do not.
  - Not on the 1× list: Nunchasa alt-fire ("Has a headshot multiplier of 1x", L11) and both Sporelacer direct hits (`W:Sporelacer`
    L42). Coda Bassocyst alt-fire "does not trigger headshot conditions and does not benefit from headshot multipliers".
  - `W:Enemy_Body_Parts` L1024 now reads "Ignis (but not Ignis Wraith)"; the revision before 2026-11-24 did not. The two Ignis
    pages add that the AoE can headshot ("bug", `W:Ignis_Wraith` L17), so the sources conflict.
- Proposed correction: add the entries; detect headshot-only children by the name pattern `Headshot` (7 attacks, all correct);
  drop Ignis Wraith from the 1× list and note the conflict.
- Confidence: high for Artemis, Nunchasa and Sporelacer; low for Ignis.
- Verification: confirmed (2026-12-28): Artemis, Nunchasa, Sporelacer and Coda Bassocyst lines as quoted; the `Headshot` name pattern gives 7
  attacks. `W:Enemy_Body_Parts` reads "Ignis (but not Ignis Wraith)"; its older revision was not re-checked.

### AUD-RG-31 Incarnon gauge fill can now be computed
- Severity: minor
- Kind: gap
- Spec location: `06` 6.6 (line 728) "Charge gain is out of scope"; E-6.29 ρ = 1 for forms
- Spec says: `dps_sustained` of a form assumes endless form time.
- Evidence: the modules carry `IncarnonChargeGain` on 68 weapons (all Incarnon weapons except Stug); the spec's field map does not
  list it. `ceil(IncarnonCharges / IncarnonChargeGain)` = hits to fill (Vectis 45/10 → 5, Onos 350/30 → 12); it reproduces the pages: Laetum 216/18 = 12, Phenmor 408/34 =
  12, Felarx 60/2 = 30 (each "after N weakpoint hits"). Exceptions: Torid, Angstrum and Stug charge on direct hits (Genesis pages).
- Proposed correction: optional metric "Incarnon cycle": time to fill at the normal form's weak-point hits per second, plus 2·T_sw,
  plus form time; report the weighted DPS beside the form DPS (TG-RG-10).
- Confidence: high for the field meaning.
- Verification: corrected (2026-12-28): 68 weapons have the field and 67 have `IncarnonCharges` (Miter lacks it). Added the ceiling, which Vectis
  and Onos need to match their pages.

### AUD-RG-32 Falloff without a `Reduction`, and zero placeholders
- Severity: minor
- Kind: gap
- Spec location: `06` 8.1, E-6.20
- Spec says: r_f = data `Reduction`; no rule when it is absent.
- Evidence: Corvas "Charged Shot", Grattler and Kuva Grattler impact, Kuva Ayanga impact (space records) have ranges but no
  `Reduction`. A `Reduction` of 0 with a range is a placeholder on Vondar "Primary" (editor comment) and on Sweeper and Sweeper
  Prime (200-300 m, unclear). The placeholders in `M:Weapons/data/modular` for Sporelacer are superseded by the parts data
  (0.922, 0.90).
- Proposed correction: absent `Reduction`, or 0 on a non-AoE attack with `EndRange > StartRange` → no falloff, flagged "falloff
  unknown" in the UI when T-27 > StartRange.
- Confidence: high on the data.
- Verification: confirmed (2026-12-28): the script finds the same four attacks without `Reduction` and the same zero values.

### AUD-RG-33 Glory's alternate fire ignores base damage mods, multishot and fire rate (added by verifier)
- Severity: major
- Kind: gap
- Spec location: `01` line 203 (Glory, exalted model 1, both attacks), `04` line 1564 (Pistol Amp A "incl. Glory"), `06` 11.3
- Spec says: the alternate fire is an ordinary attack; every bucket applies to it. No exception in `docs/mechanics/`.
- Evidence: `W:Glory` §Characteristics (L20-34). The Judgment explosion "Is affected by" crit chance and damage, elemental damage,
  faction damage, status chance, damage and duration, Secondary Enervate, Encumber, Fortifier and Outburst. It "Is not affected
  by" base damage (Hornet Strike, Secondary Merciless, Deathbringer), multishot, fire rate, reload speed, Cascadia Empowered,
  Secondary Irradiate, Shiver and Surge. With Hornet Strike (+220 %) the spec is 3.2 times too high on this attack.
- Proposed correction: attack flags on Glory "Alternate Fire": A := 0, MS := MS0, fire rate locked, and the four arcanes
  excluded. Combine with the gauge treatment of AUD-RG-09.
- Confidence: high (explicit list on the page; no measurement cited).
- Verification: added (2026-12-28): found while checking AUD-RG-09; read on the page, and all "Glory" hits in the spec checked.

## 3. Per-weapon and per-attack exceptions

"Detect" says how the pipeline can find it: **D** = data field or value, **T** = regular expression on the page text (the
result needs review), **H** = hand record only. "Spec" = modelled today.

### Table 3.A Innate passives (for `04` §5.12)

| Weapon / attack | Behaviour (source) | Proposed bucket and T-02 class | Detect | Spec | Verified 2026-12-28 |
|---|---|---|---|---|---|
| Dread, normal form | 2 hits within 5 s → ×2 total, 90 hits → ×3; reset after 5 s or a full miss (`W:Dread` L19) | G, step counter over projectiles (b) | H | no | corrected (starts after hit 2; uncited note) |
| Dual Toxocyst | on headshot 3 s: FR ×2.5, infinite ammo, +100 % combining Toxin (L11-18, L37-40) | ΠM_fr 2.5; E[TOX] +1.00; infinite ammo (b) | T | no values (06 names it) | confirmed |
| Athodai, Prime | weak-point kill, 8 s (Prime 12 s): FR +1.00 additive, infinite ammo, alt-fire disabled, no refresh (L10-12, L43) | ΣFR +1.00 (c) | T | infinite ammo only | corrected (Prime 12 s) |
| Akmagnus Prime, Magnus Prime | 4 % per hit or damaging status tick: infinite ammo 4 s (L8, L14) | infinite ammo, uptime computable from hit rate (b) | T | named, no value | confirmed |
| Perigale, Prime | 4 headshots in a burst or headshot kill: infinite ammo 4 s (L12) | infinite ammo (b) | T | no | confirmed |
| Knell, Prime | weak-point hit, 3 stacks, 2 s each: CD_abs +0.5, SC_abs +0.20, infinite ammo | see AUD-RG-23 (b) | D: `SniperComboReset` without `SniperComboMin` | partly, wrong bucket | see AUD-RG-23 |
| Arca Scisco | per hit: CC_abs +0.04 and SC_abs +0.04, 5 stacks, 2 s, lose one (L8, L23) | CC_abs, SC_abs (b) | D: same as Knell | no | confirmed |
| Pyrana Prime | 3 kills in 2 s steps: 6 s, magazine ×2, FR ×1.4 multiplicative (L9, L34) | ΠM_fr 1.4; Mag (c) | T | no | confirmed |
| Buzlok | beacon hit: CC_abs +0.50 for 20 s (L10) | CC_abs (b), default on | T | no | confirmed |
| Daikyu Prime | weak-point hits: CC +2.50 additive with Point Strike and Primary Acuity (L12-13) | ΣCC_WP (b) | T | no | confirmed |
| Vesper 77 | aiming: CD +0.40 additive with Target Cracker (L8-9) | CD_rel, `while_aiming` (b) | T | no | confirmed |
| AX-52 | hip fire: ammo efficiency +0.75 (L8) | AE, `hip` (b) | T | no (aimed crit yes) | confirmed |
| Velox, Prime | innate ammo efficiency 0.20 (0.40 with Protea); reload 50 % faster from empty (L11-17) | AE (–); RS +0.50 on empty | T | no | confirmed |
| Zhuge Prime | reload 50 % faster from empty (L14) | RS +0.50 on empty | T | no | confirmed |
| Acceltra, Prime / Akarius, Prime | sprinting: RS +0.25 / +0.50, doubled for Gauss | RS (c), default off | T | no | confirmed |
| Tenet Spirex | headshot: RS +0.25, 2 stacks, 4 s (L8) | RS (b) | T | no | confirmed |
| Nagantaka, Prime | headshot kill: RS +0.50 for the next reload (L4, L10) | RS (c) | T | no | corrected (next reload) |
| Reconifex | active reload: reload takes 1 s instead of 5 (L8) | T_rel (TG-RG-07) | H | extra hit yes, reload no | confirmed |
| Battacor alt | damage × stored charges, 1 to 3 | G (06 6.7) | H | referenced, no row | confirmed (L38) |
| Javlok throw explosion | × (1 + 0.20 · rounds) | AUD-RG-19 | H | no | see AUD-RG-19 |
| Tenet Plinx alt | × magazine | AUD-RG-11 | H | wrong scale | see AUD-RG-11 |
| Evensong | kill: multishot +0.35, 30 s; +0.70 for 60 s with Cantare and Harmony (L18-19) | ΣMS (c) | T | no | confirmed |
| Cantare | recall hit: reload speed +0.20, 30 s (L16); +0.60 for 60 s with Evensong and Harmony (L17) | RS (c) | T | no | corrected (trio bonus added) |
| Afentis, Prime | field: RS +0.50, FR +0.20 to all weapons, 10 s, 40 s on kill (L17-25) | RS, FR (c) | T | no | confirmed |
| Coda Bassocyst | Mercy kill: damage +1.00 and multishot +1.00 for 20 s, additive with mods (L8, L19) | A, ΣMS (c), default off | T | no | confirmed |
| Dual Coda Torxica | spores: 50 % vulnerability to this weapon only, 20 s, applied twice to DoT (L8-9 and notes) | V +0.50 (c) | T | "value not researched" → 0.50 | confirmed |
| Glory | 10 % per shot: 50 % vulnerability, 10 s (L17) | V +0.50 (b) | T | `04` line 1532 "Jade's Judgement ... value not researched" → 0.50 | confirmed |
| Cestra Incarnon form | CC up to +2.00 with uninterrupted fire, additive with Pistol Gambit (`W:Cestra_Incarnon_Genesis` L40-41); ramp speed not stated | CC_rel ramp (b) | T | no | confirmed |
| Purgator 1 | killed enemies leave a Gas cloud worth half the killing hit | kill effect, no single-target use | T | no | confirmed |
| Enkaus | ink-stained targets below 35 % health die (bosses excluded) (L14-15); primary fire on them costs no ammo and restores 0.33 per hit (L12) | execute threshold for TTK; infinite ammo on inked targets | T | no | corrected (ammo refund added) |
| Bubonico, Coda alt explosion | status duration +9 s before mods | `03` OQ-318 | T | recorded, not modelled | confirmed |
| Cedo, Gotva Prime, Sagek Prime | | | | yes | confirmed (§2.1, §5.12) |

Signature bonuses that depend on the equipped Warframe and change damage or timing: Alternox with Gyre (multishot +0.20),
Epitaph with Sevagoth (in the spec), Knell with Harrow (magazine +1), Phantasma with Revenant (magazine +4), Velox with
Protea, Acceltra and Akarius with Gauss, Hystrix with Khora (8 % instant reload on headshot), Tenora with Octavia (20 % refill
on alt-fire headshot kill), Pandero with Octavia (RS +0.20 on alt-fire headshot kill). All **T** ("When wielded by"). The
others only change projectile speed, reserve ammo or zoom. (Verified 2026-12-28: Alternox, Hystrix, Knell, Phantasma, Tenora,
Pandero, Velox and the Gauss weapons read on their pages; "the others" not checked.)

### Table 3.B Beam ramp start (AUD-RG-14)

| Start | Weapons (page) |
|---|---|
| 0.15 | Phantasma, Phantasma Prime |
| 0.25 | Flux Rifle, Gammacor, Spectra, Spectra Vandal |
| 0.30 | Amprex, Cycron, Tenet Cycron, Glaxion Vandal, Kuva Nukor, Nukor, Quanta, Quanta Vandal, Tenet Quanta, Synoid Gammacor |
| 0.33 | Cortege |
| 0.35 | Atomos, Ignis, Ignis Wraith |
| 0.45 | Embolist |
| 0.20, as in the spec | Catabolyst, Coda Catabolyst, Coda Synapse, Synapse, Glaxion, Tenet Glaxion, Larkspur, Larkspur Prime, Ocucor, Basmu (over 0.5 s) |
| as in the spec | Convectrix 0.60 / 0.80, Phage 0.70 |
| no statement on the page (not re-checked) | Boar, Furis, Torid and Onos forms, Enkaus, Lizzie, Panthera alt, Verglas, Artax, Tazicor, Gaze, Vermisplicer |

Verified 2026-12-28: every stated value above was re-extracted from the pages and matches. Kuva Nukor and Tenet Cycron use a
different sentence ("Takes 0.6 seconds of firing to ramp up the damage from 30% to 100%").

### Table 3.C Extra damage events without a data attack

| Weapon | Event (source) | Detect | Spec | Verified 2026-12-28 |
|---|---|---|---|---|
| Vadarya Prime | lightning strike, 0.706 per hit (AUD-RG-20) | H | no | confirmed |
| Noctua | 4 fragments per hit (AUD-RG-10) | H | no | corrected (none with punch through above 0) |
| Cantare | recall of every knife, CC 300 % (AUD-RG-22) | H | no | confirmed |
| Basmu | emptied battery: 3 pulses of 10 True damage; scales with base damage and Roar, not elements or multishot; +15 % reload speed loses the third (`W:Basmu` L14, notes) | T | no | confirmed (linear falloff to 0 % at the edge) |
| Shedu | emptied battery: 100 Impact, 100 % status, base damage and faction only (`W:Shedu` L14-16) | T | forced proc only | confirmed |
| Quatz | reload from empty: 10 Electricity, 100 % status plus 1 forced proc (`W:Quatz` L15-22) | T | no | confirmed |
| Aksondol | reload: about 1 Cold proc per round spent (`W:Aksondol` L7) | T | no; matters for Cold crit bonus | confirmed |
| Cortege | flame puddle after the grenades, 1000 Heat per second for 11 s, not affected by faction or element mods (`W:Cortege` §Notes) | T | no | confirmed |
| Mausolon | "Damaging Lifted enemies causes up to 13 additional instances of direct hit damage" (`W:Mausolon` L16) | T | no | confirmed |
| Angstrum, Prisma | full charge fires the whole magazine (0.5 or 0.2 s per rocket); data hold the single rocket only | H | recorded as limit (EC-06-44) | confirmed (`W:Fire_Rate` L159, L163) |
| Stug | charged alt-fire | H | no | confirmed |
| Corecracker | oversphere on kill | H | no | confirmed |
| Grimoire | orb bolts, chains +1 per 33.3 % multishot | H | no | confirmed |

### Table 3.D Children whose number of hits depends on geometry

| Weapon | Behaviour | Spec count | Range | Verified 2026-12-28 |
|---|---|---|---|---|
| Trumna, Prime grenade | "bounces up to 7 times", data name "Grenade Bounce AoE" | 1 | 1 to 8 | confirmed |
| Latron Incarnon forms | "exploding up to 6 times" | 1 | 1 to 6 | confirmed |
| Miter Incarnon form | "projectiles ... explode twice" (`W:Miter_Incarnon_Genesis` L42) | 1 | 1 to 2 | confirmed |
| Sporelacer primary | explodes on impact and "bounce up to 2 times" | – | 1 to 3 | confirmed |
| Tenet Arca Plasmor | up to 4 bounces, can hit the same enemy again | 1 | 1 to 5 | confirmed |
| Cedo glaive | up to 11 bounces | 1 | 1 to 12 | confirmed |
| Vondar alt | 3 additional hits per projectile on "nearby enemies" | – | 1 to 4 | confirmed |
| Corinth air burst | explodes "after traveling 20 meters", "will not explode if hitting ... an enemy" (`W:Corinth` L11, notes) | 1 | 0 or 1 | confirmed |
| Morgha mortar | explodes after 14 m of travel | 1 | 0 or 1 | confirmed |
| Mutalist Cernos cloud | "On contact with surfaces, arrows spawn a small Toxin cloud" | 1 | 0 or 1 | confirmed |
| Kuva Grattler, atmosphere | infinite body punch-through: "cannot explode on enemies but must hit a surface" | 1 | 0 or 1 | confirmed |

For Corinth, a direct hit and its explosion are mutually exclusive on one target. The spec adds them.

## 4. Detection patterns

Precedence: H record > explicit data field > T pattern (reviewed) > generic default. Counts are over the 434 records.

| # | Predicate → behaviour | Covers | Wrong or silent where | Verified 2026-12-28 |
|---|---|---|---|---|
| P-01 | `AttackParentIndex` present → child of that attack | 211 attacks | cluster contacts point to the explosion (CO reference, AUD-RG-03); Komorex zoom explosion, Paracyst contact, Zymos spores still have none | confirmed |
| P-02 | own `Trigger` and no parent → firing attack | all alt-fires that carry a `Trigger` | nothing found in current data | confirmed; `DoT` triggers of Alternox excluded |
| P-03 | child `Multishot` = firing attack's `Multishot` > 1 → per-projectile copy, f = 1; child `Multishot` > 1 with firing `Multishot` = 1 → cluster split | 6 chains; 6 cluster weapons plus Zymos | would misread a true split into as many parts as the parent has pellets (none today) | confirmed |
| P-04 | `ChargeTime` on a firing attack → CHARGE, before the weapon trigger is inherited | 70 weapons | silent on Vulcax, EFV-8 Mars alt, Onos charge attack, the Gorgon family Incarnon form, and Artemis Concentrated Arrow (no `ChargeTime` in data) | corrected (Gorgon form added) |
| P-05 | inherited `Held` needs `ShotType = Hit-Scan` | 54 weapons with a held attack | none after the fix; Tenet Flux Rifle and Tenet Spirex carry the `BEAM` tag without being held, so never use the tag | confirmed |
| P-06 | `IncarnonCharges` or name prefix "Incarnon Form" → form attack; hits to fill = `ceil(IncarnonCharges / IncarnonChargeGain)` | 67 weapons with the field, plus Stug | Miter and Stug need the hand magazine | corrected (ceiling) |
| P-07 | `CalcIgnoresFireRate` → no 1/FR gap; `CalcIgnoresReload` → no reload | 1; 2 | – | confirmed |
| P-08 | `AmmoCost = 0` on a firing attack with `Magazine > 0` → gauge-gated or returning, needs a hand record | 10 records | misses Trumna, Battacor, Noctua, Grimoire, Nunchasa, Vondar and Glory. Add T: `/fill\w* (gauge\|meter)\|full gauge\|charge a gauge\|alt-fire charges/`, which still misses Battacor and Glory and also hits every Incarnon page (exclude those) | corrected (T misses two weapons) |
| P-09 | `Class ∈ {Bow, Crossbow}` and `Slot = Primary` → fire-rate mods ×2; `Class = Bow` → nock cycle | 23 | Artemis Bow has class "Exalted Weapon" (hand list) | confirmed |
| P-10 | `Spool` → SPOOL; values from T `/starts at '*(\d+)%.*increases? by '*([\d.]+)%/` | 22 records with the field; the exact pattern matches 18 pages | text without field: Cestra, Coda Bubonico. Field-less and value-less: Deth Machine Rifle and its Prime. Aksomati Prime has the field but no text. Phenmor uses "spools down" | corrected (counts) |
| P-11 | T `/ramps? up .*from (\d+)%.* to 100% over ([\d.]+)/` → beam ramp | 31 pages; add `/ramp up the damage from (\d+)%.* to 100%/` for Kuva Nukor and Tenet Cycron | Convectrix alt-fire (80 %) is not captured; Incarnon beams, companion beams, kitguns: default 0.2 | corrected (2 pages missed) |
| P-12 | T, after removing bold markup, `/buff\|grant\|[Kk]ill(s\|ed\|ing)?\b\|gives a\|[Hh]ip-fir\|When (aiming\|wielded)\|highlights\|Innate \d+%\|faster from\|additional damage\|multiplied by\|chance (to\|that)\|[Bb]onus\|Critical Hit\|per (round\|shot)/` in §Characteristics → passive needs a reviewed record | 187 of 404 weapon pages, and every 3.A weapon checked except Dread and Bubonico | Dread's rule sits in §Notes; about half the hits are not passives | refuted as written (missed 19 of 44 pages), replaced |
| P-13 | name contains `Headshot` → headshot-only child | 7 attacks | none found | confirmed |
| P-14 | name contains `While Aiming`, `Lock-on` or `Zoom` → aim_only | Kuva Quartakk, Tenet Diplos, Komorex, (Sepulcrum) | misses Quatz and every "cannot zoom" mode: hand list of AUD-RG-27 | confirmed |
| P-15 | `SniperComboReset` without `SniperComboMin` → stacking passive, not sniper combo | Arca Scisco, Knell (Knell Prime lacks the field) | – | confirmed |
| P-16 | T `/headshot\W+multiplier of 1x/` on a line that is not about an explosion → 1× direct hits | Alternox, Arca Plasmor, Fulmin, Nataruk, Nunchasa, Sporelacer, Lex, Paris and Dread forms | Steflos, Cyanex and Athodai alt come only from `W:Enemy_Body_Parts` | confirmed; also hits Glaxion Vandal's AoE |
| P-17 | T `/Multishot increases .*damage (instead of\|rather than)/` → multishot is a damage factor | Arbucep, Vondar | Stug says "extra stacks" | confirmed |
| P-18 | T `/[Oo]nly (have )?one .*deployed\|existing .*removed?/` → `max_active = 1` | Ferrox, Afentis, Scourge and Alternox families (8 pages) | Cedo ("Only one glaive ... can be active at a time"); Tenet Ferrox and Alternox exceptions of AUD-RG-18 | corrected (Cedo not matched) |

**Only page text or measurement:** passives (3.A), events (3.C), ramp starts, spool steps, per-shell reload split, aim state,
gauge size and fill, `max_active`, attacks with fixed crit or status, and Tombfinger's explosion damage. The recommendation is
one curated record per weapon, seeded by the T patterns. The build stores the matched sentence and its page revision, and warns
when a later revision changes that sentence; this is how the 2026-12-26 edits would have been noticed.

## 5. Toggle candidates

"Auto" = how the default can be set without the user.

| ID | Toggle | Scope | Default | Auto |
|---|---|---|---|---|
| TG-RG-01 | Weapon passive: off / on / stacks or uptime | per weapon, one control per row of 3.A | follows T-02; off for passives that need a special action (Coda Bassocyst mercy kill, sprint reload) | from the curated record; show only on weapons that have one |
| TG-RG-02 | Consecutive-hit combo (Dread): simulated / fixed 1×, 2×, 3× | per weapon | simulated | step counter; same UI as the sniper combo T-12 |
| TG-RG-03 | Hits per projectile for bouncing, splitting or fragmenting shots (3.D, Noctua) | per attack | 1 for bounces; Noctua fragments 4 (the page says they stack on one target when fewer than 4 enemies are near), labelled unverified, and 0 when punch through is above 0 | slider range from the curated maximum |
| TG-RG-04 | Recall hits on reload (Riot-848, Cantare): fraction 0 to 1 | per attack | 1 for Riot-848 (matches the arsenal sum), 0 for Cantare | T-41 already has the right shape; add the recall child |
| TG-RG-05 | Delayed-arming explosion: direct hit or air burst (Corinth, Morgha, Kuva Grattler atmosphere, Mutalist Cernos cloud) | per attack | air burst only, not both | T-27 distance ≥ arming distance turns it on |
| TG-RG-06 | Gauge fill: computed from own hits / T-42 value / single use | per attack | computed when hits fill it (Noctua, Grimoire, Nunchasa, Vondar), single use when kills do | gauge record |
| TG-RG-07 | Active reload hit (Reconifex): off / on | per weapon | on under `all_max`, off otherwise | – |
| TG-RG-08 | Aim state per attack: auto / force aim / force hip | per attack | auto (AUD-RG-27) | `aim_state` record; user override only where the state is `any` |
| TG-RG-09 | Equipped Warframe for signature bonuses | global (build) | the frame of the build, else none | "When wielded by" pattern |
| TG-RG-10 | Incarnon metric: form only / full cycle with refill | per weapon | form only (today's behaviour) | fill hits from P-06; weak-point rate from T-03 and T-41 |
| TG-RG-11 | Trigger discipline: hold / short bursts (Phenmor form spool-down, Kohm single pellets) | per attack | hold | shown only for attacks whose spool curve falls |
| TG-RG-12 | Beam ramp source: weapon page / uniform 20 % (patch note) | advanced, global | weapon page | – |

Behaviours that need no toggle, because data or a rule decides them: child counts, crossbow doubling, Lanka, ramp starts,
battery delays, kitgun split.

## 6. Open questions for in-game testing

All in the Simulacrum, one target, body shots, no mods unless stated.

1. **Noctua fragments.** One enemy only, one primary shot. Expected damage numbers of the same size: 1 (fragments ignore the
   struck enemy), up to 5 (all return). Repeat with a second enemy 5 m away.
2. **Dread combo.** Uncharged shots at a high-health target, 3 s apart. Shot 1: X. Shot 2 or 3: 2X if the rule exists (which of
   the two shows whether the counter includes the current hit). Wait 6 s: X again.
3. **Phenmor form.** Hold the trigger for 10 s and read the charge counter. No spool-down: 133 rounds used. Linear to 60 %:
   about 92.
4. **Beam ramp.** Ignis Wraith and Embolist on a fresh unarmored target, first damage number against the plateau: 0.20 (patch
   note) or 0.35 and 0.45 (pages).
5. **Tombfinger primary.** Arsenal and damage numbers per grip, quick shot and full charge: direct 38 (Brash), explosion 30
   (quick) and 412 (charged) if the wiki page and the inspiration are right.
6. **Phage multishot.** Hell's Chamber only: sum of a merged tick against the unmodded tick: ratio 14.2/7 = 2.03 (page) or 2.20.
7. **Crossbow.** Attica, Speed Trigger rank 5, empty the 20-round magazine: 19 intervals take 3.24 s at ×1, 2.35 s at ×2.
8. **Knell.** Arsenal shows no buff; count procs over 200 shots at 3 stacks without status mods: about 65 % (absolute) or 8 %
   (relative).
9. **Kuva Nukor ammo.** Magazine 77, hold until empty: 7.7 s (cost 1) or 15.4 s (cost 0.5).
10. **Vondar gauge.** Fully charged after 3 trigger pulls that all hit (18 projectiles) or after 18? Falloff: damage at 20, 25,
    30 and 40 m. Alt-fire on a lone target: 6 or up to 24 damage numbers.
11. **Bubonico battery.** Time from the last shot of a full magazine to a full battery: 3.1 s (page exception) or 4.5 s.
12. **Riot-848.** Fire 16 rounds into an enemy, reload: are there 16 explosions of 48, or none?
13. **Miter, Latron, Trumna bounces.** Lone target on open ground, one shot, count the radial numbers.
14. **Onos beam.** Tick damage at the start and just before the charged shot, and the time between: ratio 2.5 with no 20 % start,
    or 12.5 with both.

## 7. Checked and found correct

- The once-per-chain cluster rule still gives the page counts for Kuva Bramma 3, Zarr 6, Kuva Zarr 3, Phantasma 5 and Kulstar 3
  after the module change (`W:Zarr`: "each main projectile will always produce 6 cluster bombs").
- Kohm-family cost rule `max(1, n/3)`: Twin Kohmak (magazine 80) gives 49 shots with 0.67 rounds left; the page says "49 shots,
  with one round left".
- `AmmoCost` per shot on bursts: Bubonico page confirms 9 rounds per burst; Haalvu 1.5 per shot, 3 per burst.
- Battery formula `delay + Mag/ReloadRate` equals the data `Reload` on every regenerating weapon except the known special cases
  (Basmu, Shedu, Imperator Vandal, Dex Pixia).
- Spool table values for Gorgon ×3, Soma ×2, Supra ×2, Tenora ×2, Aksomati, Cestra, Secura Dual Cestra, Kohmak, Twin Kohmak,
  Grattler, Phaedra and Imperator Vandal match the current pages.
- Basmu alt-fire costs 1 per tick (default for a missing `AmmoCost`): "Consumes 1 ammo per damage tick instead of 0.5".
- Komorex 3.5× zoom: −75 % fire rate additive with mods, removed by Cannonade.
- Lanka zoom crit is flat after mods; the combo counter includes the current shot's projectiles.
- Explosions: over 90 pages state "headshot multiplier of 1x and cannot trigger headshot conditions" (rule 9.6).
- Cernos Prime headshot bonus multiplicative, Kuva Chakkhurr additive (`02` §4.5): both confirmed by their pages.
- Glaxion Vandal, Ignis, Embolist, Catabolyst and Cortege AoE not scaled by multishot; Torid form's radius is not a second hit
  on the struck target.
- Vectis family and Exergis `ReloadDelay = 0`; Epitaph no reload; Duplex only on Tigris ×3 and Zylok ×2.
- Zylok Incarnon form is CHARGE with 0.6 s; it does not inherit Duplex (own `Trigger` in data and page agree).
- Tenet Tetra alt-fire: damage follows the *percentage* of the magazine, not magazine mods, so no factor on a full magazine.
- Per-weapon multishot-as-damage for Arbucep, and it now also takes dynamic multishot (Update 45 fix).
- Gotva Prime, Sagek Prime, Cedo and Evensong (7 Puncture) records agree with the current pages.
- Soma form `Falloff` (0, 0, 0) is harmless in E-6.20: no division by zero is reached at any d.

## 8. Refuted during verification

No finding was refuted as a whole. These sub-claims were wrong; the text above is corrected.

- **"Only the inspiration gives Tombfinger primary's explosion damage, so an arsenal reading per grip is needed"** (AUD-RG-02).
  `W:Tombfinger` L44-48 lists quick and charged explosion damage and charge time for all five grips.
- **"Most rows of the parent override table are now redundant"** (AUD-RG-03). 3 of 12 are; 5 now differ from the data and 4 still
  have no data link.
- **"Both Bubonico pages repeat the plain 1.5 s delay without the exception"** (AUD-RG-17). Both repeat it with the 0.1 s exception.
- **"Regulators receive on-aim bonuses in the spec"** (AUD-RG-27). `09` already forbids those mods with the `NO_AIM` tag.
- **"P-12 finds all rows of Table 3.A except Dread"** (section 4). The original pattern missed 19 of the 44 pages tested, among them
  Pyrana Prime, Vesper 77, AX-52, Battacor, Javlok, Coda Bassocyst and Dual Coda Torxica.
