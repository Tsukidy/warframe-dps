Status: reviewed (spec)

# Damage-calculation spec, part 08: evaluation and outputs

This document turns the per-hit formulas of `01` to `07` into numbers over time. It specifies the two evaluators of
overview section 4 in full: (a) the deterministic expected-value (EV) evaluator, including the live-count model
(certain procs plus a random part with exact presence, overview 4.2), its independence assumptions, the window walk, the
Heat model, the sequential-pellet distinct count, the ragdoll mixture and Little's law; and
(b) the event-driven Monte Carlo (MC) simulator, including its event set and order, the random number generator and its
keying, and its two passes. It defines the layer views, time to kill (TTK), every output of overview section 4.5 with an
exact formula, attack groups and "combine attack effects", the compatibility profile and the oracle procedure, the
EV-versus-MC tolerance, and the metrics the optimizer scores (not the search).

Related documents: [00-overview.md](00-overview.md) (notation, evaluation decisions this document implements, register),
[02-crit-status-multishot.md](02-crit-status-multishot.md) (crit tiers, proc counts and their EV forms, mechanic ids),
[03-status-effects.md](03-status-effects.md) (durations, caps, event order §7, DoT ticks, Heat, Blast),
[04-conditional-bonuses-and-buffs.md](04-conditional-bonuses-and-buffs.md) (CO family, condition model, extra hits),
[05-enemies.md](05-enemies.md) (enemy side, layer routing E-5.25, views §18), [06-ranged-firing-model.md](06-ranged-firing-model.md)
(ranged schedule, steady means), `07-melee.md` (melee schedule, combo), `01-damage-composition.md`, `09-build-rules.md`.

Contents:

- [1. Scope](#1-scope)
- [2. Inputs](#2-inputs)
- [3. Outputs and symbols added](#3-outputs-and-symbols-added)
- [4. Common model](#4-common-model)
- [5. Evaluator (a): expected value](#5-evaluator-a-expected-value)
- [6. Evaluator (b): Monte Carlo](#6-evaluator-b-monte-carlo)
- [7. Time to kill](#7-time-to-kill)
- [8. Outputs](#8-outputs)
- [9. Attack groups and combine attack effects](#9-attack-groups-and-combine-attack-effects)
- [10. Optimizer metrics](#10-optimizer-metrics)
- [11. Compatibility profile and oracle procedure](#11-compatibility-profile-and-oracle-procedure)
- [12. EV versus MC: tolerance and gap classes](#12-ev-versus-mc-tolerance-and-gap-classes)
- [13. Worked example](#13-worked-example)
- [14. Edge cases](#14-edge-cases)
- [15. Inspiration differences](#15-inspiration-differences)
- [16. Open questions](#16-open-questions)
- [17. Test vectors](#17-test-vectors)
- [18. Review notes](#18-review-notes)

---

## 1. Scope

**Owns** (overview 7.1, row `08`): the EV algorithm (overview section 4.2 in full: stack-count model (E-8.3),
independence, window walk, Heat window mean, sequential-pellet n, Little's law); the MC simulator (event set and order,
RNG choice and keying, two passes); layer views; TTK (layered, horizon, extrapolation, EV approximation); every output
of overview section 4.5 with exact formulas; attack groups and "combine attack effects" (T-22); the compatibility
profile and the oracle procedure (tolerances, oracle-safe scenarios); the EV-versus-MC tolerance; optimizer metric
definitions (DPS variants, TTK, max hit).

**Not owned**: every game mechanic. Per-hit damage (E-1 to E-15) is owned by `01` to `05`; schedules by `06` and `07`;
proc counts and their per-instance expectations by `02`; durations, caps, the event order inside one time point and DoT
values by `03`; condition semantics by `04`; layer routing E-5.25 by `05`. The optimizer's search algorithm belongs to
`docs/architecture/`. Where this document restates a rule of another document it cites it and adds only the evaluation
procedure.

**Stages.** No stage formula of overview 3.1 is owned here. This document drives ST-9 (layer depletion for TTK) and
decides at which time point, and with which target-state distribution, every stage is evaluated.

---

## 2. Inputs

| Input | Owner | Use |
|---|---|---|
| Resolved weapon-side stats per attack and instance kind (ST-1 to ST-7: `ratio_q[t]`, Y, F, G, G_F, CC, CDM, SC, w_s, φ_s, MS) as functions of the target state and condition state | `01`, `02`, `04` | per-instance damage and procs |
| Per-instance proc expectations `E[N_s]`, crit-weighted proc mass, `A_s` (any proc of s), `G(z)`, `P(k)` | `02` E-2.7, E-2.12, E-2.18, 4.9 | proc rates, presence, DoT mass |
| Durations D_s, tick counts N_s, first-tick delays δ_s, caps cap_s (per view, E-3.2), replacement, event order P1-P4, tick groups and "+1", Heat episode E-3.7, strip E-3.8, Blast E-3.9, Magnetic break E-3.10, distinct count E-3.12, ragdoll state E-3.13, external statuses §6.3 | `03` | stack model, DoT accounting, MC events |
| CO family, sequential-pellet rule E-4.2, condition classes and state machine E-4.8, EV steady state E-4.9, effect fields (§4.2), partial uptimes (§4.3), Secondary Enervate E-4.21, extra hits E-4.13, E-4.13a, E-4.14, Melee Duplicate E-4.15 | `04` | CO term, conditional stacks |
| Enemy pools, views (§18), effective armor E-5.10 with flat strips E-5.11 and Hydroid E-5.12, routing E-5.25, shield gate, overflow, attenuation, adaptation, per-type minimum of 1 | `05` | views, TTK |
| Schedule records (shots, reloads, hit times, flags, children, lingering ticks), EFR, N_mag, T_cyc, ρ, steady means of time-dependent multipliers; melee loops and periodic plans (`07` E-7.37) | `06` §6, §9, §10; `07` (melee) | instance stream, steady metrics |
| Toggles T-01 to T-44 (here chiefly T-02, T-05, T-06, T-22, T-29, T-41, T-43, T-44), `t_win`, `t_ttk_max`, `n_runs`, `seed` | overview 6, 2.4 | evaluation settings |

---

## 3. Outputs and symbols added

Overview symbols used with their overview meaning: `t_win`, `t_ttk_max`, `proc_rate[s]` (λ_s), `stack_mean[s]` (μ_s),
`n_runs`, `seed`, `stacks[s]` (n_s), `n_distinct` (n).

**Symbols added** (overview 0.3: domain prefix):

| ID | Symbol | Unit | Meaning |
|---|---|---|---|
| `ev_event` | e | – | proc event: the set of damage instances whose procs are applied in one P4b step (one shot, 4.2) |
| `ev_eta[s][e]` | η_{s,e} | count | expected procs of s applied by event e (all its instances; 02 E-2.18) |
| `ev_m[s][e]` | m_{s,e} | count | crit-weighted proc count of s of event e: E[Σ over procs q of s of c_q] (the "DoT mass" of `02` 4.9) |
| `ev_pi[s][e]` | π_{s,e} | fraction | probability that e applies ≥ 1 proc of s, exact from the per-instance quantities of `02` E-2.18 (E-8.2; overview 4.2), not `1 − exp(−η_{s,e})` |
| `ev_heat_v[e]` | v_e | HP | expected weapon-side Heat pool value added by e: Σ over its Heat procs of S_q·X_q (E-3.5 notation) |
| `ev_ign[e]`, `ev_end[e]` | ι_e, ω_e | fraction | probability that e ignites a Heat episode; that the episode whose last proc is e ends at t_e + D_HEA |
| `ev_noheat(A)` | Z(A) | fraction | probability that no event of the set A applies a Heat proc (E-8.5) |
| `ev_ign_rate` | r_ign | 1/s | steady ignition rate of Heat episodes (E-8.7) |
| `ev_kh[x](τ)` | P_kh(x; τ) | fraction | probability that the Heat strip counter k_h equals x ∈ {0..4} at τ |
| `ev_surv[s](ι, u)` | R_s(ι, u) | count | expected number of the DoT instances of s applied by instance ι that are not replaced by time u, per expected proc (caps, `03` §6.2; E-8.11) |
| `ev_nj` | n̄_j | count | expected distinct-status count seen by instance j of a shot (E-8.10) |
| `ev_n_ext` | n_ext | count | number of status types s with external stacks N_ext,s ≥ 1 for the whole window (overview T-43, T-06 for VIR; `03` §6.3) that the target is not immune to; such a type counts in n through n_ext, not through its group indicator (E-8.9 step 2), while its stacks still enter the group's count (E-8.3) |
| `ev_kbar(n_P)` | k̄(n_P) | count | E[k \| CC(n_P)], the expected crit tier at Puncture count n_P (`02` E-2.7, E-2.9) |
| `ev_period` | T_per | s | length of one steady period of a unit (E-8.13) |
| `rng_mech(name)` | – | u32 | FNV-1a 32-bit hash of a mechanic id string (E-8.16) |
| `mc_anchor` | (a, i, j) | – | attack index, shot index, sub-instance index of a random draw (E-8.16) |
| `mc_pass` | V, L, L0 | – | view pass, layered pass, layered pass with armor ignored (6.4) |
| `mc_time` | τ̂ | µs (integer) | event time on the integer grid of 4.3 (E-8.0a), used by both evaluators |
| `out_bin` | b | s | width of `dps_series` bins, default 1 |
| `ttk_ev`, `ttk_kappa` | T_EV, κ | s, fraction | EV TTK (event time) and overkill margin at T_EV (7.2) |
| `ttk_extrap` | – | bool | EV TTK extrapolated beyond `t_ttk_max` |
| `par_hit` | – | record | per parent hit parity record (8.8) |
| `grp` | 𝒢 | set | attack group (section 9) |
| `out_dot_landed`, `out_dot_pending`, `out_dot_credited` | – | HP | DoT accounting quantities (4.6) |
| `ev_cert[s][e]` | c_{s,e} | count | certain procs of s applied by e: forced procs of instances that exist with probability 1 and are delivered in every RAG branch of positive weight (E-8.2) |
| `ev_z[s](τ)` | Z_s(τ) | fraction | probability that no proc of s applied by an event before τ is live at τ: `Π (1 − π_{s,e})` over those events (E-8.4) |
| `ev_lam0` | λ° | count | parameter of the zero-truncated Poisson part of E-8.3, chosen so that the random count keeps its mean μ |
| `ev_rag_in[f]` | r_f | fraction | probability that event f enters the ragdoll state (E-8.27); `02`'s ρ_RAG,e (`proc_rag_p`) is computed from these |
| `ev_deb[s][ι]` | η^deb_{s,ι}, m^deb_{s,ι} | count | expected count and crit-weighted mass of instance ι's Primary Debilitate procs of s (E-8.2); the rest of η_{s,ι}, m_{s,ι} is η^o, m^o |
| `ev_pi_ord[s][e]` | π°_{s,e} | fraction | probability that e applies an ordinary proc of s, neither an extra hit's nor a Debilitate proc: the procs that pay the "+1" (E-8.11, E-8.8 o_k) |
| `ev_undamaged[e]` | P_U(e) | fraction | probability that `target_undamaged` holds at the instances of event e (E-8.9 step 4d) |

Local names (not symbols): `qnt(p)` is the sample quantile of E-8.19; `n_max` is the cap on the distinct-status count
of `03` E-3.12 (16 or 17 types).

**Output IDs added** (the output-ID namespace of overview 4.1, `dps_*`, which has no domain prefix):

| Output ID | Unit | Defined in |
|---|---|---|
| `dmg_per_shot[v]`, `dmg_per_mag[v]` | HP | 8.5 |
| `dps_series[v][k]` | HP/s | 8.1 |
| `out_dot_pending[v]` | HP | 8.7 (the symbol `out_dot_pending` of 4.6, per view) |
| `uptime[s][k]`, `stacks_mean[s][k]`, `crit_tier_dist[x]` | fraction, count, fraction | 8.3, 8.4 |
| `ttk_mc` (P_kill, median, mean of killed runs, qnt(0.05), qnt(0.95)), `shots_to_kill`, `ammo_to_kill`, `shield_regen_possible` | –, s, count, rounds, bool | 7.1, 8.6 |
| `ttk_ev` (T_EV), `ttk_kappa` (κ), `ttk_extrap` | s, fraction, bool | 7.2, 8.6 |
| `dev[v]` and its flag | HP/s, bool | 8.11 |
| `queue_dps_parity`, `avg_direct`, `avg_status`, `avg_total`, `median_total`, `ttk_parity` | HP/s, HP, s | 8.8 (overview 4.5 parity rows) |
| `hit_infight[v]`, `hit_fresh[v]`, `ammo_window`, `ttk_noarmor` | HP, rounds, s | section 10 |

Outputs: every quantity of section 8; the optimizer metrics of section 10.

---

## 4. Common model

### 4.1 Scenario and evaluation unit

A **scenario** is (build, enemy and its options, toggles T-01 to T-44, buffs, `t_win`, `t_ttk_max`, `n_runs`, `seed`)
(overview 4.1). An **evaluation unit** is either one attack a of the weapon, or one attack group 𝒢 with T-22 on
(section 9). Both evaluators read the same resolved stats and the same schedules. The default units follow T-22
(overview CD-12, T-22): in the game profile every family (a firing attack with its children) is one unit; in the
compat profile, and in the game profile with T-22 off, every attack of the weapon is its own unit (`I:agg` §7.5). Every
per-unit quantity of this document (instances, proc events, `D_per`, `hit_fresh`, breakdowns) ranges over **the
instances of the unit's own attacks only**: with T-22 off a parent unit does not contain its children's instances, and a
child unit contains only the child's instances (section 9).

Hit model (normative for both evaluators): by default every pellet, merged beam tick, melee hit, child instance and
extra hit of the schedule hits the single target (`W:Damage/Calculation` §Average Shot/Hit, "if all projectiles hit the
target"). Overview T-41 (pellet hit fraction f_a per attack, default 1; adopted from OQ-808 and `06` OQ-619 (b)) makes
each damage instance of attack a hit with probability f_a (`06` E-6.24): EV multiplies the instance's existence weight
w_ι by f_a (E-8.2), MC draws "hit_frac" once per instance (E-8.16, E-8.17). An instance that misses does not exist for
the target: no damage, no procs, no extra hits, no Melee Duplicate copy and no place in the CO order of E-8.10.

Data structures (normative content; field names are illustrative):

```text
Scenario       { build, enemy, toggles, t_win, t_ttk_max, n_runs, seed, out_bin, profile ∈ {game, compat} }
Unit           { attacks: [attack index], firing attacks, combined: bool }
Instance       { anchor (a, i, j), time τ, kind ∈ {direct, radial, extra_hit, duplicate, lingering_tick},
                 parent anchor (derived kinds), flags (first, last, heavy, weak_point, is_radial, ...),
                 schedule multipliers (combo M(c), sniper M_snp, ramp L_i, spool, first/last),
                 display-only fields (stance S_j, heavy H_j) }
ProcEvent e    { time t_e, order key (t_e, firing attack, shot i, child attack), instances [Instance] }  (one P4b step)
```

The stance multiplier S_j and the heavy multiplier H_j are ST-1 base factors already inside the resolved stats of the
hit (`07` E-7.20, E-7.20b; `04` E-4.6; overview 2.4 `mult_other`): the instance record carries them for display only
(the "More details" timeline, 8.9), and no evaluator multiplies them onto Y or G again (`07` OQ-726).

### 4.2 The instance stream

For each attack a of the unit the schedule generator (`06` E-6.11 ranged, `07` melee) emits shots i with fire time s_i
and hit time h_i, for the horizon `H = max(t_win, t_ttk_max)` (`06` 6.1). Damage instances and their anchors:

```text
E-8.0  Instances and anchors (attack index a = position in the weapon's attack list; shot index i from 0)
  non-beam ranged shot i of a:   pellets j = 0 .. n_pel − 1 at h_i                         anchor (a, i, j)
  beam tick i (HELD):            one merged instance j = 0 at h_i (CD-10)                   anchor (a, i, 0)
  melee hit i (07):              j = 0; j = 1, 2 ... only for gunblade pellets (07 9.5) and the Count copies of
                                 07 table 9-C projectile attacks (melee strikes have MS ≡ 1, 07 OQ-738)  anchor (a, i, j)
  child attack c of shot i:      p = parent projectile index (0 for hitscan or HELD parents), q = copy index of
                                 the child's data multishot K_c (06 E-6.24), at h_i + delay (06 9.3)
                                                                                            anchor (c, i, p·K_c + q)
  lingering tick m of child c:   at h_spawn + m/FR_c (06 E-6.25)        anchor (c, i, ((p·K_c + q) << 8) | m),
                                 m < 256 and p·K_c + q < 255 (so j ≤ 0xFEFF; a lingering attack has ticks only, so
                                 its anchors never meet the child-instance anchors of the same attack)
  reload-triggered attack r:     shot index = number of the triggering reload (06 9.5)      anchor (r, i_reload, j)
  extra hit (E-14), Melee Duplicate (E-4.15): derived instances; they use their parent's anchor and prefixed
                                 mechanic ids (E-8.16)
  Xata's Whisper detonation extra hit (04 E-4.13a): derived from the Blast host instance that detonates; it uses the
                                 anchor of the instance whose proc created the detonating stack, mechanic prefix "xd/"
  range: every j of the rules above is < 0xFF00; j ≥ 0xFFFD and i = 0xFFFFF are sentinels (E-8.16); a schedule
         that needs i ≥ 0xFFFFF or j ≥ 0xFF00 is an error
```

A **proc event** e is the set of instances whose procs are applied in one P4b step of `03` §7.1: all instances of one
shot that have the same time. A child instance at the same time as its parent's pellets belongs to the parent's shot
and is processed after all pellets, in (p, q) order; a child instance at a later time forms its own event (Decision,
UNVERIFIED, OQ-803). In a combined group, events at the same time are ordered by (firing attack index, shot index,
child attack index).

A **Melee Duplicate copy** (`04` E-4.15) is an instance of its parent's shot, placed right after the parent and its
extra hits (`03` §7.1 P4a, which owns the order; `07` 8.4). As every later instance of a shot it counts the parent's
procs in its CO count n (E-8.10) but reads the debuffs of σ_S, the state before the shot (CD-04). It exists with
probability `p_dup·P(parent k = 1)`; its own procs join the event's η and m. With Toxic Lash or Xata's Whisper active
the copy is replaced by a copy of the extra hit of the earlier ability slot (`04` 6.4 bug, game behaviour), placed
right after that extra hit; the duplicated extra hit repeats the copied extra hit's value (`04` E-4.15 bug path;
Decision there, UNVERIFIED, `04` OQ-419; TV-08-28). `04` E-4.15 and its OQ-419 now state the same CO-count and debuff
reading (`03` §7.1 P4a, CD-04).

### 4.3 Event order and tie-breaking

Both evaluators use the processing order of `03` §7.1 (P1 state transitions, P2 scheduled damage, P3 Heat episode end,
P4 shots with a/b/c/d) at every time point.

**Time model (Decision).** `06` E-6.11 builds fire times as cumulative f64 sums (`τ_{i+1} = s_i + 1/r`), so a time that
is equal in exact arithmetic can land a few ulp away (at 10 shots/s, the 61st shot is at 5.999999999999995 instead of
6, which would let a stack applied at t = 0 with D = 6 cover one shot too many and make results jump under tiny fire-rate
changes). Both evaluators therefore hold every event time on an integer grid of 1 µs:

```text
E-8.0a Time grid
  τ̂ = round_half_even(τ·10^6)  (i64)       applied once to every schedule time of 06/07 (fire, hit, reload, child,
                                            lingering tick) when the record is read
  offsets and durations of 03 (δ_s + m, D_s, h_up, h_dn, D_BLA, D_frz) and of 04 (effect durations) are converted the
                                            same way and added as integers: t̂_tick = t̂_p + round((δ_s + m)·10^6)
  every equality, ordering, expiry and window test is an exact integer comparison; floor((τ − t)/h) is the integer
  quotient of the grid values; "τ ≤ t_win + ε" (ε = 1e-9) is τ̂ ≤ t̂_win
```

The accumulated rounding of the `06` sums is below 2e-10 s over the longest schedule (600 s at up to 30 shots/s,
checked against exact rational arithmetic), more than three orders of magnitude below the half step, while every real
time difference of the schedules (burst delays, beam ticks, Heat steps) is at least milliseconds. Times that are equal
in exact arithmetic therefore get the same grid value unless their exact value lies within that rounding of a
half-microsecond boundary (a period whose length in µs has a fractional part within 2e-4 of 0.5); this residual case is
accepted (Decision). This realises `03` §7's "equality is exact" for times that are equal in exact arithmetic and the
intent of `06` E-6.11's ε = 1e-9 at once. Overview CD-14 adopts this grid, and `03` §7, `06` E-6.11 and `07` state
their time tests on it (OQ-807, closed). The other ε = 1e-9 tests of this document (E-8.6, E-8.8) are grid comparisons.

**Expiry never cancels a tick.** A DoT instance removed in P1 at its expiry time keeps its tick scheduled at that time,
which lands in P2 (`03` E-3.6, §7.3: "Every scheduled tick lands, including a tick at the instance's own expiry
time"); only replacement or cap removal (`03` §6.2) and DoT detonation (`03` §9.7; MC only, A-14) cancel ticks. With
SD = 0 the sixth Slash or Toxin tick lands at `t_p + 6`, the expiry time (TV-08-18).

Additions owned here:

- Inside P2, tick groups are ordered by the creation sequence number of their oldest proc (`03` §7.1); a tick group of
  ELE or GAS consolidates instances whose ticks land at the identical grid time (`03` E-3.5).
- Inside P4, shots are processed in the order key of 4.2. Condition-stack gains (`04` E-4.8) triggered by the
  instances of a shot are applied in its P4b, after its procs, so sibling instances do not see them (CD-04 reading of
  `04` E-4.8 "value(τ⁻)"), except for an effect with `uses_own_trigger` (`04` §4.2, E-4.8; Leaded Gas): its trigger
  is drawn at the first instance of its unit that hits, before that instance's damage, from the unit's trigger
  condition (Leaded Gas's `on_weak_point_hit` reads the part, known before damage, `02` E-2.10), and its gain is
  applied there, so the unit's instances (a shot unit: every instance of the shot) read the state after it. A gain
  triggered by a DoT tick or Heat pulse (Burning Hate, E-8.15) is applied right after that tick group or pulse.
- MC heap key: `(τ̂, phase, sub_key, seq)` with phase P1 = 1, P2 = 2, P3 = 3, P4 = 4; sub_key = the 4.2 order key
  (firing attack index, shot index, child attack index) in P4, the creation sequence number of the oldest proc of the
  tick group in P2, 0 in P1 and P3; seq a per-run counter incremented on every event creation (last tie-break). Shots
  inserted lazily from several firing attacks therefore follow 4.2 whatever their creation order. An event created while
  processing (τ, P) for the same time τ and a phase ≤ P is processed inside that step (`03` §7.1: "Events that step b
  or c creates at time τ are processed inside that step"); one created for a later phase of τ, or a later time, waits
  for its key.

### 4.4 Window, horizon and fresh state

```text
E-8.1a Window membership
  damage counts toward window metrics iff its landing time τ satisfies τ ≤ t_win + ε            (ε = 1e-9)
  instances: τ = hit time (06 8.5, 9.3); DoT ticks and Heat pulses: their landing time; Blast hits: fuse expiry or
  detonation time
  a shot belongs to the window iff s_i ≤ t_win + ε (06 6.3); its instances count only by their own hit time
  an instance is processed (damage, rolls, procs) only if its hit time is ≤ t_win + ε in the view pass and ≤
  t_ttk_max + ε in the layered passes; an instance of a window shot that lands later does not exist there, so its
  procs do not exist either (EC-08-02); the same rule decides which instances are parity hits (8.8)
  pending DoT (4.6) comes only from procs applied at or before t_win + ε: the EV continuation after t_win adds no proc
  and no event, and target-side terms keep evolving by expiry only
```

Every evaluation starts from the fresh state of overview 4.1 (no statuses except the external stacks of T-06 and T-43,
`03` §6.3; no ragdoll state; full magazine or Incarnon form magazine; combo at Initial Combo; a melee weapon in its
Incarnon form from t = 0 when T-44 evaluates on, `07` §9.10; sniper combo 0; ramp and spool at their start; conditional
stacks per T-02; gauge-gated attacks with a full gauge, `06` §6.7). `t_win` default 20 s (T-01, `JS L5496`),
`t_ttk_max` default 60 s (overview 2.4).

### 4.5 Layer views and the shared status timeline

```text
E-8.1b Views (05 §18)
  overguard : exists iff OG_max > 0;  instance damage Σ_t D^OG_t                         (05 E-5.17)
  shield    : exists iff SH_max > 0;  Σ_{t ∉ B_SH} D^SH_t   (bypass types excluded)
  armor     : exists iff A0 > 0;      Σ_t D^HP_t with armor (E-15) and the per-type minimum of 1
  health    : always;                 Σ_t D^HP_t with arm_t = 1 and no minimum of 1 ("100 % armor stripped")
  layered   : the real depletion OG → SH → HP (E-5.25); TTK only (section 7)
```

The four non-depleting views see the same status state (overview 4.1): the procs, stacks and conditions of a run (MC)
or their distributions (EV) are the same in every view, and a view changes the enemy-side layer rules of each instance,
with one exception, `og_present` (overview 4.1, adopted from `03` OQ-321, `05` OQ-529 and OQ-804; `03` E-3.2, the
owner of caps):

| View or pass | `og_present` | Consequences (`03` E-3.2, E-3.13) |
|---|---|---|
| `overguard` view (exists iff OG_max > 0) | true for the whole window | Cold cap 4 (no Frozen), VIP Puncture cap 3, Evensong Puncture 5, no ragdoll (ρ_RAG = 0); `target_undamaged` (`04` §4.1) holds at every instance, since overguard damage does not count (E-8.9 step 4d) |
| `health`, `armor`, `shield` views | false (damage as if the overguard were gone, `05` §18) | normal caps; ragdoll unless the enemy is `05` `cc_immune`; `target_undamaged` until the first event with a landed instance (E-8.9 step 4d) |
| layered passes | the live state: OG > 0 at the moment of application (EV TTK: the expected OG of the path, E-8.21) | as the state at the time |

On an enemy with overguard there are therefore two view timelines that differ only in these caps, in the ragdoll
immunity and in `target_undamaged`: MC pass V runs both with the same keyed draws (E-8.16 keys do not depend on the
timeline, so both see the same draw for the same anchor, mechanic and ordinal), and the EV evaluator evaluates the
`overguard` view with its own distributions (caps, ρ_RAG, `target_undamaged`, and every quantity that depends on them).
On an enemy without overguard the two coincide and one timeline is computed. The game rule is sourced ("Bosses, as well
as enemies with active Overguard, can receive a maximum of 4 Cold stacks", `W:Damage/Cold_Damage` L27, U36); the split
by view is a modelling Decision (UNVERIFIED, `03` OQ-321; TV-03-28). Unique damage reduction in views: attenuation and
M_dps apply per instance; adaptation and per-hit caps only in the layered pass (`05` 15.4).

Health-threshold conditions (class (a) of T-02, e.g. Kunai Incarnon Swift Conclusion, Dread Incarnon Hitman's
Opportunity) follow T-02 (overview 6.2; `04` §2.2, 4.3):

| T-02 | Non-depleting views (and every steady metric) | Layered passes (TTK) |
|---|---|---|
| `all_max` (default) | predicate = 1 ("every threshold true") | predicate = 1 |
| `none` | predicate = 0 | predicate = 0 |
| `simulated` | predicate = 0 (the target stays at full health) | from the live (MC) or expected (EV) health before the instance |

### 4.6 DoT accounting

| Quantity | Definition |
|---|---|
| landed (`out_dot_landed`) | each tick, Heat pulse or Blast hit counts at its landing time (window test E-8.1a); used by every metric of this spec |
| pending (`out_dot_pending`) | damage landed after `t_win` by procs applied at or before `t_win` (the view pass continues until no DoT, pulse or fuse remains, 6.4; no proc after t_win, E-8.1a) |
| credited (`out_dot_credited`, game profile) | for each proc, the sum of the landed values of its own ticks, whenever they land (window ignored); a Heat pulse or consolidated ELE/GAS group is split over its procs in proportion to their weapon-side terms `S_q·X_q`, the "+1" term `a·X_{q₀}` going to the oldest proc q₀; a Blast hit to its stack |
| credited (compat profile) | the inspiration's formula: per proc `curr_duration × one-tick value` evaluated with the target state at the inducing hit (`JS L10982-10986`, `I:queue` §4, §6.7; D-086) |

Credited values are used only by parity outputs (8.8) and by the hit metrics of section 10 (overview 4.1, D-086).

---

## 5. Evaluator (a): expected value

The EV evaluator computes expectations of the quantities that the MC simulator samples, under the model assumptions of
5.1. Within those assumptions every formula below is exact; every departure from the game is listed as an assumption
and as a gap class (section 12). The approximations that the EV implementation makes inside these formulas, accepted
by the manager on 2026-12-02 (CONTRACTS.md T15a requests R-T15a-7 and R-T15a-12), have no assumption row: they are
gap classes G-20 to G-24, and the formulas they affect point to them. G-25 is the same kind of class for the binary
form of a multi-stack class (b) member of the composition (`01` E-1.14, R-T15a-6).

### 5.1 Model assumptions

| ID | Assumption | Status |
|---|---|---|
| A-1 | Random draws of different instances, shots and mechanics are independent; crit and status of one instance are independent (CD-03). The target state an instance sees is therefore independent of that instance's own draws. | game rule (`F:core` §7, §13) |
| A-2 | Live-proc counts of different status types are independent of each other at every time. | approximation: one pellet's proc types are multinomial (slightly negative correlation); crit-triggered procs correlate with crit (gap G-2) |
| A-3 | The live count of s at τ, before capping, is (certain procs) + a random part (overview 4.2, adopted from OQ-801): the random part has the exact probability of being 0, Z_s(τ) = Π (1 − π_{s,e}) over the events whose procs of s cover τ (π_{s,e} the exact per-event presence of E-8.2), and the exact mean μ_s(τ); its positive part is a zero-truncated Poisson whose parameter keeps that mean (E-8.3). With certain procs present the random part is Poisson(μ_s) (overview 4.2). | approximation of the shape only: exact for presence (up to A-6's derived-instance tie, G-6) and for every function affine in the count on n ≥ 1 below the cap (Vir, Mag, punc_cc, cold_cd below Frozen, CO indicators); the cap and functions nonlinear in the count (Corrosive through DR, Frozen at 10) see the shape (gap G-1) |
| A-4 | Stack replacement (`03` §6.2) with one duration per status: the live set is the newest `min(N, cap_s)` procs, so `n_s = min(N_s, cap_s)` (with external stacks, `N_ext,s + min(N_own, cap_s − N_ext,s)`, `03` §6.3). | exact given equal D within one status and unit (proof: removals by expiry and by replacement both take the oldest); fails on capped targets when one status has procs of different durations in one unit (a status-duration effect of `04` whose value changes during the window; a source-specific base duration of `03` §5, e.g. Nightwatch Napalm's 3 s Heat procs on a status-capped target): gap G-14. Saryn's passive adds +0.25 SD to every proc of the build (overview D-037), so Toxic Lash's Toxin procs share the weapon's Toxin duration and are not an exception |
| A-5 | The crit tier and Part of an inducing instance depend on the target state at t_e only through PUN and COL (`02` E-2.9), which no tick-time enemy factor reads, so they are independent of the tick-time state (A-1, A-2: different statuses). The CO term of a DoT seed reads presence indicators at t_e of statuses that the tick reads again at u (Viral, Corrosive and Heat through ARM, Magnetic): this same-status, two-time correlation is not covered by A-1 or A-2 and is computed exactly by E-8.11 (two-time group expectations, E-8.9 step 4b). Heat pulses versus the Heat strip are conditioned exactly by E-8.8. With Flensing Spikes (`05` E-5.10, s_pun > 0) the ARM factor of a DoT tick or Blast host hit also reads the Puncture count at its landing time u (E-8.9 steps 1 and 5), which the seed's crit factor and Puncture CO indicator read at t_e: EV takes the seed's PUN-group factors at t_e as independent of n_PUN at u. The count of a Primary Debilitate proc reads n_c ≥ 10 of a combined type c at t_e (`02` E-2.17b), which the tick reads again at u for c = VIR, COR (ARM) or MAG: EV takes the two as independent. | exact for DoT ticks (E-8.11), except the Flensing Spikes Puncture pair (gap G-26) and the Debilitate count (gap G-27); for Heat pulses the seed-versus-pulse correlation of other statuses is not computed (A-11) |
| A-6 | Conditional stacks (`04` class (b)) are independent of the target statuses, and the trigger successes of different units are independent (`04` E-4.9; E-8.15). In the game two kinds are not. The first is the `on_status(s)` successes of units in one proc event, which share the event's single Encumber proc (`02` E-2.17). The second is a derived instance (an extra hit, a Melee Duplicate copy) and its parent: the derived instance exists only with its parent (4.1, E-8.2 w_ι, E-8.17; the copy only after a parent tier-1 crit, `04` E-4.15), and an extra hit other than Xata's Whisper's has its parent's crit tier (`02` §1; `04` §4.1, `W:Extra_Hit` L159). A child instance of a parent projectile that may not exist is tied the same way (`06` E-6.24: children hang off each parent projectile, so those of pellet n of a random pellet count exist only with it; a headshot-only child exists only for a parent instance that hits under T-41). EV takes the existence of such an instance as independent of its parent's existence and crit tier wherever it weights instances or units (the presence pass of E-8.2, the sibling terms of E-8.10, the instance's own included, and the trigger units of E-8.15), and takes the crit-type successes of a parent's unit and its extra-hit units as independent; MC draws both ties (E-8.17; `02` §1). | approximation (gap G-6) |
| A-7 | Nonlinear enemy-side functions that are not products of single-status terms (armor DR, minimum of 1, attenuation) are evaluated by enumerating the states they read, with every other factor at its conditional expectation (E-8.9). | exact for DR; approximation for the minimum of 1 and attenuation (gap G-5) |
| A-8 | Frozen: on targets that can freeze, `n_COL = 10` is read as Frozen (`cold_cd = 1.0`, `03` E-3.11); the thaw and the discarding of Cold procs while Frozen are not modelled. | approximation (gap G-3) |
| A-9 | Blast: each stack deals its host hit at fuse expiry; detonation timing and the clearing of stacks at detonation are ignored. Host damage per stack is unchanged by detonation (`03` E-3.9: one 0.3·H instance per stack either way). Xata's Whisper detonation extra hits (`04` E-4.13a) are not produced in EV. | approximation of timing (gap G-4); detonation extra hits omitted (gap G-15) |
| A-10 | Steady mode (5.9): the unit's steady period repeats from an infinite past with every per-event quantity at the steady state, and each consumer reads the live counts, presences and the Heat state at its **arrival** in that periodic schedule (overview 4.2 and 2.4 `stack_mean`, adopted from OQ-806; for a shot of a constant-rate schedule `μ_s = η_s·#{k ≥ 1 : k·T_per < D_s}`); rates that depend on the target state or on conditional stacks are solved as a joint fixed point (E-8.13). `dps_sustained` thins the arrival windows by ρ (the cycle-average proc rate of overview 4.1). | definition of the steady metrics (overview 4.1, 4.2); the sustained thinning is an approximation by definition (overview 4.1) |
| A-11 | Heat pulses (E-8.8): the CO term of each pooled proc's seed reads statuses at its proc time that the pulse reads again at its landing time; the pool value and the pulse-time enemy factor are multiplied as expectations (Heat's own presence is conditioned exactly, E-8.8). | approximation (gap G-12) |
| A-12 | Class (c) and (u) effects with uptime `u_e < 1` (as the T-02 mode reads it, E-8.9 step 4c) used nonlinearly are an on/off mixture (`04` 4.3) whose state is the same for an instance and every tick of the DoT it seeds (perfect correlation); MC draws an alternating on/off process (E-8.18; its on-time and period for a user uptime are a Decision, UNVERIFIED). | approximation of the correlation in EV (gap G-17) |
| A-13 | Ragdoll state (`03` E-3.13, `02` E-2.13a): each proc event is evaluated in the two branches RAG = 0 and RAG = 1 and mixed with ρ_RAG,e of E-8.27; the RAG state at t_e is treated as independent of the status groups at t_e and of the RAG states of other events (A-1 applied to the entry events). | exact when every ρ_RAG,e ∈ {0, 1} (deterministic forced Ragdoll procs, immune targets); otherwise an approximation: a ragdolled stretch delivers no Impact, so RAG and n_IMP are negatively correlated, and consecutive events share RAG (gap G-18) |
| A-14 | DoT detonation (`03` §9.7, E-3.14, E-3.15; attacks with the `dot_detonate` trait: Harmony heavy attacks) is not produced in EV, in window and steady mode: the detonating attack's instances are ordinary instances, every DoT tick and Heat pulse lands at its scheduled time (or is removed by replacement, E-8.11) and reads the target there, the detonated statuses stay present, no Heat episode ends at a detonation (later joins keep the pool live, E-8.8), and under T-43 external Heat every own Heat proc stays in the pool to the end of the evaluation (E-8.8). | approximation (gap G-19) |

### 5.2 Per-event expectations

For every proc event e (4.2), from the target-state distribution at t_e (5.3 to 5.5) and the condition state at t_e:

```text
E-8.2  Per-event quantities (sum over the instances of e, each from 02 E-2.18 and 4.9)
  η_{s,e}   = Σ_{instances} w_ι·E[N_s]                (rolled + forced + IB/HM/Seeking Talons + Welt + Encumber (02
                                                       e_s,i) + Debilitate + proc-triggered arcanes; merged beam ticks
                                                       per 02 E-2.3; an extra hit and a Melee Duplicate copy are
                                                       instances of e of their own (4.2), with their own w_ι and
                                                       E[N_s] (an extra hit: its 04 E-4.14 procs plus its Encumber
                                                       e_s,i), so no instance's E[N_s] holds the procs of its extra
                                                       hits)
  m_{s,e}   = Σ_{instances} w_ι·crit-weighted mass of s  (rolled: E[c]·E[N_s,rolled]; forced: E[c]·φ_s; HM-type:
                                                       C1 = E[c·1{k ≥ 1}] of 02 E-2.16)
  η_{s,ι}, m_{s,ι}: instance ι's summands of the two sums above, its weight w_ι included (E-8.11, v_e)
  η^deb_{s,ι}, m^deb_{s,ι}: their parts from ι's Primary Debilitate procs of s (02 E-2.17b; s ∈ {HEA, COL, ELE, TOX},
              the components); m^deb_{s,ι} = E[c]·η^deb_{s,ι}: the crit roll is independent of the Debilitate draws
              (CD-03), and c reads PUN and COL while the Debilitate count reads the combined types (A-2);
              η^o = η_{s,ι} − η^deb_{s,ι} and m^o = m_{s,ι} − m^deb_{s,ι} (the other procs, "ordinary" below);
              F_ι = ι's faction sum. A Debilitate proc is seeded S_ι·(1 + F_ι) with ι's crit factor and pays no "+1"
              (03 §9.8, E-3.5)
  π_{s,e}   = 1 − z_{s,end}                            exact presence (overview 4.2, adopted from OQ-801), from a
              forward pass over the instances ι of e in the order of 4.2 (extra hits and Melee Duplicate copies
              included, each a step of its own with its own w_ι; exact up to A-6's derived-instance tie, G-6) with
              the state (z°, z¹) = P(no proc of s delivered so far, and the event's single Encumber proc still
              unused / already used on another type) (02 E-2.17), start (1, 0):
                 y0_ι = H_s·qnD_s,  y1_ι = H_s·(q0_s − qnD_s)   (02 E-2.18 for instance ι: no own s and no
                                                                 delivered status / no own s but some delivered status)
                 both updated from their values before ι:
                 z° ← (1 − w_ι)·z° + w_ι·z°·(y0_ι + y1_ι·(1 − c_enc))
                 z¹ ← (1 − w_ι)·z¹ + w_ι·( z°·y1_ι·c_enc·(1 − d_s/13) + z¹·(y0_ι + y1_ι) )
              z_{s,j} := z° + z¹ before instance j (used by E-8.10), z_{s,end} after the last instance; without
              Encumber (c_enc = 0) z_{s,j} = Π_{j' < j} (1 − w_{j'}·A_{s,j'}); for the sets and enumerations of
              02 E-2.17a and E-2.17b, y0_ι and y1_ι come from the same enumeration; an instance with A_{s,ι} = 1 has
              y0_ι = y1_ι = 0
  c_{s,e}   = Σ φ_s,ι over the instances ι of e with w_ι = 1 and A_{s,ι} = 1 in every RAG branch of positive weight
              (certain procs: forced, delivered, not nullified; an IMP forced proc is not certain while
              0 < ρ_RAG,e)
  v_e       = Σ_{Heat procs} E[S·c·X]                 = Σ_{instances ι of e} S_ι·X_base,HEA·(m^o_{HEA,ι}
                                                        + (1 + F_ι)·m^deb_{HEA,ι})
                                                        (S_ι the seed of 03 E-3.4 without c_k, which m carries;
                                                        m with w_ι, above; X_base,HEA = X of 03 E-3.4, which has
                                                        no c_k)
  w_ι       = existence probability of instance ι: 1, f = frac(MS) for pellet n of a random pellet count (04 E-4.2),
              p_dup·P(parent k = 1) for a Melee Duplicate copy (4.2), the T-03 setting for headshot-only children
              (06 E-6.24); times the hit fraction f_a of T-41 (4.1); a derived instance (extra hit, duplicate)
              exists only with its parent, as do the children of pellet n of a random pellet count and headshot-only
              children under T-41 (06 E-6.24): MC draws that tie (E-8.17), and the EV passes and products over
              instances of this document (the pass above, E-8.10, E-8.15) take such an instance's w_ι as independent
              of its parent's existence and crit tier (A-6, G-6)
  procs of an SD ≤ −1 source are nullified (03 §5.1): η_{s,e} = π_{s,e} = 0 for them (Blast: the host hit lands in
  P4b)
  ragdoll (02 E-2.13a, A-13): every quantity above, the instance expectations of E-8.9 for the instances of e, their
  CO counts (E-8.10) and the DoT terms they register (E-8.11) are computed in the branch RAG = 0 and in the branch
  RAG = 1 and mixed, X_e = (1 − ρ_RAG,e)·X_e(0) + ρ_RAG,e·X_e(1), with ρ_RAG,e of E-8.27; every product over the
  instances of e (the forward pass above, P_enc,e, e_i, the sibling terms of E-8.10) is formed inside a branch, never
  from mixed per-instance values (TV-02-25, TV-08-30); ρ_RAG,e = 0 needs only the branch RAG = 0
```

Sources: `W:Status_Effect` lines 491-496 ("Average Number of Procs Per Shot = Multishot × (Number of Forced Procs +
Status Chance per Projectile)", "per Second = per Shot × Fire Rate"); `02` 4.9.

### 5.3 Live-count distributions

```text
E-8.3  Live-count distribution (A-3, A-4; overview 4.2: certain procs + random part with exact presence)
  inputs at τ (E-8.4): N_c (certain own procs), μ (expected other own procs), Z (probability that no own proc is live),
                       N_ext (external stacks, T-43 / T-06), cap
  own count N:
    N_c ≥ 1:  N = N_c + Poisson(μ)                                         (overview 4.2; presence 1)
    N_c = 0:  P(N = 0) = Z;  P(N = k) = (1 − Z)·e^{−λ°} λ°^k / (k!·(1 − e^{−λ°}))  for k ≥ 1
              λ° ≥ 0 solves λ°/(1 − e^{−λ°}) = μ/(1 − Z)               (zero-truncated Poisson whose mean keeps
                                                                        E[N] = μ; μ/(1 − Z) ≥ 1 always, since
                                                                        E[N] ≥ P(N ≥ 1); λ° = 0, the point mass at
                                                                        1, when μ/(1 − Z) − 1 < 1e-15; Z = e^{−μ}
                                                                        gives λ° = μ, the plain Poisson)
              μ = 0: N = 0
  n = N_ext + min(N, cap − N_ext)                                          (03 §6.3; without external stacks
                                                                            n = min(N, cap); cap = ∞: no
                                                                            truncation, evaluate up to the smallest K
                                                                            with P(N > K) < 1e-15)
  E[f(n)] = Σ_k P(n = k)·f(k)                               for every nonlinear f (Vir, Mag, corr_strip, cold_cd,
                                                             punc_cc, tau_sc, conditional predicates)
  presence P(n ≥ 1) = 1 if N_ext ≥ 1 or N_c ≥ 1, else 1 − Z              (exact under A-1)
  λ° to 1e-14 relative (Newton on λ − m·(1 − e^{−λ}) from λ = m, m = μ/(1 − Z)); it is recomputed whenever μ or Z
  changes (TV-08-29)
```

Why this combination (Decision): the overview fixes the certain part, the exact presence and the mean μ of the random
part, and leaves their combination to this document (overview 4.2: "`08` §5.3 combines the exact presence with the count
distribution"). Keeping both the exact P(N = 0) and the exact mean makes every function that is affine in the count on n
≥ 1 exact below the cap (E[Vir] of TV-08-05 and TV-08-17 then equals the Binomial value to 5·10⁻⁶ relative, the rest
being the zero-truncated tail above the cap), while a plain Poisson count understates presence (−2.32 % in TV-08-05, the
former gap G-1) and a Poisson shape rescaled to the exact presence overstates the mean. Only the shape of the positive
part remains an approximation (gap G-1: the cap and functions nonlinear in n).

```text
E-8.4  Live-count inputs for a consumer at time τ (direct instance in P4, tick in P2)
  window W_s(τ) = { events e before τ with t_e + D_{s,e} > τ }               (grid times, E-8.0a)
  μ_s(τ) = Σ_{e ∈ W_s(τ)} (η_{s,e} − c_{s,e})          N_c,s(τ) = Σ_{e ∈ W_s(τ)} c_{s,e}
  Z_s(τ) = Π_{e ∈ W_s(τ)} (1 − π_{s,e})                (used only when N_c,s(τ) = 0)
  "before τ": t_e < τ, or t_e = τ and e precedes the consumer in the order of 4.3 (an instant-burst shot sees
  earlier shots at the same time; no instance sees its own event; a P2 tick at τ sees no event at τ)
  D_{s,e}: the modded duration of e's source (03 E-3.1); the stack lives on [t_e, t_e + D) (03 §7.2)
  external stacks (T-43, T-06 for VIR; 03 §6.3): N_ext,s for the whole window (0 on a type the target is immune to);
     own stacks use the cap_s − N_ext,s free slots (E-8.3); s is present for the whole window and counts in n_ext
     (E-8.9 step 2)
  view: cap_s per the view's og_present (4.5)
```

Special statuses (rules of `03`, distributions here):

| Status | EV distribution |
|---|---|
| IMP, PUN, RAD, MAG, VIR, COR, TAU, GAS (count) | E-8.3 with cap_s (E-3.2; overguard-dependent caps per 4.5) |
| SLA, TOX, ELE (count, for n and presence) | E-8.3 with cap_s (∞ on ordinary targets) |
| COL | E-8.3 with cap 10 (overguard-dependent cap per 4.5); n = 10 on a freezable target is read as Frozen (A-8) |
| BLA | presence `1 − Z_BLA(τ)` over the events whose fuse (duration D_BLA) covers τ (A-9) |
| VOI | presence `1 − Z_VOI(τ)` (single instance refreshed by every proc: present iff ≥ 1 proc in the last D) |
| MIC | presence `1 − Π_{e before τ} (1 − π_{MIC,e})` (permanent) |
| KND, LIF | combined presence of the exclusive pair `1 − Z_KND(τ)·Z_LIF(τ)`, each Z over its own duration; Lifted-only effects use `(μ_LIF/(μ_KND + μ_LIF))` of it (Decision, gap G-9) |
| HEA | presence and strip counter: 5.4; pool: E-8.8 |
| any status with external stacks (T-43) | present with probability 1; count per E-8.3 with N_ext; HEA: strip step 4 and the external episode of 5.4 |

Ragdoll state. RAG is not a status (`03` §8.10); `02` E-2.13a reads its probability per proc event and view, and this
document supplies it:

```text
E-8.27 Ragdoll probability ρ_RAG,e before the shot of event e (03 E-3.13; 02 E-2.13a; A-13)
  r_f   = P(event f enters RAG in its P4b) = 1 − (1 − r_f,forced)·(1 − A_{LIF,f}·P_LIF(t_f))
          r_f,forced = 1 − Π_{instances ι of f with a forced "Ragdoll" proc in weapon or stance data and ς_ι ≠ 0
                       (02 E-2.13)} (1 − w_ι)
          A_{LIF,f}·P_LIF(t_f): f delivers a Lifted proc while the target is Lifted (03 §8.9; P_LIF: the Lifted part of
          the KND, LIF row above), the two taken as independent (A-1)
          r_f = 0 on targets with `05` `cc_immune` (bosses, Acolytes, the Demolisher family; 05 §4.1) and in the
          `overguard` view of an enemy with overguard (og_present, 4.5; 03 E-3.13)
  ρ_RAG,e = 1 − Π_{f before e, t_e − t_f < D_RAG} (1 − r_f)          (grid times; "before" as in E-8.4; RAG
                                                                     entered in P4b of f ends in P1 at t_f + D_RAG,
                                                                     D_RAG = 3 s, a new entry restarts it;
                                                                     03 OQ-326, UNVERIFIED)
  MC: the RAG timeline of 03 E-3.13 (6.2); steady mode: E-8.27 at the arrival in the periodic schedule (E-8.13)
```

Each event's quantities are then mixed over the two branches as E-8.2 states (TV-08-30). A forced Ragdoll proc on every
hit makes ρ_RAG = 1 for every hit within D_RAG of an earlier one, so the mixture is exact for such weapons.

### 5.4 Heat: presence, strip counter and pool

Heat has one episode per target whose pool grows with every proc while the episode is refreshed (`03` E-3.7), so it has
no steady state (`F:status` §4.4; overview 4.2). Presence and the strip counter are computed from the exact per-event
presence probabilities π_e := π_{HEA,e} of E-8.2 under A-1 (overview 4.2: "presence as in the row above"; a certain
Heat proc has π_e = 1). All Heat procs of a unit are assumed to have the duration D = the
largest D_HEA among its Heat sources, and the strip intervals h_up = 0.5·(1 + SD*), h_dn = 1.5·(1 + SD*) use the SD* of
that source (`03` E-3.8; Decision for mixed sources such as Nightwatch Napalm 3 s procs, gap G-8).

```text
E-8.5  Presence, ignition and end probabilities (events in the order of 4.3; "<" is that order)
  Z(A)   = Π_{e ∈ A} (1 − π_e)                                    no Heat proc in the event set A
  live for a consumer at τ in P4:   P_H(τ) = 1 − Z({e < τ : t_e > τ − D})          (= 1 − Z_HEA(τ) of E-8.4)
  live for a pulse at τ in P2:      the episode has t_exp ≥ τ (03 E-3.7: pulse at t_exp is processed before P3)
  ignition at e:   ι_e = π_e · Z({f < e : t_f > t_e − D})
  end after e:     ω_e = π_e · Z({f > e : t_f < t_e + D})        (the episode whose last proc is e ends at
                                                                  e_e = t_e + D, in P3 of that time)
```

```text
E-8.6  Strip-counter distribution P_kh(x; τ) for a consumer at τ (after P1 steps at τ), x ∈ {0, 1, 2, 3, 4}
  (all floors are integer quotients on the time grid, E-8.0a)
  k0 distribution of an ignition e (residual of the previous episode's ramp-down, 03 E-3.8):
     for each earlier event f with e_f = t_f + D ≤ t_e and t_e − e_f < 4·h_dn:
        P(ign at e, previous end at e_f) = ω_f · Z({g < e : t_g ≥ e_f}) · π_e
        with k0 = 4 − floor((t_e − e_f)/h_dn)
     P(ign at e, k0 = 0) = ι_e − Σ_{k0 > 0} P(ign at e, k0)
  live part (young episodes; an episode is live for at least D ≥ 4·h_up after ignition):
     for each ignition event e < τ with τ − t_e < 4·h_up and each k0:
        x = min(4, k0 + floor((τ − t_e)/h_up))              add P(ign at e, k0) to P_kh(x; τ)
     P_kh(4; τ) += P_H(τ) − Σ (young contributions above)    (every other live episode is at 4)
  dead part:
     for each event f with e_f ≤ τ and τ − e_f < 4·h_dn:
        x = 4 − floor((τ − e_f)/h_dn)                       add ω_f · Z({g < τ : t_g ≥ e_f}) to P_kh(x; τ)
     P_kh(0; τ) += (1 − P_H(τ)) − Σ (dead contributions above)
  heat_strip(x) = 1 − 0.5^(x/4)                             (03 E-3.3)
  conditioning (E-8.9 step 4b, E-8.11): P_kh(x; τ | no Heat proc in the event set W) is E-8.6 with π_f = 0 for f ∈ W
```

E-8.6 uses that every episode ends with k_h = 4 (an episode lasts at least D = 6(1 + SD*) > 4·h_up = 2(1 + SD*) and
the counter only rises while live) and that a ramp-down starts at the episode end (`03` E-3.8). The live and dead parts
are kept separately: the pair (x, live) is the ARM group state of E-8.9 (Heat presence counts in n, x sets the strip).
The formulas were checked against brute-force enumeration and simulation of E-3.8 (TV-08-07). For targets immune to
armor reduction (`05` 9.6), the strip factor is 1 in every state; for Heat-immune targets no Heat proc exists.

The steady metrics read Heat presence and the strip counter at each consumer's arrival (A-10): E-8.5 and E-8.6 applied
to the periodic event list of the steady period (E-8.13), which needs only the events within `D + 4·h_dn` before the
consumer. E-8.7 is the closed form of the same distribution for a continuous-time Poisson stream, the limit of dense
events with Poisson per-event counts; it is kept as a reference (TV-08-08) and is not used by the metrics.

```text
E-8.7  Steady strip-counter distribution (continuous-time stationary Poisson stream of rate λ = λ_HEA; reference)
  P(dead) = e^{−λD};  ignition rate r_ign = λ·e^{−λD}
  k0 / ramp-down weights:  w_j = e^{−λ j h_dn} − e^{−λ (j+1) h_dn}  (j = 0..3 → value 4 − j),  w_0' = e^{−4 λ h_dn} (value 0)
  dead:  P(dead, x = 4 − j) = e^{−λD}·w_j (j = 0..3);   P(dead, 0) = e^{−λD}·e^{−4 λ h_dn}
  live:  P(live, y) = r_ign·h_up·Σ_{c ≤ y} W(c)  for y < 4,   W(c) = weight of k0 = c (W(4 − j) = w_j, W(0) = w_0')
         P(live, 4) = (1 − e^{−λD}) − Σ_{y<4} P(live, y)
```

```text
E-8.8  Heat pool damage, window (per-ignition decomposition; exact under A-1 and A-11)
  For each event k with ι_k > 0:
    forward state list L = [(t_l, P_l, W_l)]   start: [(t_k, 1, v_k^ign/π_k)]     (conditioned on Heat at k)
    pulses g = t_k + m, m = 1, 2, ... while g ≤ (window or horizon end) + ε:
      first process every event j > k with t_j < g, in order:
          drop entries with t_l + D ≤ t_j                       (episode ended in P3 before P4 of t_j)
          P_live = Σ P_l,  W_live = Σ W_l
          every entry: P_l ← (1 − π_j)·P_l,  W_l ← (1 − π_j)·W_l
          append (t_j, π_j·P_live, π_j·W_live + v_j^live·P_live)   (a proc of j joins only a live episode)
      live entries at the pulse: t_l + D ≥ g (grid comparison)
      weapon-side pulse value  V_k(g) = Σ_live W_l + a·X̄_k·o_k·Σ_live P_l       (a = dot_acc, 03 E-3.5)
      X̄_k = X_base,HEA of the igniter (the oldest proc, 03 E-3.5), with no crit factor: c_k is inside the seed, so
             the "+1" is not scaled by it (overview E-13, 03 E-3.4)
      o_k = π°_{HEA,k}/π_k: the probability that k applies an ordinary Heat proc (not an extra hit's, not a
             Debilitate proc) given that it applies one, π° of E-8.11's ELE, GAS line; an episode ignited by
             extra-hit or Debilitate Heat procs alone has no "+1" (03 E-3.5, §10.1); one whose igniting event also
             applies an ordinary Heat proc keeps it (Decision, as in E-8.11)
      stop when no entry is live
    v_k^ign, v_j^live: v of E-8.2 with the Heat presence indicator of the seeds' CO count (E-8.10) fixed at
      present_HEA = 0 for the igniting event (no Heat was live before it) and 1 for a joining event (the episode
      is live); the earlier-sibling Heat term of E-8.10 is unchanged (exact: given ignition or a live episode, the
      Heat presence before e is known)
    pulse damage on view v: V_k(g) · E[enemy factor of a Heat instance at g | episode ignited at k]
      armor views: k_h = min(4, k0 + floor((g − t_k)/h_up)) with the k0 distribution of E-8.6, joint with
      n_COR and, with Flensing Spikes, n_PUN (E-8.9 step 5); other factors at time g (Viral, Magnetic,
      vulnerability)
  E[Heat landed in [0, T]] = Σ_k ι_k · Σ_{g ≤ T} E[pulse damage]
  Status-capped targets (cap_HEA = 4): Σ_live W_l is replaced by (W/N̄)·E[min(Np, cap)], with N̄ the analogous
  expected-count sum (v replaced by η) and Np ~ 1 + Poisson(N̄/P − 1) (Decision, gap G-7)
  External Heat (T-43, 03 §6.3): one episode, live from t = 0 to the end of the evaluation, never ignited by own
  procs; pulses at g = 1, 2, ...; P_H ≡ 1 and P_kh(4) ≡ 1; every own Heat proc applied before g is in the pool
  (no DoT detonation in EV, A-14):
      V(g) = Σ_{events e before g} v_e  +  a·Σ_{e before g} P(e applies the first own Heat proc)·o_e·X̄_e
      P(e applies the first own Heat proc) = π_e·Π_{f < e} (1 − π_f);  o_e and X̄_e as above, with the external source's
      inherited E^dot_HEA and F_tick (03 §10.3); cap_HEA as in the rule above
```

The decomposition is exact because, given an ignition at k, the future events are independent of the past (A-1), and
the pulse grid `t_k + m` is fixed by k (`03` E-3.7; grid anchored at ignition, OQ-302). Checked against brute-force
enumeration (TV-08-06). The seeds' CO terms that read statuses other than Heat (Viral, Corrosive) are multiplied with
the pulse-time factors as independent expectations (A-11, gap G-12: −0.07 % with b_co = 0.8 and −0.10 % with b_co =
1.6 in the measured scenario). An
implementation MAY skip ignitions with ι_k < 1e-15 and MAY compute E-8.8 by any reordering that gives the same value
within 1e-12 relative.

### 5.5 The EV kernel: expected damage of one instance

```text
E-8.9  Expectation of one damage instance on view v at time τ
  1. Write the instance's damage (E-12, E-13, E-14, E-3.9 as applicable) as a sum of terms, each a product of
     (i) deterministic factors, (ii) functions of a single status group, (iii) the crit factor.
     Status groups: ARM = (n_COR, k_h, Heat live) [armor views only; with Flensing Spikes, 05 E-5.10 s_pun > 0,
     also n_PUN, so that PUN is then part of ARM, step 5], VIR, MAG, PUN, COL (with Frozen), TAU,
     and one group per other status type (presence indicators for the CO count), one per conditional effect of
     class (b) (state of E-8.15; the binary state of 01 E-1.14 for a member of its S with m > 1, gap G-25), one per
     class (c)/(u) effect with u_e < 1 used nonlinearly (on/off, A-12). The class (a) predicate target_undamaged
     (04 §4.1) is not a status group: step 4d.
  2. The CO term is affine in single-group functions. Split C (04 E-4.1) as C = C_c + Σ_s g_s. C_c is constant:
     b_co·n_ext (the types with external stacks, T-43 and T-06: present for the whole window, so their indicator is
     the constant 1 and they have no g_s term of their own) and the health-threshold entries of C_cond (Swift
     Conclusion, Hitman's Opportunity; constants per 4.5). g_s reads group s alone: b_co·1{present_s} for every type
     without external stacks (E-3.12: n = n_ext + Σ_s 1{present_s}), Secondary Shiver b_cold·n_COL,j and the
     Shattering Frost indicator 1{n_COL,j ≥ 1} with n_COL,j of E-8.10 (the COL group extended by the Cold procs K_j
     of the instances before j, 04 E-4.2, 03 E-3.12), other threshold predicates on single groups. The cap n_max
     and predicates on n itself are not affine (step 4a). Every behaviour of 04 is affine in C:
        Y = Y|_(C = 0) + β·C
          behaviour                     Y|_(C = 0)    β
          none                          Y0·G_F        0                       04 E-4.3
          multiplying                   Y0·G_F        ρ_co·Y0·G_F             04 E-4.3
          adding                        Y0·G_F        κ_ms·B_co               04 E-4.3
          adding, two_bucket            Y0·G_F        B_co·max(0, 1 + A_w)    04 E-4.5
          stance hit j (any behaviour): the rows above with B' := B'_j and B_ref := B_ref,j (B'_j = S_j·(B' − X⁰)
                                        + X⁰, X⁰ the stance-exempt flat of 07 E-7.20, heavies H_j·(B' − X) + X;
                                        B_ref,j = S_j·B_ref, heavies H_j·B_ref), and on adding rows
                                        β = r_in·κ_ms·B_co,j, B_co,j = ρ_co·B_ref,j (fixed rows B_co^abs; r_in = 1
                                        on a row-covered wave)                                   04 E-4.6
          multiplying, cond_flat_excluded (04 row 36): β = Y0·G_F on C − C_x, plus the constant
                                        B_ref·max(0, 1 + A)·G_F·C_x (C_x health-threshold)      04 E-4.3
          DoT seed, co_dot_mode = exclude: β = 0                                                 04 E-4.7
     Y0 is `base_y0` of 01 E-1.11 (B'·max(0, 1 + A) or its melee-projectile form; before G_F). G_F is the product of
     the omitted multipliers of 04 §3.1 (Eclipse² and Garuda² on two_bucket). B_co = B_co^abs on co_ref = fixed rows
     (Noctua, Artemis Bow, Sporelacer), ρ_co·B_ref otherwise; κ_ms = co_ms_factor on pellets j ≥ 1, else 1 (the κ
     of 04 E-4.3, not the TTK margin κ of 7.2). β and C_c are local to this step. The clamp Y ← max(0, Y) of
     E-4.3 never binds here: every β above is ≥ 0 (the two-bucket factor is clamped, 04 E-4.5, 01 E-1.11),
     Y|_(C = 0) ≥ 0 and C ≥ 0.
  3. Crit factor (02 E-2.9, which this step implements): c(n_P, n_C) = c_0 + k̄(n_P)·(h·CDM(n_P, n_C) − 1) with
        CDM(n_P, n_C) = a(n_P) + b_C·cold_cd(n_C)     a(n_P) = (Q(n_P)·(1 + ΣCD_rel) + ΣCD_abs,static + doughty)·M_cdf,
                                                     Q(n_P) the Prelude-of-Might quantized base (02 E-2.5: depends on
                                                     CC(n_P) through θ_P), b_C = rad'·M_cdf
     so c = (c_0 − k̄(n_P)) + h·k̄(n_P)·a(n_P) + h·b_C·k̄(n_P)·cold_cd(n_C): a sum of products of one PUN-group
     function and at most one COL-group function. Never E[k̄]·E[CDM] (TV-08-25(a): +3.9 % error).
  4. E[term] = product over groups of E[product of that term's factors of the group]          (A-2)
        e.g. E[g_VIR·Vir] = b_co·(E[Vir] − P(n_VIR = 0)·Vir(0)) when g_VIR = b_co·1{n_VIR ≥ 1}
     4a. Predicates on the distinct count n itself (Spiteful Defilement "+1.0 ΣCD_abs while n < 3", 02 §4.3,
        D-067; the cap n_max of 03 E-3.12 when more than n_max types can be present) couple every group. Let R be
        the groups the term also reads through other factors (PUN, COL, VIR, MAG, ARM, ...). Enumerate the presence
        vector of R (2^|R| cases; each case's group factors use the group distribution conditioned on presence or
        absence); for each case the remaining count N_rest = Σ over the other countable groups of their indicators
        (sibling-extended per E-8.10) is Poisson-binomial with the groups' presence probabilities; E[f(n)] =
        Σ P(N_rest = r)·f(n_R + r + n_ext). Exact under A-2 (TV-08-25(b)). EV takes such a predicate at its
        probability on the quantities other than A, F, C, CC and CD (gap G-23) and in step 6 (gap G-24).
     4b. Two-time group expectations. When a factor reads group g at time t (a DoT seed's CO indicator at t_e) and
        another reads g at u > t (the tick's Viral, Magnetic or ARM factor), they are correlated through the procs
        alive at both times. With W_g(t) = the procs that make g present for the seed (events before t within D,
        and for instance j the earlier instances of its shot, E-8.10):
           E[1{present_g(t)}·f_g(u)] = E[f_g(u)] − P(no proc in W_g(t))·E[f_g(u) | no proc in W_g(t)]
        where P(no proc in W_g(t)) = Π_{f ∈ W_g(t)} (1 − π_{g,f}) (0 if W_g(t) holds a certain proc) and the
        conditional expectation is the ordinary one with η_{g,f} = c_{g,f} = π_{g,f} = 0 for every proc f in W_g(t)
        (E-8.3 recomputed from the remaining events; Heat: E-8.6 with π_f = 0). Exact under A-1 for presence; the
        count part follows E-8.3 (A-3) (TV-08-19).
     4c. Class (c)/(u) effects with u_e < 1 (u_e as the T-02 mode reads it, 04 4.3 "User uptime outside `simulated`":
        an uptime that T-02 governs, the default one or a user's, is read only under `simulated`; these are a class
        (c) uptime (the Mecha mark), the uptime of a target state the engine does not simulate, also as the class (a)
        sub-condition of a class (u) buff (Vauban passive's incapacitated target), "while aiming", "while invisible",
        and timing stats with random triggers; under `all_max` and `none` such an effect is the mode's point mass, on
        or off for the whole window, and forms no group; the uptime of a class (u) buff itself is read in every mode)
        that enter a nonlinear use, or a product of two of their own factors (Mecha Empowered and Vauban passive on a
        DoT: seed and tick, M_dot), are one on/off group:
        E = u_e·E[term | on] + (1 − u_e)·E[term | off], with the same state for the instance and every tick of the
        DoT it seeds (04 4.3: E = 1 + u·((1 + v)² − 1), not (1 + u·v)²; TV-04-41; A-12). Linear uses keep u_e·v·m_e.
     4d. target_undamaged U (04 §4.1, class (a); Paris Incarnon Vicious Promise: CC0+ +0.40, CDM0+ +2.00, 04 §5.12)
        is a schedule predicate: U holds at the instances of proc event e iff no instance of an earlier proc event of
        the unit has landed (4.1, T-41); every instance of e has the value of e (the state before the shot, CD-04;
        extra hits and zero-delay children included). In the health, armor and shield views:
           P_U(e) = Π_{events e′ before e} L_{e′}        ("before" as in E-8.4, order of 4.3)
           L_{e′} = P(no instance of e′ lands) = E[Π_ι (1 − f_{a(ι)})] over the instances ι of e′ other than derived
                    instances (extra hits, Melee Duplicate copies) and headshot-only children (06 E-6.24), which exist
                    only with a parent that lands, the expectation over e′'s random instance counts (02 E-2.2,
                    06 E-6.24); a shot of n_p pellets without children: E[(1 − f_a)^{n_p}], the on_miss probability
                    of E-8.15
        the factors of different events taken as independent (exact unless two events share a random instance
        count, a shot and its delayed children; Decision). At the default f_a = 1, U = 1 at the first event and 0 at
        every later one. Every expectation X of an instance of e (its direct damage, its quantities of E-8.2 and the
        DoT terms it registers, E-8.11) is
           X = X_off + P_U(e)·(X_on|σ0 − X_off|σ0)
        X_off with U false at the ordinary state; X_on|σ0 and X_off|σ0 with U true and false given that no earlier
        instance landed: step 4b's conditioning with every event before e removed (every group; Heat by E-8.6 with
        π_f = 0; r_f = 0 in E-8.27; no flat strip), which at t_e is the fresh state of 4.4 with its external stacks
        and at a later tick time holds only the procs of e and of later events; conditional-effect states and
        schedule multipliers as in the walk (A-6, G-11). Exact under A-1; only events with 0 < P_U < 1 need the
        σ0 terms (P_U = 1 gives X_on|σ0, P_U = 0 gives X_off; TV-08-37).
        Overguard view (og_present true for the whole window, 4.5): every instance damages only overguard, which does
        not count (04 §4.1), so U = 1 at every instance with the ordinary state. Layered passes: MC the live state
        (6.2); EV's expected path (E-8.21) U = 1 up to the first event that deals expected shield or health damage
        on the path and 0 after it (Decision, like the health thresholds of 4.5). T-02 none: U = 0; all_max and
        simulated read the state (04 §4.1). Steady metrics (A-10, an infinite past of events): U = 0, except in the
        overguard view (1). MC: the flag of 6.2.
  5. ARM (05 E-5.10 in full; 05 §19):
        E[1 − DR(A_eff)] = Σ_{n_COR} Σ_x Σ_{n_PUN} P(n_COR)·P_kh(x; τ)·P(n_PUN)
                              ·(1 − DR(A_eff(n_COR, x, n_PUN, s_flat(τ))))
        A_eff = A0                                                     if armor_strip_immune = all (05 9.6)
        A_eff = A_tot·(1 − heat_strip(x))·(1 − c_corr(n_COR))         otherwise
        A_tot = max(0, A0·f_flat·max(0, 1 − Σ_add) − P_pts)
        f_flat = max(0, B_A − s_flat(τ))/B_A (1 if flat_only immune); s_flat(τ) = expected count-weighted points of
           the earlier qualifying hits (05 E-5.11, §19: Shattering Impact, Metal Auger; Melee Duplicate copies and
           Metal Auger ticks enter with their existence probabilities; the randomness of s_flat is not enumerated,
           gap G-16)
        Σ_add = Σ_j a_j·Str_j + Σ_CP 0.18·aura_str + T-07 + companion % strips (Sharpened Claws) (05 E-5.10;
           a_j·Str_j: the ability strips of 05 9.3, Str_j = 1 for an entry not Str-scaled (Unairu Caustic Strike);
           a_j = 0 for each entry with `ability_source` true (04 §4.2) and T-07 = 0 when ability_debuff_immune = all,
           05 13.1; Unairu Caustic Strike, Corrosive Projection and the companion strips are never gated)
           + s_pun·n_PUN (05 E-5.10: Latron Incarnon Flensing Spikes, s_pun = 0.20 of 04 §5.7, else 0; not
           Str-scaled, never gated); P(n_PUN) is the E-8.3 Puncture distribution at τ (external T-43 stacks
           included, the view's Puncture cap; for an instance the same as its crit factor's PUN group, σ_S of its
           shot, CD-04), independent of n_COR and k_h (A-2); with s_pun = 0 the n_PUN sum collapses (P = 1 at the
           term 0); with s_pun > 0 a term's other PUN-group factors at τ (the crit factor of step 3, the Puncture
           CO indicator) are multiplied inside this sum (one group, step 1; step 4), never E[1 − DR]·E[c]; a DoT
           tick or Blast host hit reads n_PUN at its landing time (A-5, gap G-26); P_pts = Polarize 400·Str as
           05 9.3 assigns it (shields first), 0 for ability_debuff_immune = all (05 9.3, 13.1)
        c_corr = corr_strip(n) of 03, or c_corr_H of 05 E-5.12 when the Hydroid flag is set; 0 if Corrosive-immune
        heat_strip(x) = 1 − 0.5^(x/4); x from the strip counter, which outlives the episode (03 E-3.8; 05 E-5.10)
        (Corrosive and Heat together: TV-08-21)
  6. Minimum of 1 per type (05; after armor) and attenuation Att(·) (05): if the minimum can bind (the smallest
     per-type value over the enumerated states is < 1) or the target has attenuation, enumerate the crit tier k
     (marginal over n_PUN; conditional on the ARM state's n_PUN when ARM holds it, step 1) × ARM states (× n_VIR or
     n_MAG for attenuation), apply the function per state with every other factor at its expectation, and sum with
     the state probabilities (A-7); a step-4a predicate is one of those factors, taken at its probability (gap G-24)
```

Sources: CD-13 (overview: "target-state functions use the stack-count distribution, never f(E[n])"); `05` §19
("EV MUST take expectations over the stack and crit distributions (per crit tier and per stack state)"; "The minimum of
1 is applied per crit tier"); `02` E-2.9 ("E[c] MUST be averaged over the stack distribution"); `04` 4.3 (partial
uptimes). Step 4 applied to the CO term is the exact form of "CO bonuses are linear in n, so E[C] follows" (overview
4.2) when C multiplies a factor that reads a counted status; using `E[C]·E[rest]` instead is wrong by about 2 % in
TV-08-09.

### 5.6 Distinct-status count and sequential pellets

```text
E-8.10 Expected CO counts n_j and n_COL,j for instance j of a shot (sole owner of the expectation, overview 7.2; the
       rule is 04 E-4.2, the count definition and cap 03 E-3.12)
  n_j = n_ext + Σ_{s without external stacks} [ 1{present_s(σ_S)} + (1 − 1{present_s(σ_S)})·a_{s,j} ]
        (T-05 = expected)
  a_{s,j} = 1 − z_{s,j}        z_{s,j} of E-8.2: P(no instance before j delivered s), from the forward pass over the
            instances j' < j with their existence weights w_{j'} and the per-instance quantities of 02 E-2.18 (all
            sources: rolled, forced, Impact-triggered, Hunter Munitions, Debilitate, the event's single Encumber proc;
            an extra hit of an earlier instance is itself an instance j' < j, with its 04 E-4.14 procs and its share
            of the Encumber proc, 04 E-4.2); without Encumber
            a_{s,j} = 1 − Π_{j' < j} (1 − w_{j'}·A_{s,j'})
  n_COL,j = min(cap_COL, N_pre + K_j)                                    (04 E-4.2, 03 E-3.12; Decision there, OQ-433)
            N_pre = the live Cold count before the shot (E-8.3 at t_e, the COL group: the same draw as cold_cd(N_pre)
                    in the crit factor, which reads σ_S)
            K_j   = Cold procs delivered by the instances before j, independent of N_pre (A-1), with the E-8.3 form:
                    certain part Σ_{j' < j} c_{COL,j'} (instances with w = 1), mean Σ_{j' < j} w_{j'}·E[N_COL,j'] − the
                    certain part, P(K_j = 0) = z_{COL,j} when the certain part is 0
            the COL group of E-8.9 for instance j is the pair (N_pre, K_j): E[g(n_COL,j)·h(N_pre)] = Σ_{a, b}
            P(N_pre = a)·P(K_j = b)·g(min(cap_COL, a + b))·h(a) (Secondary Shiver b_cold·n_COL,j and the Shattering
            Frost indicator with cold_cd; TV-08-31); n_COL,j = 10 on a freezable target counts as 10 (Frozen, E-3.11)
            cap_COL per the view's og_present (4.5: 4 in the overguard view)
  instances j' < j: the pellets, merged tick, extra hits, Melee Duplicate copy and zero-delay children before j in the
  order of 4.2 (03 §7.1 P4a); w_{j'} their existence probabilities (E-8.2, T-41 included), unconditional also where j
  is a derived instance (extra hit, Melee Duplicate copy) or a child of an uncertain projectile (E-8.2 w_ι), whose
  parent exists whenever j does (A-6, G-6)
  random pellet count (n_pel = n or n + 1, f = frac(MS)): instance j = n exists with probability f; its terms are
  weighted by f (04 E-4.2)
  ragdoll: n_j, n_COL,j and every expectation of instance j are computed in each RAG branch with that branch's
  per-instance quantities and mixed with ρ_RAG,e (E-8.2, E-8.27; 02 E-2.13a); the sibling term a_{s,j} is a product
  over instances and is therefore never formed from mixed A_{s,j'} (TV-08-30)
  each indicator is a single-group function (E-8.9 step 2): E[1{present_s}·f_s] uses the group distribution;
  the sibling term pairs with f_s(0) (siblings' procs do not change debuffs, CD-04)
  cap: when more than n_max (03 E-3.12) types are countable, E[min(n_j, n_max)] uses the Poisson-binomial
  distribution of n_j (E-8.9 step 4a); below that the cap cannot bind (04 E-4.2 delegates the cap here)
  T-05 = weapon_types or manual(N): n_j is that deterministic number for every instance (overview T-05); no group
  enumeration enters the CO term
  a DoT seed uses the n_j and n_COL,j of its inducing instance (03 E-3.12)
```

Encumber attribution: this document follows `02` E-2.17/E-2.18 (the owner of per-instance proc expectations, overview
7.2): the event's single Encumber proc lands on instance i with probability e_i, and later instances count it; the
forward pass of E-8.2 carries the single-proc coupling exactly. `04` E-4.2 now states the same rule (OQ-810, closed).
The K_j form above follows overview 4.2 (certain procs plus a random part with the exact probability of zero, E-8.3),
not a plain Poisson count; `04` E-4.2 withdrew its earlier Poisson form and points here (TV-08-31).

### 5.7 DoT: per-proc expected landed damage

```text
E-8.11 DoT procs of s ∈ {SLA, TOX, ELE, GAS} created by event e (weapon side per proc: (S·c + a)·X, overview E-13,
       03 E-3.4, E-3.5: the crit factor c_k is inside the seed, so the "+1" accumulator a is not scaled by it)
  survival under caps (A-4, 03 §6.2: the oldest is replaced, ties by application order): a proc is still live for a
  tick at u (P2) iff fewer than cap_s procs of s were applied after it and before u, counting the later procs of its
  own instance, the procs of the later instances of e (order of 4.2) and the procs of later events:
     X_ι(u) = the later procs of s: the instances after ι in e and the events f with e < f, t_f < u, counted with the
              E-8.3 form (certain part Σ c, mean Σ η − Σ c, probability of zero Π (1 − π) when the certain part is 0)
     R_s(ι, u) = (1/η_{s,ι})·Σ_{r ≥ 0} P(N_ι ≥ r + 1)·P(X_ι(u) ≤ cap_s − 1 − r)       N_ι: the procs of s of ι in
                 the E-8.3 form (certain c_{s,ι}, mean η_{s,ι}, probability of zero 1 − w_ι·A_{s,ι})
                 (expected surviving procs of ι per expected proc; = 1 when cap_s = ∞; Σ over the instances of e of
                 η_{s,ι}·R_s(ι, u) with no later event equals E[min(N_e, cap_s)], TV-08-24 with Poisson counts)
  expected tick of e's procs at u =
     Σ_{instances ι of e} E[ ( S_ι·X_base,s·(m^o_{s,ι} + (1 + F_ι)·m^deb_{s,ι})
                               + [s ∈ {SLA, TOX}]·[ι not an extra hit]·a·X_base,s·η^o_{s,ι} ) · F_s(u) ]·R_s(ι, u)
     S_ι = the DoT seed of instance ι (03 E-3.4, with ι's CO count n_ι at t_e) without its crit factor c_k, which the
     crit-weighted proc mass m_{s,ι} of E-8.2 carries (C1 for crit-only procs); X_base,s = X of 03 E-3.4 (no c_k);
     m^o, m^deb, η^o and F_ι of E-8.2: a Primary Debilitate proc has the seed S_ι·(1 + F_ι) (with c) and no "+1"
     (03 §9.8, E-3.5; TV-08-36); an extra hit ι pays no "+1" (03 E-3.5), and its terms take the seed of the
     extra-hit DoT line below (S_ι·c = XH, c its parent's crit factor, 1 for Xata's Whisper's); the "+1" term is
     weighted by the expected proc count η^o_{s,ι}, not by m; F_s(u) = the enemy factor of an s instance at u (Viral,
     Magnetic, ARM, vulnerability per view)
     the expectation is taken per E-8.9: S_ι is affine in the presence indicators at t_e (step 2); the pairs it forms
     with m_{s,ι} (Puncture, Cold counted in n: same time, step 4) and with F_s(u) (Viral, Magnetic, Corrosive and
     Heat in ARM: two times, step 4b) are expanded exactly; never E[S_ι]·E[F_s(u)] (TV-08-19: −0.74 % on the first
     tick of a CO + Viral build); three exceptions: (i) EV takes E[S_ι·c·N_s] = E[S_ι·c]·E[N_s] over the TAU group
     (the TAU indicator in S_ι and n_TAU in the status chance of N_s, 02 E-2.11, not expanded jointly; gap G-20);
     (ii) with Flensing Spikes, the n_PUN of the ARM factor in F_s(u) as independent of the seed's PUN-group factors
     at t_e (crit factor, Puncture CO indicator; A-5, gap G-26); (iii) the predicate n_c ≥ 10 at t_e of the combined
     type c that a Debilitate proc needs (02 E-2.17b, inside η^deb) as independent of the factors of F_s(u) that read
     c at u (Viral; Corrosive in ARM; Magnetic), while its same-time pair with S_ι's indicator of c is exact
     (1{n_c ≥ 10}·1{present_c} = 1{n_c ≥ 10}, step 4; gap G-27)
  ticks at u = t_e + δ_s + m, m = 0 .. N_s − 1 (03 E-3.6); ELE and GAS tick 0 at P4c of e; every one of the N_s ticks
     lands, including the tick at the instance's own expiry time t_e + D_s (03 §7.3); only replacement removes ticks
     (DoT detonation is not produced in EV, A-14)
  ELE, GAS "+1" (one per tick group, 03 E-3.5): for each distinct landing point (u, phase), add
     a·X̄·(1 − Π_{e ticking at (u, phase)} (1 − π_{s,e}·R̄_s(e, u))) · E[F_s(u)]
     R̄_s(e, u) = Σ_ι η_{s,ι}·R_s(ι, u) / η_{s,e} (π·R̄ = the presence of a surviving proc of e: exact when
     cap_s = ∞, Decision otherwise);  X̄ = Σ η_{s,e}·X_base,s / Σ η_{s,e} over those e, no crit factor (Decision)
     a proc of an extra hit (the event's Encumber proc of ELE or GAS when it lands on one, 03 §9.8) and a Primary
     Debilitate proc (ELE, 02 E-2.17b) pay no "+1" (03 E-3.5): in this line π_{s,e}, η_{s,e} and R̄_s(e, u) leave
     out the extra hits of e and the Debilitate procs of every instance; π_{s,e} becomes π°_{s,e}, the π'_{s,e} of
     E-8.15 whose unit is every instance of e but its extra hits, with each instance's y0_ι and y1_ι of 02 E-2.18
     taken before E-2.17b (its A_s up to E-2.17a); the sums over ι run without the extra hits and with η^o in place
     of η; a group whose oldest proc is such a proc while an ordinary proc ticks with it keeps the "+1" here
     (Decision)
  BLA (A-9): one host hit max(1, 0.3·H) per stack at t_e + D_BLA, expected value with H per 03 E-3.9; the floor
     max(1, ·) is applied per crit tier (E-8.9 step 6)
  extra-hit DoT (E-14): every DoT proc of an extra hit, its forced proc of e_xh and the event's Encumber proc when
     it lands on the extra hit (02 E-2.17, e_s,i of the extra hit; 03 §9.8: seed XH, X_p of its own type s), with
     the E-14 tick form S_p·X_p·M_tick(τ), no "+1" (03 §9.5); Toxic Lash's Toxin procs take the build's
     SD, Saryn's passive included like every other proc of the build (overview D-037, T-16), so they share the
     weapon's Toxin duration; procs of one status with different durations are the A-4 exception (gap G-14)
```

**Little's law.** In steady state (5.9) the expected number of live instances of s equals the arrival rate times the
expected lifetime, so the DoT damage rate of s equals `λ_s × (expected landed damage of one proc)`; with every tick at
the steady target state this is `λ_s · Σ_m E[tick_m] · R_s(m)` with `R_s(m) = P(X(m) ≤ cap_s − 1)`, X(m) the procs of s
of the events of the periodic schedule after e and before the tick at `t_e + δ_s + m`, in the E-8.3 form (A-10; for a
continuous Poisson stream of rate λ_s, `Poisson(λ_s·(δ_s + m))`, TV-08-10; with several procs per instance, R_s(m) takes
the within-event form above). This is the wiki's "Avg Total Avg DoT = Modded Status Chance × Total Avg DoT × (1 + CC ×
(CDM − 1))" (`W:Damage/Calculation` lines 739-745) generalised to tick-time target states, caps and the "+1" of overview
E-13. The seed's CO term and the tick-time state are expanded as in E-8.11 with the steady distributions (the presence
window W_g and the tick-time window share the events of the periodic schedule that lie in both). Heat is excluded (5.4).

### 5.8 Window walk

```text
E-8.12 EV window walk for a unit, horizon T_end (t_win for window metrics, t_ttk_max for TTK)
  inputs: schedule records up to T_end; evaluation views
  build the proc-event list E (4.2) and the consumer list: every instance (at its hit time, P4), every DoT tick point
    and ELE/GAS group point (P2, P4c), every Blast fuse expiry (P2)
  for each event e in order (4.3):
     state at t_e: N_c,s, μ_s and Z_s (E-8.4) from c, η and π of earlier events, ρ_RAG,e (E-8.27), Heat P_H and
        P_kh (E-8.5, E-8.6), condition-effect state distributions (E-8.15), expected flat strip s_flat(t_e) (E-8.9
        step 5), schedule multipliers of the instances (06, 07)
     compute per instance, in the order of 4.2, with its existence probability w_ι (E-8.2; T-41 included), in each
        RAG branch of positive weight: expected direct damage per view (E-8.9), extra hits (E-4.13), the Melee
        Duplicate copy as a later instance of the shot (4.2; its CO count includes the parent's procs, E-8.10; with
        Toxic Lash or Xata's Whisper the copy is the extra hit of the earlier ability slot, 04 6.4), and the
        per-event quantities η, m, π, c, v (E-8.2); then mix the branches with ρ_RAG,e (E-8.2)
     register DoT procs of e (E-8.11), Blast stacks, condition triggers (E-8.15) and flat-strip hits
  evaluate every registered tick and Blast hit at its landing point with the state at that point (E-8.4 excludes
     events at or after the point in the order of 4.3)
  Heat: E-8.8 over all events
  landed[v] = Σ direct + extra hits + duplicate copies + ticks + Heat pulses + Blast hits with landing time ≤ T_end + ε
  dps_window[v] = landed[v](T_end = t_win) / t_win
  not produced in EV: Xata's Whisper detonation extra hits (04 E-4.13a; gap G-15); DoT detonation (03 §9.7; A-14,
     gap G-19)
```

The walk is causal: the expectations of event e depend only on earlier events, so rates that depend on the target state
(Tau status chance, Puncture crit chance feeding Hunter Munitions, conditions) need no fixed point in window mode.
TV-08-20 is the realistic check: the Braton Prime build of overview 3.8 over a 20 s window with two reloads.

### 5.9 Steady mode: `dps_burst`, `dps_sustained`

```text
E-8.13 Steady state of a unit
  steady period: the repeating pattern of the unit's schedule at the steady state, with the timing of the attack's
     resolution without its state-dependent terms (06 §5.9 own-event buffs included; gap G-21)
     constant-rate ranged attacks: one shot, T_per = 1/EFR;  BURST: one burst of BC shots, T_per = BC/EFR
     DUPLEX (06 4.2, E-6.12): a burst of BC = 2 shots with BD = 0 (press and release at the sequence time),
        T_per = 2/EFR = 1/FR_trig
     melee light_loop / slide_loop: one loop of N_C hits, T_per = T_loop (07 E-7.37)
     heavy-type melee plans: the period that 07 E-7.37 finds (expected-path state repeats), T_per its length
     child unit with T-22 off (section 9): the parent's period, with n_child (06 E-6.24) instances per parent shot
  per-period quantities at the steady state: η_s,per (procs of s per period), m_s,per, direct damage D_per[v]: Σ over
     the unit's instances of one period (pellets with E[n_pel] = MS, merged ticks, melee hits with their own stance
     multipliers S_j, combo multipliers, forced procs and CO ratios, extra hits, Melee Duplicate copies with w_ι)
  rate λ_s = r_per·η_s,per;  r_per = 1/T_per (burst) or ρ/T_per (sustained)       (06 E-6.26, E-6.29; 07 E-7.37)
  arrival state (A-10; overview 4.2 and 2.4 `stack_mean`, adopted from OQ-806): the steady period repeated from an
     infinite past, every event with its steady per-event quantities; each consumer (an instance at its offset in the
     period, a DoT tick at its offset after its proc) reads E-8.4, E-8.27, E-8.5 and E-8.6 over the earlier events of
     that periodic list (grid offsets k·T_per of E-8.0a; only the events within the longest duration, or D + 4·h_dn for
     Heat, before the consumer matter)
        constant-rate schedule, a shot:  μ_s = (η_s − c_s)·K_s,  N_c,s = c_s·K_s,  Z_s = (1 − π_s)^{K_s},
                                         K_s = #{k ≥ 1 : k·T_per < D_s}             (overview 4.2)
        DUPLEX: the press shot's window holds 2·#{k ≥ 1 : k/FR_trig < D_s} earlier shots; the release shot's window
                holds one more, the press shot of its own sequence (same grid time, earlier in the order of 4.3);
                μ_s, N_c,s and Z_s use these counts as for a constant-rate shot (TV-08-32: 22 and 23 at FR_trig 2,
                D = 6, where the constant-rate rule at 1/EFR would give 23 to both)
        the time average λ_s·D_s is not used: it overstates the arrival count by up to one event's procs (+4.72 %
        on the metric of TV-08-17, 1 shot/s, D = 6)
     sustained: every earlier event of the arrival window is kept with probability ρ (the cycle-average proc rate of
        overview 4.1 as a thinning of the burst stream): η → ρ·η, π → ρ·π, r_f → ρ·r_f, certain procs become random
        with probability ρ (c → 0; their mean ρ·c joins μ); ρ = 1 gives the burst state (Decision; UNVERIFIED
        metric choice, overview 4.1)
  joint fixed point over x = (the per-event quantities η, π, c of every status and the RAG entry probabilities, E[state]
     of every class (b) effect whose trigger or value feeds a rate or a damage term, e.g. Primary Frostbite multishot
     from Cold procs):
     x⁽⁰⁾ = (the per-event quantities at the fresh target state, fresh-state effect states);  x⁽ⁿ⁺¹⁾ = F(x⁽ⁿ⁾): the
     arrival state from x⁽ⁿ⁾, per-event quantities and rates at that state, effect states from E-8.15b at those rates;
     stop when every component satisfies |x⁽ⁿ⁺¹⁾ − x⁽ⁿ⁾| ≤ 1e-12·max(1, |x⁽ⁿ⁺¹⁾|) or n = 200 (warning
     `ev.steady.no_convergence`); the iteration is monotone when every coupling raises rates (Tau raises SC,
     Puncture raises crit and Hunter Munitions, Frostbite raises multishot; 02 4.9); for any other coupling the
     update is damped, x ← (x + F(x))/2, from n = 50 on (Decision)
  Heat presence and strip: E-8.5 and E-8.6 at the arrival (5.4; E-8.7 is the Poisson-stream reference); Heat pool:
     window mean (E-8.14)
  multi-pellet shots: the CO counts per instance j (n_j, n_COL,j) by E-8.10 with the steady arrival state
  schedule-driven factors: steady means of 06 §10.4 (beam ramp, Kohm pellets, first/last shot, sniper combo,
     Peacemaker), combo
     (07 E-7.37) and conditions at their steady values (04 E-4.9, E-8.15b)
  permanent flat armor strips (05 E-5.11) have no stationary value: the ARM factor of every steady quantity is its mean
     over the shots in [0, t_win] of the uninterrupted (burst) or real (sustained) schedule with s_flat at its expected
     value before each shot and every other state at the steady state (Decision, like the Heat window mean)
```

```text
E-8.14 Steady metrics per view v
  dps_burst[v]     = D_per[v]/T_per + Σ_{s ∈ {SLA, TOX, ELE, GAS, BLA}} λ_s·L_s[v] + H_burst[v]
       D_per[v]   = expected direct damage of the unit's instances in one steady period (E-8.13); for a one-shot
                    period D_per/T_per = EFR·D_shot with D_shot the expected direct damage of one shot
       L_s[v]     = expected landed damage of one proc of s at the steady state (E-8.11 with R_s(m) of 5.7; BLA: the
                    host hit of A-9); ELE and GAS add their group "+1" at the steady group-presence probability
       H_burst[v] = (EV Heat landed in [0, t_win] on the uninterrupted schedule) / t_win, with every other state at
                    the steady state and per-shot Heat values at the steady state (overview 4.2 "Heat window mean")
       uninterrupted schedule: 06 E-6.11 with Mag = ∞ (no reload), from t = 0, except for a bow with finite ammo
       and an exalted bow, not in Incarnon form (06 E-6.26 bow row): their nock is part of the steady period
       (T_per = 1/EFR, E-8.13), so their uninterrupted schedule is their real schedule 06 E-6.11 (Mag = 1, the nock
       reload after each magazine); melee: the 07 schedule
  dps_sustained[v] = ρ·D_per[v]/T_per + Σ_s λ_s·L_s[v] + H_sust[v]   with λ_s at r_per = ρ/T_per and the arrival
                     state thinned by ρ (cycle-average rate, overview 4.1; E-8.13), D_per and L_s at that steady
                     state, the 06 sustained means (per-magazine spool-up, the Kohm pellet mean η_pel, the
                     steady-magazine beam-ramp mean η_rmp, the sniper-combo window mean of 06 E-6.16a; 06 §10.4,
                     overview 4.2),
       H_sust[v]  = (EV Heat landed in [0, t_win] on the real schedule 06 E-6.11) / t_win
  attacks without reload (melee, infinite-ammo states while active, an Incarnon form within one activation, ρ = 1,
     06 E-6.29): dps_sustained = dps_burst by construction; likewise a bow with finite ammo and an exalted bow, not in
     Incarnon form (ρ = 1, and their uninterrupted schedule is their real schedule)
  gauge-gated attacks (06 6.7, E-6.26: no EFR): no steady metrics; dps_burst, dps_sustained, dmg_per_shot,
     dmg_per_mag and hit_infight are reported as "not available"
  child unit (T-22 off): T_per, ρ of the parent's firing attack; D_per holds only the child's own instances, so a group
     sum (section 9) counts each instance once
```

Sources: overview 4.1 (definitions), 4.2 (steady mode); `W:Damage/Calculation` lines 444-459 ("Average Burst DPS =
Average Shot × Effective Fire Rate", ramp at max), 531-560 ("Average Sustained DPS = Average Burst DPS × Proportion of
Time Spent Shooting") and §Melee DPS ("Average DPS = Avg Hit × Modded Attack Speed / Base Combo Length", the per-period
average for melee); `06` §10; `07` E-7.37 ("dps_burst = damage over the last full period / period length"). The wiki's
formulas exclude status damage; adding DoT by Little's law is the Decision of overview 4.1. TV-08-20 compares
`dps_burst` with the average of a long uninterrupted MC run over a whole number of shot periods after the stacks have
filled (−0.02 %, gap G-1 at the Puncture cap); TV-08-17 shows the arrival rule on a slow weapon, where it matches the
exact long-run mean (the time average λ·D would be +4.72 % high, a plain Poisson count at the arrival mean −1.62 %).

### 5.10 Conditional stacks in EV

Owner of the condition model: `04` (E-4.8 state machine, §4.2 fields, E-4.9 EV steady state, E-4.21 Enervate). Window
mode (`04` E-4.9: "window mode: 08 walks the expectation through time with the same chain"):

```text
E-8.15 Window walk of one class (b) effect (T-02 simulated, and effects without maximum in all_max; A-6)
  trigger units: the units of the effect's trigger and hit_unit (04 §4.1: pellets, shots, instances including
     extra hits, or melee inputs; shots of the schedule; bursts; reloads; schedule events; DoT tick points where the
     effect's row names DoT ticks, below), in the order of 4.3, each with
     success probability p_i = chance × P(trigger condition at the unit) × P(trigger_cond before the unit), read on
     the unit's instances that exist (w_ι of E-8.2, T-41 f_a and fractional pellets included; 04 E-4.9 weights each
     unit by its existence); the last factor is 1 unless the effect has the 04 §4.2 field trigger_cond, a class (a)
     predicate (Burning Hate: target_affected_by(HEA); Furis Incarnon Stormburst: target_affected_by(ELE)), whose
     probability is read under the expected target state before the unit (σ_S of its shot, CD-04; at a tick point,
     before the tick): presence from E-8.4 (1 with external stacks), E-8.5 for HEA (at a P2 point an episode that
     ends in P3 of that time still counts), E-8.9 step 4d for target_undamaged; it is independent of the unit's own success (A-1), and its values at different units, which
     share the status timeline, are taken as independent (A-6, G-6); a Heat pulse unit has
     target_affected_by(HEA) = 1 (a pulse needs a live episode); an extra
     hit, and every instance of a child attack (06 E-6.24, E-6.25: AoE explosions, zero-delay or delayed, child
     projectiles, spores, lingering ticks), is a unit of its own under hit_unit = pellet, shot or instance, not an
     instance of its parent's unit; so a shot unit holds only the pellets of one shot, or its merged beam tick, and
     its instances lie in one proc event (4.2). Sources: 04 §4.1: extra hits count "each as one more unit of its
     effect's hit_unit", a shot unit is "all pellets of one shot on one target"; 04 E-4.21 counts "one per AoE
     explosion", and the Enervate line below takes Π over the pellets; `W:Secondary_Enervate` L44-46 and L80:
     delayed explosions and spores register as hits of their own; lingering ticks follow the same rule (Decision,
     UNVERIFIED); whether a zero-delay child in the same game tick merges with its parent's unit is UNVERIFIED, as
     for extra hits (04 OQ-436). Under hit_unit = input each of them is instead an instance of its input's unit
     (04 §4.1: one unit per input "whatever its number of strikes, extra hits or enemies hit"; on_melee_input below
     counts input starts only):
     on_hit P(some instance of the unit exists) (1 at f_a = 1 for a unit that exists with certainty);
     DoT ticks as units (an on_hit effect whose 04 row names its weapon's DoT ticks as triggers, hit_unit =
        instance: Burning Hate, 04 §5.3): one more unit per tick landing point (u, phase) of the weapon's SLA, TOX,
        ELE and GAS procs (E-8.11, P2 or P4c), with P(trigger condition) = P(some tick lands there) = 1 − Π (1 −
        π_{s,e}·R̄_s(e, u)) over the events e and types s ticking at that point (π·R̄ of E-8.11's ELE, GAS line, every
        proc included; the ticks at one point are one unit, their union, since the effects that use it have one
        stack: Decision), and one per Heat pulse point g (E-8.8; a pulse is the Heat episode's tick, 03 E-3.7) with
        P = Σ_k ι_k·(Σ_live P_l at g) over the ignitions k whose pulse grid holds g (E-8.8's decomposition); a tick
        unit's gain is applied after the tick (its own damage reads the state before it, CD-04);
     on_crit, on_tier1_crit, on_big_crit P(some instance of the unit has k ≥ 1, k = 1, k ≥ 2) (a pellet or instance
        unit: its own P); an extra-hit unit has its parent's P for on_crit and on_tier1_crit (it reuses the parent's
        k, 02 §1; 0 for a Xata's Whisper extra hit, which cannot crit, `W:Extra_Hit` L159) and 0 for on_big_crit
        (04 §4.1, E-4.9, E-4.21; Decision there, UNVERIFIED, 04 OQ-436), its success taken as independent of its
        parent's unit (A-6, G-6); in an input unit an extra hit adds nothing to these probabilities (its k is its
        parent's);
     on_status(s) P(some instance of the unit delivers ≥ 1 proc of s) (03 §6.4): an instance is one trigger event
        however many procs of s it delivers (rolled and forced procs, the procs of 02 E-2.15 to E-2.17b, a merged
        beam tick with b·SC_r > 1): `W:Cascadia_Flare` §Notes "Only one stack can be added per damage instance;
        applying multiple Heat status effects … in a single hit will not generate multiple stacks",
        `W:Arcane_Hot_Shot` §Notes "stacks are created per infliction of Heat status, not per proc"; a unit of one
        instance ι: w_ι·A_s,ι (02 E-2.18, all sources); a unit of several instances (hit_unit = shot: the pellets
        of one proc event; hit_unit = input: its strikes with their extra hits and child instances, in the proc
        events they lie in): 1 − Π over the unit's proc events e of (1 − π'_{s,e}), π'_{s,e} the forward pass of
        E-8.2 for π_{s,e} (which carries the event's single Encumber proc) in which every instance ι of e that is
        not in the unit (under hit_unit = shot: its extra hits and zero-delay child instances, each a unit of its
        own, above; as for on_plain_hit below) counts no proc of s: at it the pass takes y0_ι = 1 − π_any,ι,
        y1_ι = π_any,ι and d_s = 0 (it can still take the event's Encumber proc, which then counts in ι's own
        unit, w_ι·A_s,ι); such a step keeps z° + z¹, so it moves π' only before a later instance of the unit (an
        extra hit between pellets) and never after the unit's last one (zero-delay children follow all pellets,
        4.2); π'_{s,e} = π_{s,e} when every instance of e is in the unit, as for an input unit, whose extra hits
        and child instances are its instances (above; TV-08-35); inside each RAG branch (E-8.2);
        never the proc count η_s of E-8.2 (E-8.15b); MC alike: one E-4.8 trigger event, with one chance draw, per
        such unit (6.3 (b));
     on_status(any) 1 − Π over the unit's instances ι of (1 − w_ι·d_ι), with d_ι = P(instance ι delivers ≥ 1 proc
        of any type and source) (04 §4.1, E-4.9; 03 §6.4):
        an instance whose procs are rolled and forced only: d_ι = π_any,ι of 02 E-2.17;
        with Hunter Munitions, Internal Bleeding, Hemorrhage, Flashing Bleed (melee Incarnon), Magnetic Welt or
           Seeking Talons (02 E-2.15, E-2.16, whose procs π_any leaves out for Encumber, 02 OQ-218):
           d_ι = 1 − P(no delivered proc), from the instance's joint distribution over its crit tier and procs
           (02 E-2.18), which factorizes as in 04 E-4.9:
           P(no delivered proc) = P(no delivered proc | k = 0)·(1 − P(k ≥ 1)·p_HM·h_ι), the first factor that of
           on_plain_hit below, p_HM of 02 E-2.16 (0 without the mod), h_ι = ς_i·[SLA ∉ Imm], the [delivered]
           factor of 02 E-2.18 for s = SLA (03 §6.4): 1 when a Slash proc added to the instance would be delivered,
           whether or not the instance carries a forced Slash proc of its own, else 0 (Hunter Munitions is the only
           source that needs k ≥ 1, and with k ≥ 1 and no delivered Hunter Munitions proc the delivered procs are
           distributed as at k = 0, CD-03; at h_ι = 0 no Slash of the instance is delivered, so the Seeking Talons
           draw that Hunter Munitions suppresses changes nothing); on an instance with ς_i = 1, RAG = 0 and no
           immune type, P(no delivered proc) = (1 − π_any,ι)·H_SLA,ι and d_ι = 1 − (1 − π_any,ι)·H_SLA,ι, with
           H_SLA of 02 E-2.18 (without a rolled proc no Impact triggers E-2.15);
        the product is formed inside each RAG branch (E-8.2); several statuses of one instance count once;
     on_headshot hs_i and on_weak_point_hit wp_i of the unit's direct instances (02 E-2.4, E-2.10; 04 §4.1, E-4.9):
        1 or 0 as 02 evaluates their part r_i (part(<name>), T-32 weak spots, torso_only attacks and T-03 fallbacks
        to the body part included); radial instances, DoT ticks and extra hits never count (0);
     on_plain_hit (04 §4.1, E-4.9): Π over the unit's instances of P(k = 0)·P(no delivered proc): no instance crits
        or delivers a status of any source (03 §6.4); crit and status rolls are independent (CD-03, A-1), and
        P(no delivered proc) counts only the procs an instance with k = 0 can carry (on-crit procs such as Hunter
        Munitions, 02 E-2.16, need k ≥ 1); for an instance whose procs are rolled and forced procs only,
        P(no delivered proc) = 1 − π_any,i of 02 E-2.17 (an E-2.20 draw averaged over its outcome, 02 E-2.20); with
        Seeking Talons, or an Impact-triggered proc of 02 E-2.15 whose Impact is not delivered (RAG = 1 or IMP
        immune, 03 §6.4), it comes from the instance's joint distribution enumerated as in 02 E-2.18; the product
        over the instances of one event is formed inside each RAG branch (E-8.2); an extra hit is a unit of its own
        (04 §4.1; under hit_unit = input a factor of its input's product, above): 1 − Σ_s e_s,ι for a Xata's
        Whisper extra hit ι (it cannot crit and its Void proc does not count, 04 §5.12, but the event's Encumber
        proc can land on it when its Void proc is delivered and adds a non-Void status, 02 E-2.17, E-2.18; 1
        without Secondary Encumber), 0 for any other extra hit with a forced proc (Toxic Lash; 04 §5.12);
     on_fire: one unit per shot of the schedule, 1, whether or not it hits (hit_unit not read);
     on_miss: one unit per shot, P(no direct instance of the shot hits) = E[(1 − f_a)^n_p] over the shot's pellet
        count n_p (02 E-2.2; n_p = 1 for a merged beam tick, E-2.3; T-41, 4.1), 0 at f_a = 1 (hit_unit not read);
     on_full_burst_hit: one unit per burst of a burst-fire attack, at its last shot (its gain applied in that
        shot's P4b, after the shot's instances), P(trigger condition) = Π over the burst's shots of
        (1 − E[(1 − f_a)^n_p]) (every shot hits; 1 at f_a = 1; hit_unit not read; 04 §4.1, E-4.9);
     on_melee_input: the input starts of light, slide, aerial and wall inputs (07 §7.5 input_start), p_i as on_hit
        with hit_unit = input; on_throw: each throw of the melee schedule (07 §9.4), 1;
     on_melee_hit_count(n): p_i = (p_i of on_hit)/n, the mean of 04 E-4.9 (no effect of 04 §5 uses it);
     count_within(of, k, Δt), and hits_within(k, Δt) = count_within(on_hit, k, Δt): the units i of `of`, with
        P(trigger condition at unit i) = q_i · P(at least k − 1 successes among the earlier units j of `of` in the
        walk, in the order of 4.3, with t_i − t_j ≤ Δt on the grid of E-8.0a), a Poisson-binomial of their q_j,
        where q_j is the P(trigger condition) of `of` at unit j as this list gives it, without the effect's chance
        (p_i = chance × that, as for every trigger: the chance applies to the firing only, 04 E-4.9); a firing does
        not consume its hits (04 E-4.9, 04 OQ-443); firings that share earlier units are taken as independent (G-6);
     next_shot_after(x): the units of x, with consume_on = next_shot (04 §4.2, E-4.9);
     schedule events (reload, reload from empty, first/last shot) 1; while_aiming, while_firing and combo(c) are
        conditions, not trigger units (04 E-4.9); all at the expected target state (A-6)
  refresh, single stack, gain g:      P(active at τ) = 1 − Π_{i before τ, t_i > τ − D} (1 − p_i);  stacks = min(m, g)
  independent timers, gain g, cap m:  N(τ) = successes among the units in (τ − D, τ): Poisson-binomial({p_i});
                                      stacks = min(m, g·N(τ))   (exact under A-6; the cap keeps the newest, A-4 argument)
  duration = none (04 §4.2, E-4.8; Burning Hate, Reaver's Rapture, Blazing Barrel, Mauler's Magazine, Sequential
     Skullbuster): D = ∞ in every line of E-8.15 and E-8.15b (the windows take every earlier unit, k_eff = k, q = 0);
     only reset_on and consume_on remove stacks, so at a steady rate λ > 0 an effect with neither is at its cap m
  uses_own_trigger (04 §4.2, E-4.8; Leaded Gas): the instances of trigger unit i (a shot unit: every instance of
     the triggering shot, as 04 §5.3's Leaded Gas row states) read the state after unit i's own trigger, so P(active)
     and N(τ) at them count unit i itself, with its success taken given the instance's existence (chance ×
     P(trigger condition | the instance exists): the chance for on_weak_point_hit at an instance with wp = 1), and
     in the chain unit i's step precedes their use; in E-8.15b likewise, they read the steady state followed by
     unit i's own step (single stack: 1 − q·(1 − p_i))
  every other combination of the 04 §4.2 fields (shared_lose_one, shared_lose_all, no_refresh_while_active,
     consume_on, reset_on, decay): exact forward chain over σ = (k stacks, t_l last refresh time, c uses since the
     last activation, r counted reset events), start (0, −∞, 0, 0) or the T-02 start state; between units, expiry
     per 04 E-4.8:  shared_lose_one: k_eff(τ) = max(0, k − floor((τ − t_l)/D));  shared_lose_all: k_eff = k·[τ − t_l < D]
     at trigger unit i, with probability p_i:
        refresh = no_refresh_while_active and k_eff(t_i) > 0: no change
        otherwise: k ← min(m, k_eff(t_i) + g), t_l ← t_i            (m = none: no cap)
     at a unit of the reset_on kind, with its probability (Strun on_reload = 1; Secondary Enervate follows its own
        line below): r ← r + 1;
        if r = count: k ← 0, r ← 0
     reset_on = (on_miss, count) (Double Tap): a shot's miss and its own trigger units are one outcome, not
        independent units (the shot misses exactly when none of its direct instances hits, 04 E-4.9), so each shot
        is one step of the chain (TV-08-34):
        with P(miss) = E[(1 − f_a)^n_p] (the on_miss unit above) no direct instance of the shot exists, nor any of
           their extra hits, and r ← r + 1 (if r = count: k ← 0, r ← 0);
        otherwise h ≥ 1 of its pellets hit, with P(h) = Σ_n P(n_p = n)·C(n, h)·f_a^h·(1 − f_a)^(n − h)
           (02 E-2.2; n_p = 1 for a merged beam tick), and those h pellets and their extra hits are the shot's
           trigger units, each with chance × P(trigger condition | it hits), r unchanged;
        at f_a = 1, P(miss) = 0 and the step is the ordinary one
     at a consume_on use (next_shot, next_heavy, next_shots(k): schedule events, deterministic): the use reads
        value(τ⁻); then c ← c + 1, and k ← 0, c ← 0 when c reaches the use count
     states with k_eff = 0 and zero counters merge into the empty state
  E[value(τ)] = E[min(v·k_eff(τ), value_cap)·decay(τ)] (04 §4.2, E-4.8; value_cap = none: v·E[k_eff(τ)·decay(τ)]);
     effects that feed a nonlinear stage use the state distribution (E-8.9 step 1),
     except a member of 01 E-1.14's S (ST-2, ST-3) with m > 1: it takes E-1.14's binary form, on at m with probability
     E[k_eff(τ)]/m, in every bucket it feeds (gap G-25)
  Secondary Enervate (04 E-4.21): forward distribution over (h, b, f) along its hit units in the order of 4.3, start
     (0, 0, 0). f = 1 once a unit at the current grid time has raised b; f ← 0 at the first unit of each new grid
     time. A unit in state (h, b, f) gives its crit-rolling instances (the pellets of a shot unit or its merged tick;
     the instance of a child-instance unit) CC = CC_E-5 + 0.10·h, and P(big | h) = 1 − Π over those instances
     (1 − P(k ≥ 2 | CC(h))), averaged over n_PUN at the unit (0 for an extra-hit or expiring-Blast unit). Then
     h ← h + 1; if big and f = 0: b ← b + 1, f ← 1; (h, b) ← (0, 0) when b = r + 1 (f kept). A crit-rolling
     instance's damage uses Σ P(h, b, f)·E[c | CC(h)] at its unit, and its other crit-dependent quantities (the
     crit-weighted proc mass of E-8.2, P(k ≥ 1) of 02 E-2.16, P(k = 0) of on_plain_hit) the same mixture over h
     (E[c] is not linear in CC with Vigilante, 02 E-2.7, nor P(k ≥ 1) = min(1, CC)); a quantity of the whole unit
     that is a product over its instances (on_plain_hit's Π over a shot unit's pellets) is formed at each h and then
     mixed, as P(big | h) above, never as the product of per-instance mixtures (04 E-4.21). An extra-hit unit's
     damage uses its parent's crit factor (02 §1), never its own h
```

```text
E-8.15b Steady state of one class (b) effect (rate λ of successful triggers; Poisson approximation of 04 E-4.9,
        except the exact single-stack consume_on use below)
  on_status(s): λ counts the trigger units that deliver ≥ 1 proc of s (E-8.15: one event per instance however many
     procs of s it delivers), r_per·Σ p_i over the units of one steady period (E-8.13), not the proc rate
     λ_s = r_per·η_s,per of E-8.13
  single stack, independent timers (E[min(m, g·N)], N ~ Poisson(λD)), shared_lose_one: 04 E-4.9
  value_cap (04 §4.2): E[value] = E[min(v·k, value_cap)] over the steady distribution of k that each line here gives,
     never min(v·E[k], value_cap) (as E-8.15)
  shared_lose_all (04 E-4.9 delegates it here, OQ-427): with p = 1 − e^{−λD}, the effect is active with probability p
     and, given active, the triggers since the last gap longer than D number K with P(K = j) = p^{j−1}(1 − p):
        E[stacks] = p·Σ_{j ≥ 1} p^{j−1}(1 − p)·min(m, g·j)        g = 1: p·(1 − p^m)/(1 − p)          (TV-08-26)
  no_refresh_while_active, single stack: active periods of D alternate with Exp(λ) waits: P(active) = λD/(1 + λD)
  consume_on with uses at the steady period's use times: at a use, the stacks are those gained since the previous use
     and still alive: single stack (refresh) used up by each use (next_shot, next_heavy) P(active at use) =
     1 − Π_j (1 − p_j) over the trigger units j of the effect (p_j of E-8.15, chance included; the steady period
     repeated from an infinite past, A-10) that land after the previous use (the units of the previous use's own shot
     included) and before this use, with t_use − t_j < D (04 E-4.9 `next_shot_after`; exact for a single stack;
     TV-04-54); other stack timers, no_refresh_while_active and next_shots(k) with k > 1: the E-8.15 chain over one
     steady period, iterated until its state at the period start repeats within 1e-12
  reset_on: renewal-reward over reset cycles (reset_on = (on_miss, count) with the per-shot step of E-8.15,
     TV-08-34 (b)): forward reach probabilities of the states from the reset state until the remaining mass is
     < 1e-15
  Secondary Enervate: the stationary distribution P_u(h, b, f) of the E-8.15 chain at each position u of the
     steady period's unit sequence (the period repeated from an infinite past, A-10; a reset continues at the next
     position, so a cycle starts after the resetting unit and its start position can vary): the chain iterated over
     whole periods from (0, 0, 0) until its distribution at the period start repeats within 1e-12 (any method with
     the same result within 1e-12 is allowed). The crit-rolling instances at u mix over P_u(h) as in E-8.15
     (04 E-4.21); CC̄_E,u = CC_E-5 + 0.10·E[h at u] (symbol enervate_cc_mean of 04) is their mean crit chance,
     and E[c] at CC̄_E,u equals the mixture only when E[c] is linear in CC (no Vigilante). With one unit per period
     CC̄_E,u is the renewal-reward ratio CC_E-5 + 0.10·E[Σ_cycle h] / E[units per cycle] and reproduces TV-04-21
     (1.279708, 1.531938, 1.831333); with a Xata's Whisper extra-hit unit after each one-pellet shot, rank 5 and
     CC_E-5 = 0.5, the shot units have CC̄_E,u = 1.607273 (04 TV-04-56 (e)), not the all-unit mean 1.557273; with a
     zero-delay explosion unit after each one-projectile shot, rank 0 and CC_E-5 = 1.5, the projectile has 1.593797
     and the explosion 1.572082 (04 TV-04-56 (f); b raised per unit would give 1.563952 at both)
```

`all_max` and `none` need no walk (point masses, `04` 4.3), except effects without a maximum (Secondary Enervate), which
E-8.15 walks under `all_max` as under `simulated` (`04` 4.3). Class (c) and (u) effects enter linear uses as `u_e·v·m_e`
(`u_e·min(v·m_e, value_cap)` with a `value_cap`, `04` §4.2, E-4.8), with u_e the uptime the T-02 mode reads (E-8.9 step
4c; under `all_max` and `none` an uptime that T-02 governs is not read and the effect is the mode's point mass, `04` 4.3
"User uptime outside `simulated`"); a nonlinear use, or a product of two of their own factors, uses the on/off mixture
of E-8.9 step 4c with one state per instance and its DoT (A-12). Composition and quantization (ST-2, ST-3) are such a
nonlinear use for every conditional contribution that enters them: they follow `01` E-1.14 (for class (b) its binary
form: on at the full count m_e with probability E[k_e]/m_e, E[k_e] of E-8.15 at τ or of E-8.15b, exact for m_e = 1, gap
G-25; the on/off states with probability u_e (as in E-8.9 step 4c) for class (c) and (u), never the point value
`u_e·v·m_e`; `01` TV-01-28). On the quantities other than A, F, C, CC and CD, other than those the resolution forms
itself (the composition of ST-2 and ST-3 and the crit and status chance set-overrides per gate state, the `extra_only` G
members per pellet) and other than the timing and schedule stats (gap G-21), EV takes the variables of a conditional
term that differ between the instances of a shot at the shot's first pellet (gap G-22), and a hit-outcome gate or a
predicate on the distinct count at its probability (gap G-23).

### 5.11 Complexity notes

E-8.4 is a sliding-window sum per status (O(1) amortised per consumer). E-8.6 needs the events within `4·h_up` and
`4·h_dn + D` of τ. E-8.8 is O(K·M·L) for K ignitions, M events per episode and L live entries (L ≤ events within D).
E-8.9 step 4b re-evaluates a group's distribution once per conditioning window; step 4a costs 2^|R| times a
Poisson-binomial convolution over at most 17 types. E-8.3 solves λ° once per (consumer, status) whose μ or Z changed
(Newton converges in a few steps from λ = m); the RAG branches of E-8.2 double the per-event work only for events with
0 < ρ_RAG,e < 1.
Implementations MAY use prefix products in log space for Z(·) (with a separate count of factors equal to 0) and any
algebraically equivalent order of summation; results MUST agree with the direct formulas within 1e-12 relative
(the test vectors use 1e-9).

---

## 6. Evaluator (b): Monte Carlo

### 6.1 Random number generator and keying

```text
E-8.16 Counter-based RNG (overview U-6, 4.3)
  generator:  Philox4x32-10 (Salmon et al., Random123), multipliers 0xD2511F53, 0xCD9E8D57, Weyl constants
              0x9E3779B9, 0xBB67AE85; round: (hi0, lo0) = mulhilo(0xD2511F53, c0), (hi1, lo1) = mulhilo(0xCD9E8D57, c2),
              c ← (hi1 ⊕ c1 ⊕ k0, lo1, hi0 ⊕ c3 ⊕ k1, lo0); the key is bumped by the Weyl constants before rounds 2..10
  key:        (k0, k1) = (seed mod 2^32, floor(seed / 2^32))                       seed: u64 (T-29, default 0)
  counter:    c0 = run (u32)
              c1 = rng_mech(name) = FNV-1a 32-bit of the mechanic id's UTF-8 bytes (offset 0x811C9DC5, prime 0x01000193)
              c2 = (a << 20) | i                     a < 4096 attack index, i < 2^20 shot index of the anchor
              c3 = (j << 16) | b                     j < 65536 sub-instance index, b < 65536 block index
  draw:       the k-th draw (k = 0, 1, 2 ...) of a given (run, anchor, mechanic) in processing order uses block b = k >> 1;
              half 0 (k even): x_lo = x0, x_hi = x1;  half 1 (k odd): x_lo = x2, x_hi = x3;
              m = ((x_hi << 32) | x_lo) >> 11, i.e. u = floor((x1·2^32 + x0)/2^11)·2^−53 ∈ [0, 1) for half 0
  anchors (E-8.0 for instances):
     per-instance draws (02 4.8: "crit_roll" ... "st"; "enc" once per instance tried, "enc_type" on the instance that
              succeeded, 02 E-2.17; "deb", "deb_type", "deb_comp", 02 E-2.17b; "hit_frac" of T-41, drawn first, only
              when f_a < 1): the instance's anchor
     shot-level draws ("ms_pellets", 02 E-2.2, E-2.3): j = 0xFFFF
     reload-level draws: a = the firing attack whose magazine reloads, i = reload number, j = 0xFFFE
     per-run draws (the random phase of a class (c)/(u) on/off process, E-8.18): a = 0, i = 0xFFFFF, j = 0xFFFD,
              mechanic "eff/<effect id>/phase"
     conditional effects ("eff/<effect id>", trigger draws of 04 E-4.8 with p < 1): the anchor of the triggering
              unit (the instance; for a shot unit its j = 0 instance; for a reload unit the reload anchor)
     melee draws (07: "combo_acc", "combo_rc", "combo_curse", "glaive_volatile"): the anchor of the hit or tick that
              rolls them (a Volatile explosion: the anchor of its glaive throw hit)
  derived instances: extra hits use the parent anchor and the mechanic id "xh/<source>/<name>" (source = catalogue id
              of 04, e.g. "xh/xata/sc_count"); Melee Duplicate: "dup/<name>"; the duplicated extra hit of 04 E-4.15's
              bug path: "dup/" followed by the full id of the extra hit it copies (e.g. "dup/xh/xata/sc_count",
              "dup/xh/<source>/enc"), on the same parent anchor; Xata's Whisper detonation extra hits
              (04 E-4.13a): "xd/<name>" on the anchor of the instance whose proc created the detonating stack
  an index outside its range is an error (no wrap-around); i = 0xFFFFF and j ≥ 0xFFFD are reserved for the sentinel
              anchors above (E-8.0 keeps every instance anchor below them)
```

```text
E-8.17 Mapping draws to outcomes
  Bernoulli(p):         success iff u < p          (p ≤ 0 never, p ≥ 1 always; exact fractions, D-017)
  floor + Bernoulli(f): n + [u < f]                (pellets, crit tier, proc count: 02 E-2.2, E-2.6, E-2.12)
  categorical(w):       the first s in the enumeration order of overview 2.2 with u < Σ_{t ≤ s} w_t; if rounding
                        leaves u ≥ Σ w, the last s with w_s > 0
  uniform over a list:  index floor(u·L)
```

T-41 (4.1): a schedule instance of attack a with f_a < 1 draws "hit_frac" before its other draws and hits iff u < f_a
(Bernoulli); an instance that misses draws nothing else, and its derived instances (extra hits, Melee Duplicate copy,
headshot-only children, `06` E-6.24) do not exist. The draw order is the one of `02` 4.8: per shot "ms_pellets"; per
instance "crit_roll", "crit_vig", "sc_count", "sc_type" (one per proc), "cedo_type", "aug_type", "aug_ele", "ib",
"welt", "hm", "st" (`02` E-2.20 added the two "aug" draws); then per
proc event "enc" (one draw per instance tried, keyed by that instance's anchor, until one succeeds) and "enc_type"
(keyed by the anchor of the instance that succeeded); then per instance "deb", "deb_type", "deb_comp" (TV-08-23). `07`
adds "combo_acc", "combo_rc", "combo_curse" and "glaive_volatile"; `04` adds the "eff/<id>" trigger draws; the derived
prefixes "xh/", "dup/", "xd/" repeat the ids of their instance ("dup/xh/…" for the duplicated extra hit of `04`
E-4.15's bug path, E-8.16). Ordinals count per (run, anchor, mechanic), so the order matters only within one mechanic.
Two builds evaluated with the same seed see the same draw for the same (run, anchor, mechanic, ordinal): common random
numbers (overview 4.3). FNV-1a values of the `02` and `07` ids and of "hit_frac" are
listed in TV-08-02; the registry of mechanic ids is the union of these lists, the effect ids of `04` and the derived
prefixed ids, and an engine unit test MUST assert that every registered mechanic id hashes to a distinct value. Sources:
Philox constants and known-answer outputs reproduced from Random123 (`kat_vectors`) by an independent implementation
(TV-08-01); FNV-1a reference values ("" → 0x811C9DC5, "a" → 0xE40C292C, "foobar" → 0xBF9CF968) checked.

### 6.2 Run state

```text
Target (one per pass; pass V on an enemy with overguard: two, the `overguard` view's with og_present = true and the
  other views' with false, 4.5):
  per capped status s: live entries ordered by application seq: (t_apply, t_expire, source attack, seq)
  DoT instances (SLA, TOX, ELE, GAS): (seq, s, S_p incl. c_k and Part_dot, X_p, N, next tick m, cancelled flag)
  Heat episode: t_ign, pool [(seq, S_q·X_q, D_q, SD_q)], t_exp, next pulse; strip counter k_h, pending up/down steps
  Blast fuses: (seq, H_p, expiry);  Frozen: (until);  ragdoll RAG: (until) (03 E-3.13);  VOI, KND, LIF, MIC single
  states;  external stacks N_ext,s of T-43 / T-06 (03 §6.3)
  pools (layered passes): OG, SH, HP, gate_until, adaptation state, health-threshold flags
  flat armor strip s_flat (05 E-5.11, permanent)
  target_undamaged flag U (04 §4.1; E-8.9 step 4d): true at the start; cleared after the processing step (P4b of a
  shot; after the tick group or pulse in P2) in which an instance first damages shields or health: in pass V every
  instance that lands does, except on the overguard view's timeline, where U is never cleared; in the layered
  passes the routing decides (damage to overguard only does not count)
Attacker: schedule cursor per firing attack; combo counter and timers (07); sniper combo (06); condition-effect
  states (04 E-4.8: stacks, timers, use and reset counters); on/off state and phase of each class (c)/(u) effect with
  u_e < 1 used nonlinearly (A-12); magazine state is read from the schedule records
Accumulators: per view: landed in window, pending, per bin, per source and type; crit-tier histogram; uptime per bin;
  parity hit records (when requested); TTK and shots/ammo to kill (layered passes)
Event heap: key (τ̂, phase, sub_key, seq) (4.3)
```

### 6.3 Event processing

```text
E-8.18 One pass of one run (r)
  start: draw the phase φ ~ U[0, T_period) of every class (c)/(u) on/off process (per-run anchor, E-8.16); the
     effect is on during [φ + k·T_period, φ + k·T_period + T_on) for every integer k, k < 0 included (a run can start
     inside an on-interval, so P(on at t) = u_e at every t); φ, T_on and T_period are each converted to the grid once
     (E-8.0a) and the switch times are integer sums. A process exists only for 0 < u_e < 1 (TV-08-33), with u_e as
     the T-02 mode reads it (04 4.3, E-8.9 step 4c): an uptime that T-02 governs (E-8.9 step 4c: class (c), or a
     target state the engine does not simulate, Vauban passive's incapacitated target included) has a process only
     under `simulated`.
     (T_on, T_period), with T_on = u_e·T_period in exact arithmetic:
       u_e from the effect's default uptime (on, period) (04 4.3, e.g. the Mecha mark duration and interval):
                                                                   (on, period)
       u_e set by the user for the effect (04 4.1, 4.3: the uptime input of an effect that T-02 governs (E-8.9
       step 4c), read only under `simulated` (under `all_max` and `none` the effect is a point mass and has no
       process), or the uptime of a class (u) buff itself, read in every mode; Decision, UNVERIFIED: a user uptime
       states no period):
          the effect has a default uptime (on, period):            (u_e·period, period)
          else it has a stack duration 0 < D < ∞ (04 4.2 `duration`, at the build's rank, 04 4.4 Duration):
                                                                   (D, D/u_e)
          else (a unit cycle):                                     (u_e, 1) s
     EV reads only u_e (E-8.9 step 4c, A-12), so this choice changes MC results only, never EV
  events: shot (from the schedule, inserted lazily), stack/DoT expiry (removes presence only; never cancels a tick,
     4.3), Frozen end, ragdoll end (03 E-3.13), Heat strip step, condition expiry or decay step, combo expiry (07),
     sniper decay (06), DoT tick (one per instance and tick; ELE/GAS grouped at processing time), Heat pulse, Heat
     episode end, Blast fuse expiry, Magnetic-break tick (layered only), on/off switch of a class (c)/(u) process (P1)
  loop: pop the smallest key; process per 03 §7.1:
     P1 transitions; P2 damage (ticks, pulses, fuses), each tick group one instance (03 E-3.5), routed per pass (the
        gain of a tick or pulse trigger unit, E-8.15 Burning Hate, right after its group, 4.3); a
        Blast host hit that detonates creates Xata's Whisper's detonation extra hit right after it (04 E-4.13a; also in
        P4b detonations); P3 Heat end;
     P4 shot S: (a) for each instance of S in order: the T-41 hit draw (4.1), damage against σ_S (CO count with
        earlier instances of S; RAG read from σ_S, 03 E-3.13), draws per E-8.16/E-8.17, extra hits after their parent;
        on a parent melee instance with k = 1 and a successful
        "dup/..." Bernoulli(p_dup): the Melee Duplicate copy as the next instance (4.2), or, with Toxic Lash or Xata's
        Whisper active, a copy of the extra hit of the earlier ability slot right after that extra hit (04 6.4);
        (b) apply all procs of S (insertion, replacement, Frozen, Heat join/ignition, Blast detonation, ragdoll entry
        per 03 E-3.13), Magnetic-break procs after the procs of the breaking instance, condition gains (a
        uses_own_trigger gain was applied in (a) before its unit's instances, 4.3), flat-strip hits; (c) zero-delay
        ticks; (d) DoT detonation (03 §9.7)
     every damage instance is evaluated once per view of the pass (view pass) or routed once (layered pass)
  stop: view pass: no shot with s_i > t_win and no instance with hit time > t_win is processed (E-8.1a); continue P1-P3
        until no tick, pulse or fuse remains (pending, credited); layered passes: at the kill (HP ≤ 0) or when no
        event ≤ t_ttk_max remains
```

The cycle of a user uptime (Decision, UNVERIFIED; adopted from T13b's provisional rule, CONTRACTS.md request
R-T13b-1): the user's uptime input is a fraction and states no on-time or period, and no source gives one. Keeping the
default period reproduces the default process when the user's u_e equals the default uptime (TV-08-33 (b)). Without a
default uptime, D is the shortest on-interval one trigger produces (Proton Snap: 20 s per wall latch; a refresh only
lengthens it), so the period is D/u_e. Without either, no time scale exists and the 1 s cycle is a convention; MC's
state then changes several times within a DoT's duration, the case in which G-17 is largest. The choice moves MC's
nonlinear uses (G-17) and the spread over runs; the MC mean of a linear use (`u_e·v·m_e` at every t) and every EV
output do not depend on it.

### 6.4 Passes

| Pass | Target | Horizon | Draws |
|---|---|---|---|
| V (views) | non-depleting; every instance evaluated for each existing view of E-8.1b; on an enemy with overguard two status timelines, `og_present` true for the `overguard` view and false for the others (4.5) | shots with s_i ≤ t_win; DoT continuation for pending | keys of E-8.16 (both timelines) |
| L (layered) | depletion OG → SH → HP, shield gate, overflow, Magnetic break, adaptation, health thresholds (05 E-5.25) | until kill or `t_ttk_max` | the same keys (same draws for the same anchors) |
| L0 (parity only) | as L with `arm_t = 1` (armor ignored, the inspiration's Health-panel TTK, D-802) | as L | the same keys |

Pass L0 runs only when parity outputs are requested and A0 > 0. Pass L stops creating extra hits for a parent that
kills (`04` 6.2) and processes no instance after the kill (remaining pellets of the killing shot hit nothing).

### 6.5 Aggregation across runs

```text
E-8.19 Statistics over runs r = 0 .. R − 1 (R = n_runs), values x_r reduced in run order
  mean      x̄ = (Σ_r x_r)/R
  sd        s = sqrt(Σ_r (x_r − x̄)²/(R − 1))  (R ≥ 2; R = 1: s undefined, reported as none)
  SE        s/√R;  CI95 = x̄ ± 1.959963984540054·SE;  CI99 = x̄ ± 2.5758293035489004·SE
  quantile  qnt(p) (Hyndman-Fan type 7): sort ascending x_(0) ≤ ... ≤ x_(R−1); g = (R − 1)·p; l = floor(g);
            qnt = x_(l) + (g − l)·(x_(l+1) − x_(l)) (qnt = x_(l) when g = l or l = R − 1);
            a term involving +∞ gives +∞ (TTK of runs that did not kill)
  median = qnt(0.5) (equals the inspiration's "mean of the two middle values", JS L13269-13273, which also gives
            Infinity when one of them is infinite)
  median CI99 (distribution-free, oracle 11.3): ranks l = floor(R/2 − 1.28791465·√R), u = ceil(1 + R/2 + 1.28791465·√R),
            clipped to [1, R], interval [x_(l), x_(u)] (1-based)
```

Decisions (conventions, not game rules): sample sd with R − 1; normal-approximation CIs of the mean; quantile type 7
of Hyndman and Fan (1996), the default of R and numpy; the median CI from the normal approximation of the binomial
distribution of order statistics (1.28791465 = z_0.995/2).

Runs are independent and MAY be computed in parallel; per-run results are stored by run index and reduced in run
order, so results are bit-identical for any thread count (overview 4.3).

---

## 7. Time to kill

### 7.1 MC TTK

```text
E-8.20 TTK of run r (pass L): the time τ of the damage instance (direct, tick, pulse, Blast hit, extra hit, break
       tick) after whose routing HP ≤ 0; +∞ if no kill by t_ttk_max
  outputs over runs: kill probability P_kill = #{finite}/R; median qnt(0.5), which is +∞ ("not killed") whenever it
     involves an infinite order statistic: R odd and more than half of the runs not killed, or R even and at least
     half of them; mean over killed runs; qnt(0.05), qnt(0.95)
  shots to kill: number of shots whose P4 was executed up to and including the kill (the killing shot included;
     shots at the same time after the killing shot are not processed; a P2 tick that kills at the fire time of a shot
     kills before that shot's P4, so that shot is not counted); ammo to kill: Σ of their cost c_i (06 6.1); not
     killed: none
  flag shield_regen_possible from 05 10.5
```

### 7.2 EV TTK

```text
E-8.21 EV TTK (expected path; overview 4.2)
  run the window walk E-8.12 with T_end = t_ttk_max on the layered view: pools OG, SH, HP (05) as deterministic numbers
  each consumer in order deals its expected damage per layer: E[D^OG], E[D^SH] (non-bypass types), E[D^HP] split
     into bypass and non-bypass parts, routed by 05 E-5.25 with g = g' = 1 (no shield gate) and fractional overflow;
     OG overflow discarded (CD-08); a break emits the expected Magnetic-break proc with E[n_MAG] (03 E-3.10 is linear
     in n); overguard-dependent caps and the overguard ragdoll immunity follow the expected path (og_present =
     expected OG > 0; 4.5, E-8.27); health-threshold
     predicates per 4.5 (simulated: from the expected HP before the consumer); target_undamaged per E-8.9 step 4d
     (1 up to the first event that deals expected shield or health damage); attenuation and M_dps per consumer on
     its expected damage; adaptation (05 E-5.23) is driven by the expected per-type health damage of the path, and
     per-hit caps apply to the expected value of each consumer (Decision: the expected path is one deterministic run
     of the 05 rules with expected inputs)
  T_EV = time of the first consumer after which HP ≤ 0
  κ = (Σ_{consumers c at T_EV} ΔHP_c − HP_before) / HP_0 ≥ 0      overkill margin at T_EV: ΔHP_c is the expected HP
     damage of each consumer at time T_EV, routed as if the kill did not stop the walk (all pellets of the killing
     shot, its extra hits and ticks at that time); HP_before = expected HP before the first of them; HP_0 = HP pool
  shots_to_kill_EV = #{shots whose P4 is at or before the killing consumer};  ammo_to_kill_EV = Σ their c_i
  not killed by t_ttk_max (ttk_extrap = true): extrapolate phase by phase from the remaining pools with the sustained
     per-layer rates of the steady state (E-8.14 on the view of each layer; per-type split of the steady breakdown):
        d_OG = dps_sustained[overguard];  d_SH = dps_sustained[shield] (non-bypass types);
        d_BP = the bypass-type part (B_SH, 05 E-5.15) of dps_sustained[A] and d_HP = dps_sustained[A],
              A = armor if A0 > 0 else health
        T_OG = OG_rem/d_OG;  T_SH = SH_rem/d_SH;  HP_1 = HP_rem − d_BP·T_SH  (Toxin keeps draining health while the
              shield is up; OG absorbs every type, so nothing drains during T_OG)
        T_EV = t_ttk_max + T_OG + T_SH + max(0, HP_1)/d_HP               if HP_1 > 0
        T_EV = t_ttk_max + T_OG + HP_rem/d_BP                            if HP_1 ≤ 0 (killed through the shield)
     a phase with zero remaining pool takes 0 s; a positive pool whose rate is 0 gives T_EV = +∞ ("never") (TV-08-22)
     no steady metric (gauge-gated attacks, 06 E-6.26): the rates are the mean per-layer DPS of the walk over
        [t_ttk_max − min(t_ttk_max, 10 s), t_ttk_max] (Decision); if that is 0 as well, T_EV = +∞
```

T_EV is an expectation-path estimate, not the mean of the TTK distribution (overview 4.2); with no shield gate it can
be shorter than every MC sample (TV-08-13). The MC distribution is the reported TTK (overview 4.5).

### 7.3 TTK horizon

`t_ttk_max` (default 60 s) bounds the schedule and the layered pass; the inspiration's TTK is bounded by its DPS window
and has no extrapolation (D-804). Shields never regenerate (`05` 10.5).

---

## 8. Outputs

Per evaluation unit and per view unless stated. "EV" and "MC" mark the evaluator; both are computed on request.

### 8.1 DPS

| Output | Definition |
|---|---|
| `dps_burst[v]` (EV) | E-8.14 |
| `dps_sustained[v]` (EV) | E-8.14 |
| `dps_window[v]` (EV) | E-8.12: expected landed damage in [0, t_win] / t_win (headline, default optimizer metric) |
| `dps_window_mc[v]` (MC) | per run x_r = landed_r[v]/t_win (pass V); mean, sd, CI95, median, qnt(0.05), qnt(0.25), qnt(0.75), qnt(0.95) (E-8.19) |
| `dps_series[v][k]` | landed damage with landing time in bin k divided by the bin's length within [0, t_win], k = 0 .. K − 1, K = ceil(t_win/b); bin of a landing time τ ≤ t_win + ε: k = min(K − 1, floor(τ̂/b̂)) on the time grid (E-8.0a), so damage at exactly t_win (and within ε of it) goes to the last bin; the last bin's length is t_win − (K − 1)·b. EV: expected value; MC: mean, qnt(0.10), qnt(0.90) over runs (TV-08-27) |

### 8.2 Breakdown

Landed damage in the window split by source: direct per damage type t (the post-enemy-side D_t; under attenuation the
attenuated sum is attributed in proportion to the pre-attenuation D_t), DoT per status s, Heat pulses, Blast hits,
extra hits per source, Melee Duplicate, lingering child ticks. EV: expectations; MC: means over runs. The parts sum to
the view's landed damage. Magnetic-break damage exists only in the layered passes (D-054) and is reported in the TTK
breakdown of pass L (MC mean over runs of the damage routed up to the kill or `t_ttk_max`, split by the same sources
plus "Magnetic break"; EV: the same split along the expected path of E-8.21).

### 8.3 Stacks, distinct count, uptime

EV steady (5.9): `E[n_s] = Σ_k k·P(n_s = k)`, `P(n_s ≥ 1)`, `P(n_s = cap_s)` for every status the unit can apply, as
seen by the parent hits of one steady period at their arrival (A-10), averaged over those hits with their existence
weights (E-8.3; Heat: P(live) = P_H and the strip distribution P_kh of E-8.5 and E-8.6 at the arrival);
`E[n] = n_ext + Σ_s P(present_s)` over the types without external stacks.
Window curves (`uptime[s][k]` = mean of `1{n_s ≥ 1}`, `stacks_mean[s][k]` = mean of n_s, over bin k of `dps_series`):
MC: the time average over the bin, averaged over runs; EV: the time average over the bin of the E-8.3 quantities
from N_c,s, μ_s and Z_s at τ (E-8.4), which are piecewise constant between events, so the bin average is the
duration-weighted sum over the event intervals inside the bin. Both are bin averages, so EV and MC are comparable.

### 8.4 Crit-tier distribution

`crit_tier_dist[x]`: EV steady: `P(k = x)` at the steady state, averaged over n_PUN (`02` E-2.7, E-2.9); EV window: the
mean of `P(k = x)` over the direct instances of the window, weighted by their existence probabilities w_ι (E-8.2) and
averaged over n_PUN at each instance's time. MC: histogram of the tiers of direct instances in the window (pass V),
normalised. The EV window distribution is the counterpart of the MC histogram.

### 8.5 Damage per shot and per magazine

`dmg_per_shot[v] = dps_burst[v]/EFR` for ranged attacks (expected damage, DoT included, of one shot at the steady
state); melee: the mean per hit over the steady period of E-8.13, `dps_burst[v]·T_per/N_hits` with N_hits the parent
hits of the period (stance hits differ, `07` E-7.37); `dmg_per_mag[v] = dmg_per_shot[v]·N_mag` (`06` E-6.27; none for
N_mag = ∞); Kohm family (`06` E-6.18, E-6.27): `dmg_per_mag[v] = N_mag·dmg_per_shot_η[v]`, where `dmg_per_shot_η` is
`dmg_per_shot` with the pellet mean η_pel of `06` §10.4 applied to the quantities `06` §10.4 lists (not to the procs
from the listed status chance), because N_mag there counts the shots of the steady walked magazine, in which the
pellet count spools up. Not available for gauge-gated attacks (E-8.14).

### 8.6 TTK outputs

MC (E-8.20): P_kill, median, mean of killed runs, qnt(0.05), qnt(0.95), shots and ammo to kill (median over killed
runs), `shield_regen_possible`, the TTK breakdown of 8.2. EV (E-8.21): T_EV, κ, `ttk_extrap`, shots and ammo to kill.

### 8.7 Pending DoT

`out_dot_pending[v]`: expected (EV) or mean (MC) damage landed after t_win by procs applied at or before t_win (4.6).

### 8.8 Parity outputs (the inspiration's result rows)

Computed per attack, per view of E-8.1b, from MC runs, for integer t_win only (the inspiration's buckets assume an
integer window, `JS L12787-12801`). A **parent hit** h is one direct instance of the attack (pellet, merged beam tick,
melee hit; a Melee Duplicate is its own hit; children are their own attack's hits), in schedule order. Membership:
the instances the view pass processes, i.e. hit time ≤ t_win + ε (E-8.1a); a pellet fired before t_win that lands
later is not a parity hit.

```text
E-8.22 Per run r, per view v
  direct_h   = direct damage of h + extra-hit direct damage (Xata, Toxic Lash hit, other E-14) + flat-per-status
               damage (04 catalogue, e.g. Cascadia Empowered)
  status_h   = credited DoT (4.6) of the procs h applied, extra-hit DoT included
  total_h    = direct_h + status_h
  buckets    N = #hits; slot = t_win/N; bucket[s] = Σ_p total_p·|[p·slot, (p+1)·slot) ∩ [s, s+1)|/slot, s = 0 .. t_win − 1
             (by hit index, not time; N = 0: all buckets 0)                                     (JS L12787-12801)
  queue_dps_parity_r = median(bucket)                                                          (JS L12802-12805)
  avg_direct_r = mean_h direct_h;  avg_status_r = mean_h status_h;  avg_total_r = avg_direct_r + avg_status_r
  median_total_r = median_h total_h                                                             (JS L12217-12238)
  ttk_parity_r: Health, Shield, Overguard rows: pass L0 TTK (armor ignored); Armor row: pass L TTK (D-802)
Reported ("average over cycles" replacement, D-088): for each quantity, the median over runs; for queue_dps_parity
  also min and max over runs; TTK median with +∞ for runs that did not kill ("not killed"). One run (R = 1) gives the
  inspiration's single "random queue".
```

In the compat profile the same definitions apply with compat per-hit values (D-801 for the per-bullet averages,
D-086 credited accounting).

### 8.9 "More details" timeline

One MC run (run index chosen by the user, default 0), one view: for every parent hit in time order: hit number (1-based
index of the parent hit) and time, damage on the view, crit tier and crit factor c_k, effective armor and DR at the
hit, stance and combo multipliers, Xata's Whisper damage, Toxic Lash direct hit and its one-tick value (separately),
flat-per-status damage (Cascadia Empowered and other `04` flat-per-status sources), statuses applied (with Primary
Debilitate's added component procs marked, and their tick value), the one-tick weapon-side value of each DoT proc
applied, live stacks of every status labelled "before the hit (game order)": the state σ the hit's damage used, which
excludes the hit's own procs (CD-04; the inspiration's popup counts them, D-030); reload records numbered "↻ #n" with
start and end, and Heat episode boundaries, interleaved by time (overview 4.5; `I:feat` §13).

### 8.10 Weapon and enemy panels

Weapon panel per attack: resolved stats of ST-1 to ST-7 on the fresh target (no statuses), conditions per T-02 at t = 0,
CO count per T-05 at the fresh state: per-type `q_t·Y·(1 + F)`, total, CC, CDM, SC, MS, FR, EFR, magazine, reload, ammo
cost, charge, burst values, falloff. Enemy panel: `05` scaled pools, armor and DR, innate DR, immunities, caps.

### 8.11 EV-versus-MC deviation flag

When both evaluators ran: `dev[v] = dps_window[v] − mean(dps_window_mc[v])`; flag iff E-8.24 fails; the flag lists the
gap classes active in the scenario (section 12).

### 8.12 Display rounding

Numbers are rounded only for display with `floor(x + 0.5)` (overview U-5); times with three decimals; percentages
from fractions. Engine values are never rounded.

---

## 9. Attack groups and combine attack effects

```text
E-8.23 Groups
  family(a): a firing attack (06 E-6.23: no parent; a reload-triggered attack of 06 9.5 counts as firing) with all
             its descendants (children, lingering children)
  group 𝒢 = one family with ≥ 2 attacks (Acceltra Prime impact + explosion, Lenz charged shot + blasts, Catabolyst
             reload grenade impact + explosion; the inspiration's `comb` lists are exactly such families,
             research/external/inspiration/samples/weapon-*.json; I:feat §10)
  T-22 on (default in the game profile, overview T-22 and CD-12, adopted from OQ-802): the group is one evaluation
             unit: all member instances on one target state merged by time with normal expiry (CD-12); per-attack
             outputs are the members' shares of the unit's landed damage; group outputs are the unit totals; group
             TTK from passes L/L0 of the unit
  T-22 off (default in the compat profile; a user choice in the game profile): every attack is its own evaluation
             unit (own status timeline, own TTK); each unit's quantities range over its own instances only (4.1), so
             group outputs are sums that count every instance once: dps_*[𝒢][v] = Σ_{a ∈ 𝒢} dps_*[a][v] (EV and
             per-run MC sums); no group TTK
  child unit (T-22 off): its instances are the child instances of the parent's shots (06 E-6.24, 9.3); EFR, ρ and the
             steady period are the parent's (E-8.13, E-8.14)
```

Alternative firing attacks (normal fire and Incarnon form, light and heavy melee, zoom modes) are never grouped: they
are not fired together. A child is never evaluated without its parent's schedule: when T-22 is off it is evaluated on
the parent's shot times with only its own procs on the target. This is a Decision from the game rule that children are
created by parent hits (overview 2.3; `F:weapon` §10.1; `06` 9.2-9.3), not parity: the inspiration gives every attack,
children included, its own shot schedule from that attack's own stats (`I:agg` §7.5, §2), which D-810 records.

With T-22 off, the group sum of a parent and its children ignores the debuffs one member's procs put on the others
(Viral, Corrosive and Heat strip, the CO count) although in game they hit one target (CD-12), and no TTK exists for the
real kill by the whole family; that is why the game profile makes the family one unit by default (overview T-22,
CD-12; OQ-802, closed). The compat profile keeps T-22 off, the inspiration's per-attack evaluation (`I:agg` §7.5).

---

## 10. Optimizer metrics

The optimizer scores builds with the EV evaluator and confirms finalists with MC (overview 4.4; search in
`docs/architecture/`). Every metric is evaluated for one unit (attack or combined group, or a group sum) and one view.
The view `auto` is armor when A0 > 0, else health (the inspiration's default, `I:opt` §2).

| Metric | Definition | Better |
|---|---|---|
| `dps_window[v]` (default) | E-8.12 | higher |
| `dps_burst[v]`, `dps_sustained[v]` | E-8.14 | higher |
| `ttk` | E-8.21 on the layered view; ordering E-8.26 | lower |
| `ttk_noarmor` | E-8.21 on the layered view with `arm_t = 1` (the EV counterpart of pass L0): the inspiration's TTK for the defense rows health, shield and overguard, where "the layer only toggles whether health is computed through armor" (`I:opt` §2; D-802); ordering E-8.26 | lower |
| `hit_infight[v]` | expected damage of one parent hit at the steady state: direct + extra hits + flat-per-status + credited DoT of its procs, `Σ_{s ∈ {SLA, TOX, ELE, GAS, BLA}} η_{s,hit}·L_s[v] + η_{HEA,hit}·L_HEA[v]` with `L_HEA[v] = H_burst[v]/λ_HEA` (the steady Heat credit per proc: every pulse is credited to its procs, 4.6, so the credit rate equals the Heat damage rate); the EV counterpart of "avg per bullet (total)" | higher |
| `hit_fresh[v]` | expected damage of the first shot on the fresh target: all its instances at the first fire time (pellets, zero-delay children, extra hits) + the credited DoT of their procs: every tick, pulse and Blast hit at its own landing time with the target state produced by that shot's procs alone (no later shot), with normal expiry (a Viral proc of the shot stops amplifying its ticks after D_VIR; ticks at the expiry time land, 4.3); Heat: the episode ignited by that shot alone | higher |
| `ammo_window` | Σ c_i over shots with s_i ≤ t_win (`06`) | tie-break, lower |
| `ammo_to_kill` | E-8.21 | tie-break, lower |
| weighted objective | `Σ_u w_u·M_u` over units u (e.g. normal attack and heavy attack, or the members of a family) with user weights w_u ≥ 0 and one DPS-type metric M (all members the same metric and view); for TTK only the combined unit of T-22 on is allowed (a sum of per-attack TTKs means nothing) | higher |

TTK metrics (`ttk`, `ttk_noarmor`, `ammo_to_kill`) are defined only for a single attack or a T-22-on group; for a
group sum (T-22 off) the optimizer refuses them (no group TTK exists, section 9).

```text
E-8.26 TTK ordering of two builds A, B
  band(X) = 0 if killed by t_ttk_max, 1 if extrapolated, 2 if never
  A better than B iff band(A) < band(B), or equal bands and:
     band 0: T_EV(A) < T_EV(B), or T_EV equal and κ(A) > κ(B)
     band 1: T_EV(A) < T_EV(B)
     band 2: larger fraction of the total pool (OG + SH + HP) removed by t_ttk_max on the expected path of E-8.21
             (the stuck layer has rate 0 by definition of the band), then higher dps_sustained[auto]
```

The score of every build the optimizer returns ranked (the best build, the alternatives, the per-mix bests, the best
build of each buff-portfolio row) is the metric of that build under the scenario returned with it: the input scenario
with the optimizer's own options applied (a search window, the T-09 start combo, T-20, a buff-portfolio row's buffs,
T-03 `body` when weak points are excluded, T-02 `all_max` of the inspiration-compatible preset) and no other change. The
search and the ranking use one window, the t_win of that scenario, and evaluating a result's build under its returned
scenario (the calculator, a share link) reproduces the reported score (contrast `I:opt` Q10, `I:feat` quirk 14). The one
exception is an effect filter, which has no scenario input: when the architecture's `NO_FACTION`, `NO_ON_KILL` or
`ALLOW_NEXT_SHOT` off zeroes some effects of an item that stays in the build for its other effects (Galvanized
Aptitude's on-kill stacks, a riven's faction trait), the reported score leaves those effects out, and the calculator,
which applies them whenever the scenario activates them, can give another value (the inspiration strips the conditional
part of mixed on-kill mods in the same way when `noOnKill` is set, `min.pretty.js@7bb6` L15573-15577). MC confirmation
of a finalist: `dps_window_mc` mean, CI95 and the deviation flag of 8.11 with the same seed for every finalist (common
random numbers, E-8.16). When the metric is `dps_window` and the flag fires for any finalist, the optimizer reports the
flag with its gap classes and re-ranks the finalists by the MC mean (Decision: MC is the game-faithful evaluator,
overview 4.3); EV ranks stay visible next to the MC ranks. For the other metrics the flag is reported and the ranking is
unchanged.

---

## 11. Compatibility profile and oracle procedure

### 11.1 Compat flags owned by this document

The compatibility profile (overview 4.6, 5.1) switches every register row whose Toggle includes `Compat` (`Compat`
alone or `User (T-xx) + Compat`). It is an **MC-only** profile (Decision): several Compat rows are path-dependent and have no expectation form in the algorithm of section 5
(D-017 whole-percent chances, D-027 per-proc Heat timers, D-029 Viral and Magnetic keeping their last value, D-030
own-hit timing, D-031 frozen tick terms, D-036 truncated durations, D-086 credited accounting), so the EV evaluator
returns "not available" for a compat scenario. The resolved stats of ST-1 to ST-7 are shared, so the deterministic
panels (OC1 of 11.3) exist in both profiles. Oracle comparisons use the MC outputs. Rows owned here:

| Row | Compat behaviour |
|---|---|
| D-086 | `dps_window` and every credited quantity use the inspiration's credited accounting: each proc's full DoT counts at its hit with the target state at the hit; Nightwatch Napalm credited for `min(6, floor(t_win − i·t_win/N))` s with i the hit index (`JS L10772-10774`, `I:agg` Q8) |
| D-087 | the headline DPS shown is `queue_dps_parity` (median of index buckets) |
| D-089 | TTK per the inspiration (`JS L13593-13804`, `I:enemy` §9.2): horizon t_win (D-804), per attack, base durations and tick counts (SD ignored), Blast and Magnetic break ignored, DoT tick values frozen from the source hit's record for the layer current at the tick, Heat sources summed per pulse on a shared 6 s timer (refreshed by every Heat hit) with the first pulse 1 s after the first proc, overflow discarded on every layer (D-049); ties per D-803 |
| D-801 | the per-hit quantities of E-8.22 take the inspiration's values (`JS L12197-12238`, `L11998-12010`; `I:agg` §6, §7.4, Q10): `direct_h` = curr_dmg + xataTotal + dmgOnStatusEff + Toxic Lash direct hit; `status_h` = Σ_s one-tick value × curr_duration × (count of s in the hit) + Toxic Lash tick × its duration; the per-hit total that fills the `queue_dps_parity` buckets and gives `median_total` is the inspiration's `totalDmg` (its own credited status sum, Xata's Whisper with the headshot factor `hc` twice, the Toxic Lash hit and ticks, Debilitate, napalm, Reconifex Heat); `avg_total` stays `avg_direct + avg_status`, which excludes napalm, Reconifex Heat and Debilitate |
| D-802 to D-804 | as listed in section 15 |

The shield gate (D-048) and every row marked `—` have no compat switch; scenarios that touch them are not oracle-safe.
Inspiration TTK behaviours that belong to `—` rows are therefore not switched either: Gas instances beyond 10 skipped
(D-035), Toxic Lash's 8 ticks and its doubled direct hit and ticks (D-037, D-805), and the Toxin-only `armorFull` map of
the Armor-row TTK on shielded targets (D-052; the former D-806). The averaging statistic (D-088) needs no switch: parity
outputs report the median over runs in every profile (8.8).

The `05` rows D-501, D-502 and D-510 are `Compat` but inert (overview 4.6 item 1). The inspiration's behaviour there
rests on per-enemy data that only its own enemy list carries (`elemRes`, `innateDR` and `immun.status` of
`research/external/inspiration/samples/enemies-min.json`) and our game data does not, so their flags switch nothing. A
scenario whose enemy has any of these three fields in that list is not oracle-safe in either profile. The harness
(11.2) decides this from that list, because no code path of ours can record these rows in the trace.

### 11.2 Oracle harness

The inspiration runs offline in headless Chromium (`I:oracle`). Procedure:

1. Export the scenario to an inspiration link (architecture); refuse scenarios that the link cannot express.
2. Options that the link does not carry (EC-08-24: queue length = t_win, combine-attack groups, heavy start counter,
   light-combo option, stance combo, party size) are set after the page has loaded, through the page's own controls
   with DOM input events, and every value is read back from the page before the run; a scenario whose options cannot
   be set and read back is refused. Until the harness implements a control, scenarios keep that option at the page's
   default (t_win = 20 s, no combined groups, default stance and combo options, party size 1).
3. Weapon data: the harness serves `getWeapon.php` from `research/external/inspiration/samples/` (`I:oracle`). A weapon
   that is not cached is fetched once from the live site by a manually run script (one request at a time, a few
   seconds apart), stored with the fetch date next to the samples (gitignored, never committed) and used only as the
   inspiration's input in oracle runs, never as engine data (CLAUDE.md: the bundle is a test oracle, not a data source).
4. For r = 0 .. R − 1 (R ≥ 200), load the page with `Math.random` replaced before any page script runs by
   mulberry32 seeded with r: `a = (a + 0x6D2B79F5) | 0; t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^
   (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296` (Decision: fixed generator so recordings
   are reproducible).
5. Read per attack and panel: "Random queue dps", the three "avg per bullet" values, "median per bullet (total)", TTK;
   and the weapon and enemy panels. Record the bundle hash, the weapon file's fetch date and the run date.

### 11.3 Comparison classes and tolerances

```text
E-8.25 Oracle comparisons (compat profile unless stated)
  OC1 deterministic panels; the inspiration field and our counterpart:
     per-type damage and Total of the attack panel (`typeDamageVal`, JS L9470-9486: the I:stat §6 value dmg[type]
        after base mods, CO at the static count of D-056 and physical mods, times the cyte factor; before faction,
        quantization and crit; toFixed(1), Total toFixed(2)) ↔ our compat r_t·Y (E-2, E-11) with n from T-05
        weapon_types, before quantization, (1 + F) and G
     CC, CDM (display value, I:stat §9.1), SC, MS, fire rate or attack speed (setAdditionalMods, JS L8843-9094) ↔ our
        E-5, E-4, E-8, E-10 and modded FR or AS at the fresh state with conditions per T-02 (8.10)
     enemy pools, armor, DR (enemy panel) ↔ 05 scaled values
     match: ours rounded half away from zero to the number of decimals of the displayed string; pass iff equal to
        the displayed value or one unit of its last decimal away (the page rounds binary values with toFixed)
  OC2 statistical: X = inspiration per-run values (R runs), Y = our compat MC per-run values (n_runs ≥ 1000, seed 0),
     each Y truncated or rounded the way the page displays it (parseInt for "Random queue dps", round for the
     per-bullet values, toFixed(3) for TTK); medians m_X, m_Y with distribution-free CI99 [X_(l), X_(u)],
     [Y_(l), Y_(u)] (E-8.19); widening w_X = max(0.01·m_X, q), w_Y = max(0.01·m_Y, q), q = the display quantum
     (1 for the DPS and per-bullet values, 0.001 s for TTK);
     pass iff [X_(l) − w_X, X_(u) + w_X] ∩ [Y_(l) − w_Y, Y_(u) + w_Y] ≠ ∅
     quantities: queue_dps_parity, avg per bullet (total), median per bullet (total), TTK median
     TTK with runs not killed (+∞): both medians +∞: pass; exactly one +∞: fail; otherwise the rule above, an interval
        end at +∞ stays +∞ (the widening uses the finite median)
  OC3 game profile: OC2 with our game-profile MC, only on scenarios that touch no register row
  validity: OC1, OC2 only when no touched row has Toggle "—"; OC3 only when no row is touched; none of OC1 to OC3 when
     the scenario's enemy has `elemRes`, `innateDR` or `immun.status` data in the inspiration's enemy list (the inert
     rows D-501, D-502, D-510 of 11.1)
```

The 1 % widening absorbs float noise in the comparison of statistics; the display quantum covers the page's integer
display of small values (an average of 3.4 shown as 3). Neither is a modelling tolerance: compat reproduces the
mechanics.

### 11.4 Touched rows and oracle-safe scenarios

A register row is **touched** by a scenario when the scenario contains the row's trigger feature: the code path that
implements the row's Decision runs at least once on an input that the row's two behaviours can treat differently.
Detection is by feature presence, not by comparing the two behaviours' values: every code path that implements a
register row records the row ID in the trace when it runs (conservative: a run whose two values happen to agree still
touches the row). Predicates for the overview rows whose feature is not a single named mechanic:

| Row | Touched when |
|---|---|
| D-001, D-002 | an attack has ≥ 2 damage types after combination; D-002 also when a multiplier the inspiration puts inside its rounding (`I:stat` §7: Eclipse, `multiple`, frozen, Broadhead, Mecha, Madurai, Cyte, CO, Sharpshot) is ≠ 1 |
| D-003 | some instance can crit (CC > 0) |
| D-017 | a crit, status or multishot chance that is not a whole percent |
| D-018 | frac(CC) ∈ (0.99, 1) for some instance |
| D-020, D-024 | an instance can roll a proc and has ≥ 2 proc types with nonzero weight |
| D-030, D-031, D-036 | a proc is applied (D-031: a DoT tick lands; D-036: a status whose modded duration is not a whole number of seconds) |
| D-053 | a proc on an enemy with a per-enemy status cap |
| D-081 | t_win·EFR < 1, or a reload shorter than 1/EFR inside the window (`I:agg` §2.2, Q3) |
| D-084 | a first- or last-shot effect is equipped (Primed Chamber, Charged Chamber, Synth Charge) |
| D-085 | distance (T-27) > 0 |
| D-086, D-087 | a landed-damage metric (`dps_window`, `dps_series`) is compared with the inspiration; the parity outputs of E-8.22 use the inspiration's accounting and statistic in both profiles |
| D-088 | never (the harness reads seeded single runs, 11.2) |
| D-089, D-802, D-803 | a TTK is compared (D-802: the Armor row needs A0 > 0 to differ; D-803: a DoT tick or Heat pulse exists) |
| D-804 | a TTK is compared and either program kills after t_win or not at all |
| D-801 | a per-bullet output is compared and a flat-per-status (Cascadia Empowered), Xata's Whisper, Toxic Lash, napalm, Reconifex or Debilitate source is present |
| D-805 | Toxic Lash on a target with shields and an attack with Toxin |
| D-090 | T-22 on |
| D-091 | Debilitate or Toxic Lash present |
| D-810 | the unit is a child attack |
| D-419, D-423 (`04`) | Pain Points or Hata-Satya equipped (the inspiration applies a different stat, `crit_chance_weakp: 6` and `crit_chance: 5` under `WITH_COND`, `JS L96`, `L674`) |
| D-420, D-421 (`04`) | Photon Overcharge or Dizzying Rounds equipped and T-02 = `none` (the inspiration drops their unconditional line with conditions off) |
| D-422 (`04`) | Dreadful Killshot, Sentient Surge, Critical Mutation or Primed Deadly Efficiency equipped and T-02 ≠ `all_max` (the inspiration applies the capped value in every mode) |
| D-424 (`04`) | Gotva Prime equipped and one of its instances applies a status (the inspiration sets the crit chance of the triggering hit, the game that of the next hit, `min.pretty.js@7bb6` L10592, L10681-10685) |
| every other row | the mechanic named in its Topic and Inspiration columns is present (e.g. D-007: Phoenix Talons on; D-047: an enemy with unique DR; D-075: a bow) |

Rows of the topic documents (`D-n01` ...) follow the same rule; each owner names the trigger in its row. Static guide
(fallback) for choosing oracle-safe scenarios in the game profile (each item avoids the rows named):

| Requirement | Rows avoided |
|---|---|
| status chance 0 and no forced, impact-triggered or extra-hit procs | D-015, D-016, D-020, D-021, D-024 to D-037, D-053, D-054, D-069, D-070, D-073, D-091 |
| crit chance 0 (D-003 touches every crit) | D-003, D-013, D-014, D-017, D-018, D-023, D-067 |
| composition exact on both grids (one damage type, or ratios that are multiples of 1/16) | D-001, D-002 |
| integer multishot | D-017 |
| AUTO hitscan attack, not bow, charge, burst, beam, spool or battery; `t_win·EFR` not an integer while the magazine lasts the window (`I:agg` Q18) | D-075 to D-083 |
| fire rate ≥ 1/t_win and reload ≥ 1/EFR (`I:agg` Q3) | D-081 |
| no first- or last-shot effect (Primed Chamber, Charged Chamber, Synth Charge) | D-084 |
| distance 0 (T-27) | D-085 |
| enemy at its base level, neutral faction, Steel Path off, no armor, no shield, no overguard, no unique DR | D-042 to D-052, D-055 |
| no progenitor element, Incarnon flat, Phoenix Talons, Violet shard, conversion or faction mods, riven weak-point stats | D-004 to D-012 |
| no buffs, no conditional mods, T-22 off, no child attack | D-022, D-056 to D-068, D-090, D-810 |
| no Pain Points, no Hata-Satya and no Gotva Prime; Photon Overcharge and Dizzying Rounds only with T-02 ≠ `none`; Dreadful Killshot, Sentient Surge, Critical Mutation and Primed Deadly Efficiency only with T-02 = `all_max` (all six rows have Toggle "—", so they are unsafe in both profiles) | D-419 to D-424 |
| per-bullet outputs only without flat-per-status sources (Cascadia Empowered) and the other D-801 sources | D-801 |
| TTK compared only when both programs kill within t_win | D-804 |
| only `queue_dps_parity` and the per-bullet outputs compared, never `dps_window` | D-086, D-087 |
| an enemy without `elemRes`, `innateDR` or `immun.status` data in the inspiration's enemy list (the three rows are inert, 11.1, so they are unsafe in both profiles) | D-501, D-502, D-510 |

The trace, not this table, decides validity. The exception is the inert rows D-501, D-502 and D-510 (11.1), which the
harness decides from the inspiration's enemy list.

---

## 12. EV versus MC: tolerance and gap classes

```text
E-8.24 Consistency test (overview 4.4) on dps_window per view, MC with n_runs ≥ 1000
  pass iff |dps_window − x̄| ≤ 2.5758293035489004·SE + 0.02·|x̄|
```

Golden scenarios are TV-08-03, TV-08-05, TV-08-06 and TV-08-20 of section 17 plus every scenario in `research/test-cases/`
with an EV and an MC expectation. They MUST pass E-8.24 unless they belong to a listed gap class, in which case the
expected sign and size of the gap are part of the test. Gap classes (the EV approximations of 5.1; G-20 to G-24 are
approximations of the EV implementation that the manager accepted on 2026-12-02, CONTRACTS.md T15a requests R-T15a-7
and R-T15a-12, ruling 5 of "Rulings on T15a and T16"; T40 measures them, and G-20's Tau group is expanded in the seed
only if T40 measures a deviation; G-25 is the binary form of `01` E-1.14 under the same ruling, R-T15a-6, and `01`
OQ-121 holds its alternative):

| Class | Cause | Direction and size |
|---|---|---|
| G-1 | Shape of the positive part of the live count (A-3: exact presence and mean, zero-truncated Poisson shape; overview 4.2 as adopted from OQ-801) | only where the cap binds or a function is nonlinear in the count: −0.02 % in the steady check of TV-08-20 (Puncture at cap 5), −0.05 % (armor) and −0.02 % (health) in its window; −4.5 % on E[min(n, 4)] in TV-08-29(a) (5 Bernoulli events, cap 4); about 0 where the cap does not bind (TV-08-05: −0.0003 %, TV-08-06(a): 0). Before the adoption, a plain Poisson count gave −2.32 % in TV-08-05 and −0.73 % in TV-08-06(a) |
| G-2 | Multinomial type correlation within a pellet; crit-triggered procs (A-2) | not yet measured; expected small (UNVERIFIED) |
| G-3 | Frozen thaw and discarded Cold procs (A-8) | EV high on Frozen-dependent bonuses (Melee Careen, cold_cd 1.0) |
| G-4 | Blast detonation timing and clearing (A-9) | window edge only; presence of BLA overstated near detonation |
| G-5 | Minimum of 1 and attenuation at conditional expectations (A-7) | only when per-type damage is near 1 or on attenuated bosses |
| G-6 | Conditional stacks independent of statuses; Poisson triggers; firings of a count_within trigger that share earlier units taken as independent; `on_status(s)` successes of different units in one proc event (the pellet, instance, extra-hit and child units of one shot; a shot unit and the units of its extra hits and zero-delay child instances), which share the event's single Encumber proc (`02` E-2.17), taken as independent (A-6, E-8.15, `04` E-4.9); a derived instance or unit (extra hit, Melee Duplicate copy; a child instance of a parent projectile that may not exist) and its parent, whose existence (a copy's needs a parent tier-1 crit) and, for an extra hit other than Xata's Whisper's, crit tier are tied (A-6), taken as independent (E-8.2, E-8.10, E-8.15) | `simulated` T-02 only, except the presence and sibling terms of the derived-instance part (E-8.2, E-8.10), which apply in every mode. The Encumber part applies only with Secondary Encumber: the shared proc makes those successes negatively correlated, so EV is low on P(≥ 1 success) among them, and so on single-stack presence and capped stack means. For two single-instance units i before j alone in their event, with rolled and forced procs only (π = π_any of `02` E-2.17, ρ = P(own proc of s), d_s = 1), the exact P(≥ 1) exceeds EV's by c_enc·(π_j − ρ_j)·(c_enc/13)·[ρ_i·(1 − π_i) + (π_i − ρ_i)·(1 − c_enc·π_i)/13]: 2.6e-4 at c_enc = 0.24 with π = 1 and ρ = 0 for both (0.0324923 against 0.0322333), at most c_enc²/52 = 1.1e-3 (π_i = ρ_i = 0.5, π_j = 1, ρ_j = 0: the earlier unit's own procs of s make it take the Encumber proc more often); python3, checked against an enumeration of both instances' outcomes. The derived-instance part applies only with a parent that may not exist (a fractional pellet; T-41 f_a < 1 for extra hits, copies and headshot-only children), with a crit-type trigger and extra hits other than Xata's Whisper's, or with a Melee Duplicate copy under a crit-type trigger. The tie correlates them positively, so EV is high on P(≥ 1) among them, on presence and on the sibling terms of later instances; on the tied instance's own sibling terms (E-8.10), whose parent exists whenever it does, EV is low. (A copy under on_plain_hit or on_big_crit, which its parent's success excludes, would correlate negatively, EV low; no `04` §5 effect with either trigger applies to melee.) Take two units that can succeed only when one shared event of probability w occurs (the parent exists; the parent crits), with success probabilities a and b given it, independent of each other. EV's P(≥ 1) = 1 − (1 − w·a)(1 − w·b) exceeds the exact w·(1 − (1 − a)(1 − b)) by w(1 − w)·a·b: 0.25 at w = 0.5, a = b = 1; 0.1701 for a Toxic Lash extra hit under on_crit with chance 0.9 at CC 0.3 (0.4671 against 0.297). A rank-5 Melee Duplicate copy under on_crit with chance 0.6, CC 0.5 on parent and copy, instance units: 0.405 against 0.36 per parent strike (a simulation of 10^6 strikes: 0.3598). Presence: at f_a = 0.5, one pellet with A_TOX = 0.2 and its Toxic Lash extra hit, E-8.2 gives π_TOX = 0.55 against 0.5, and the extra hit's own sibling term a_TOX = 0.1 against 0.2 (E-8.10); python3, exact fractions |
| G-7 | Capped Heat pool (E-8.8) | status-capped targets with Heat |
| G-8 | Mixed Heat durations in one unit (5.4) | Nightwatch Napalm with other Heat sources |
| G-9 | Knockdown and Lifted exclusivity (5.3) | CO count only |
| G-10 | EV TTK is an expectation path without shield gate (7.2) | no tolerance; TTK is compared only as MC median vs oracle |
| G-11 | Melee combo count on the expected path: EV uses M(c̄) and M_b(c̄) of the mean count, MC the live count (`07` 6.9, mechanic ids `combo_acc`, `combo_rc`) | melee with random combo gains only; size not yet measured (UNVERIFIED) |
| G-12 | Heat pulses: the CO term of each pooled proc's seed and the pulse-time enemy factor read the same statuses (Viral, Corrosive) at two times and are multiplied as expectations (A-11) | EV low; −0.07 % (b_co = 0.8) and −0.10 % (b_co = 1.6) measured by simulation (2 shots/s, η_HEA 0.3, η_VIR 0.5 per shot, D = 6, t_win = 20, Adding CO counting Viral and Heat, Y0 = 265, G_F = 1; 200,000 coupled and decoupled runs, SE 0.007 % and 0.011 %) |
| G-13 | (Retired 2026-11-24.) The time-average steady count λ_s·D_s against the arrival count; overview 4.2 adopted the arrival rule (OQ-806), so steady mode no longer has this gap (A-10, TV-08-17) | – |
| G-14 | One status with procs of different durations in one unit on a capped target (A-4: a status-duration effect whose value changes during the window; a source-specific base duration such as Nightwatch Napalm's 3 s Heat procs; Toxic Lash is no longer a case, overview D-037) | capped targets only; direction and size not yet measured (UNVERIFIED) |
| G-15 | Xata's Whisper detonation extra hits are not produced in EV (A-9; `04` E-4.13a) | EV low by their damage; Xata's Whisper with Blast procs only |
| G-16 | The flat armor strip s_flat (E-8.9 step 5) enters at its expectation where it is random (Melee Duplicate copies, Metal Auger ticks with existence probabilities) | EV low (1 − DR is convex in A_eff, which is linear in s_flat); small |
| G-17 | Class (c)/(u) on/off effects: EV keeps the state of the inducing instance for every tick of its DoT (perfect correlation, `04` 4.3), MC switches at the process boundaries (A-12) | EV high on products such as the Mecha Empowered and Vauban second dip when the on-time is short against the DoT duration (most of all the 1 s unit cycle of a user uptime, E-8.18); size not yet measured |
| G-18 | Ragdoll mixture (A-13): RAG at an event independent of its status groups and of other events' RAG | only when 0 < ρ_RAG < 1 (random Ragdoll entries: forced Ragdoll on a fractional pellet, Lifted procs on a Lifted target); Impact presence and the CO count; size not yet measured (UNVERIFIED) |
| G-19 | DoT detonation is not produced in EV (A-14; `03` §9.7, E-3.14, E-3.15) | attacks with `dot_detonate` only (Harmony heavy attacks). EV low on window metrics by the detonated ticks and pulses scheduled after t_win (MC lands them at τ) and, on status-capped targets, by detonated ticks that a later replacement cancels in EV. EV high after each detonation on n (CO terms), the presence of the detonated statuses and the Heat strip of an own episode (MC removes them, ends the episode and ramps the strip down, `03` E-3.14), and by the pulses a detonated own pool deals in EV after its t_exp at τ when later joins extend the episode (MC: a new episode of the later procs only). Under T-43 external Heat EV high by every pulse a detonated own Heat proc would deal after τ + D_det (`03` E-3.15; TV-03-41: 1010.0 in EV against 404.0 in MC for one proc). The detonated ticks read the enemy side at τ in MC and at their own times in EV. Size otherwise not yet measured (UNVERIFIED) |
| G-20 | CO seed and the Tau-dependent proc count (R-T15a-7): a DoT registration of an instance's own procs (the E-8.11 tick seed, the Heat value v_e of E-8.2, the Blast host hit) takes E[S_ι·c·N_s] = E[S_ι·c]·E[N_s] over the TAU group, so the TAU indicator of the CO count in S_ι (E-8.9 step 2) and n_TAU in the status chance of N_s (`02` E-2.11) are not expanded jointly as E-8.11 asks (TAU is a group of E-8.9 step 1); the Puncture and Cold pairs are expanded (E[S_ι·c]). Expanding the Tau group in the seed multiplies its cost by the size of the Tau support | EV low by β·b_co·E[c]·(1 − a_TAU,ι)·Cov(1{n_TAU ≥ 1}, N_s) times the seed's other factors (without the n_max cap of step 4a); for rolled procs Cov = 0.1·N_s,0·E[n_TAU]·P(n_TAU = 0), N_s,0 the rolled procs of s at n_TAU = 0 (forced procs ignore Tau, `03` §4.1 TAU row). Zero without a CO term in the seed (β·b_co = 0: behaviour `none`, `co_dot_mode = exclude`, T-05 other than `expected`), without a random Tau presence (P(n_TAU = 0) = 0 or 1: no Tau, external or certain Tau stacks) and under a status-chance set-override; Tau builds with CO. Example (python3, Tau cap 10, E-8.3 shape): multiplying with ρ_co = 1 (β = Y0·G_F), b_co = 0.8, E[n] = 3, P(n_TAU = 0) = 0.5, E[n_TAU] = 0.8: −0.86 % of E[S_ι·c·N_s] |
| G-21 | Schedule from the resolution without its state-dependent terms (R-T15a-12 (a)): the steady period (T_per, EFR, ρ) and the schedule-driven means of E-8.13 come from the attack's resolution without its conditional terms on timing and schedule stats (fire rate, charge, magazine, reload, ammo, projectile speed, radius, sniper-combo duration, the `07` timing, combo, Tennokai and Volatile stats); the `06` §5.9 own-event buffs are not such terms (the schedule applies them). A stack-dependent fire rate would make T_per part of the E-8.13 fixed point | none against MC: MC builds its schedule and reads its melee chances from the same resolution, and the window walk (E-8.12) uses that schedule, so neither E-8.24 nor the steady check below sees it. Against the game: a build whose timing or schedule stat carries a condition that `04` §4.3 does not turn into a constant or a schedule event keeps the unconditional value; no vector |
| G-22 | Per-instance variables of a conditional term at the shot's first pellet (R-T15a-12 (c)): on the quantities other than A, F, C, CC and CD, the rows the resolution forms itself and the timing and schedule stats (§5.10: multipliers, multishot, status chance, status damage and duration, vulnerabilities, strips, forced procs), EV applies a conditional term by resolving the attack once per shot with the term's variables at pellet 0 (the shot's first direct instance) for every instance of the shot (steady mode; the window walk resolves each shot the same way, CONTRACTS.md T15a); MC resolves each instance with its own variables | EV low by a positive `extra_only` term (domain-model.md §11.1 `Scope`, pellet; `02` §4.1 "Multishot-generated pellets", EC-02-10: the pellets j ≥ 1) on such a quantity: its indicator is 0 at pellet 0, so EV applies it to no instance, MC to the pellets j ≥ 1 (EV high for a negative term); either sign for the other variables that differ between a shot's instances (instance kind, pellet index). No curated item has such a term yet (2026-12-02); no vector |
| G-23 | Hit-outcome gates and distinct predicates at their probability (R-T15a-12 (d)): on the quantities of G-22, a term gated by the instance's own hit outcome (crit tier and proc filter, domain-model.md §11.1 `OutcomeFilter`) enters every instance of the shot with the weight P(k in the filter)·P(proc outcome) of the shot's first instance (in steady mode from the previous fixed-point iteration), and a predicate on the distinct count n (E-8.9 step 4a) with its probability at the shot's start (no sibling procs, E-8.10); on A, F, C, CC and CD EV forms each exactly in the direct damage (step 4a; engine.md §7.1); MC applies each term per instance with that instance's outcome and count | sign set by the filter (for a positive term): a crit-gated term low (the gated tiers carry the larger crit factor), a non-crit-gated one high; a "while n < k" term high and a "while n ≥ k" term low against the factors that rise with the statuses (Viral, Magnetic, Corrosive, the Puncture crit chance); either sign on later instances whose outcome probabilities differ from the first's (radial instances, extra hits). Builds with gated or count-predicated terms on these quantities; size not yet measured (UNVERIFIED) |
| G-24 | Step-4a predicate in the step-6 enumeration (R-T15a-12 (e)): where E-8.9 step 6 enumerates crit tiers × ARM (× VIR or MAG) states (the minimum of 1 can bind, or attenuation), a term with a predicate on n (Spiteful Defilement) is weighted by the predicate's probability from the instance's distinct law (E-8.10, siblings included), independent of the enumerated states, with Y at its expectation: the predicate is one of step 6's "other factors" (A-7), and step 4a's joint enumeration is not formed there | only where G-5 applies (per-type damage near 1, attenuated targets) and the build has such a predicate; sign set by the predicate as in G-23; size not yet measured (UNVERIFIED) |
| G-25 | Binary form of a multi-stack class (b) member of the composition (`01` E-1.14 `binary`, §4.16; R-T15a-6): a class (b) member of ST-2/ST-3 with stack cap m_e > 1 enters EV as one binary state, on at its full count m_e with probability E[k_e]/m_e (E[k_e] of E-8.15 at τ or E-8.15b) and off otherwise, its other buckets from the same state; MC uses the live count | EV keeps E[v·k_e] but understates a combining primary's position probability (E[k_e]/m_e ≤ P(k_e ≥ 1); `01` §4.16: 0.325554 against 0.632121 at m_e = 3, g = 1, independent timers, λD = 1) and overstates the spread of the member's value; `simulated` T-02 only; no class (b) row of `04` §5 with more than one stack enters ST-2 (`01` §4.16); size not yet measured (UNVERIFIED) |
| G-26 | Flensing Spikes Puncture at two times (A-5; `05` E-5.10 s_pun > 0): the ARM factor of a DoT tick (TOX, ELE, GAS; Slash ignores armor) or a Blast host hit reads the Puncture count at its landing time u (E-8.9 step 5), while the seed's crit factor (Puncture crit chance, E-8.9 step 3) and Puncture CO indicator read PUN at t_e; EV takes the two as independent (E-8.11), while the counts at t_e and u share the Puncture procs live at both times. Heat pulses are already in A-11 and G-12 | EV low: both factors rise with the Puncture count (a larger crit factor at t_e, less armor at u), so they are positively correlated; zero without Flensing Spikes, on targets without armor or with `armor_strip_immune = all`, and when the Puncture count is certain at both times (at its cap throughout, or external stacks only); size not yet measured (UNVERIFIED) |
| G-27 | Primary Debilitate count at two times (A-5; `02` E-2.17b): a Debilitate proc of TOX or ELE exists only while the combined type c it comes from has n_c ≥ 10 at t_e, and its ticks read c again at u (Viral on health, Corrosive in ARM, Magnetic on shields and overguard); EV takes P(n_c ≥ 10) at t_e (inside η^deb) as independent of those tick-time factors (E-8.11). Heat pulses are already in A-11 and G-12 | EV low: a count at its threshold at t_e makes a high count at u likelier, and every one of these factors rises with the count; zero without Debilitate, when c's tick-time factor is constant (no armor or `armor_strip_immune = all` for COR, no shield or overguard damage for MAG) and when n_c is certain at both times (at 10 throughout, or 10 external stacks under T-43); size not yet measured (UNVERIFIED) |

The steady metrics (`dps_burst`, `dps_sustained`) have no MC counterpart and are not tested by E-8.24; `dps_burst` is
checked against the average of a long uninterrupted MC run over a whole number of steady periods after every stack
duration has filled, with the expected gap of G-1 (TV-08-17, TV-08-20). A window that is not a whole number of periods
adds a phase error of its own (TV-08-20: 307 shots in (20, 40] against the expected 306.56, +0.14 %).

---

## 13. Worked example

Steady state of the overview's example (00 §3.8: Braton Prime with Serration, Split Chamber, Point Strike, Vital Sense,
Infected Clip, Stormbringer, Primed Bane of Grineer, Speed Trigger; Lancer level 100, Steel Path, body hits; checked with
python3, numpy float32 for Q):

1. Pellets per second 1.9 × 15.328 = 29.1232; proc rates (00 §3.8 step 8) IMP 0.168267, PUN 0.925471, SLA 1.598540,
   COR 4.879754 /s. Per shot (one proc event: pellet 0, and pellet 1 with w = 0.9; SC 0.26 < 1, so each pellet
   delivers at most one proc; no forced procs, so nothing is certain): η_PUN = 0.060378, η_COR = 0.318356; exact
   presence (E-8.2) π_PUN = 1 − (1 − 0.26·w_PUN)(1 − 0.9·0.26·w_PUN) = 0.059469, π_COR = 0.293088.
   Arrival windows (E-8.13, A-10): a shot sees K = 153 earlier shots within Puncture's 10 s (153/15.328 = 9.982 s)
   and 122 within Corrosive's 8 s: μ_PUN = 9.237800, Z_PUN = (1 − 0.059469)^153 = 8.4351e-5 (a Poisson count would
   put e^{−9.2378} = 9.7291e-5); μ_COR = 38.839378 (the time averages λ·D, 9.254706 and 39.038032, are not used).
2. PUN (cap 5): λ° = 9.237680 (E-8.3), E[min(N, 5)] = 4.928436, P(n = 5) = 0.952557 → E[CC] = 0.30 + 0.05 × 4.928436 =
   0.546422; E[c] = 1 + 0.546422 × 3.401075 = 2.858421 (CC < 1, linear, E-8.9 step 3).
3. COR (cap 10): P(n = 10) = 0.99999999; E[1 − DR] = 0.714868 (A_eff = 271 in every state with weight).
4. Direct per pellet (armor view): Σ_t W_t·φ_t = 539.109375 (IMP 8.985156 × 1.5, PUN 49.418359, SLA 85.358984,
   COR 260.569531 × 1.5; non-crit, before armor) × 0.714868 × 2.858421 = 1101.613521; × 29.1232 = 32,082.511.
   Health view: 539.109375 × 2.858421 = 1541.001733 per pellet; × 29.1232 = 44,878.902.
5. Slash DoT (Cinematic, no armor, no cap): per proc six ticks of (143.7625·E[c] + 1) × 0.35 × 1.55 (overview E-13:
   the crit factor is inside the seed, the "+1" is not scaled by it; E-8.11), so λ_SLA × 6 × (143.7625 × 2.858421 +
   1) × 0.5425 = 1.598540 × 6 × 223.474084 = **2,143.394** (Little's law, 5.7). The earlier tick form, with the "+1"
   scaled by c_k, gave 2,153.158 at the time-average E[c] 2.858547; the new form at that E[c] gives 2,143.488.
6. `dps_burst[armor]` = 32,082.511 + 2,143.394 = **34,225.905**; health view 44,878.902 + 2,143.394 = **47,022.295**.
   The overview's crude state-B figure (34,371.60) takes the caps as certain; the expectation lowers E[c] from
   2.870591 to 2.858421.
7. Sustained (ρ = 0.694733): λ scales by ρ and the arrival windows are thinned by ρ (E-8.13): PUN μ = 6.417801,
   Z = (1 − 0.694733 × 0.059469)^153 = 0.001572 → E[min] 4.590085, E[c] 2.800884; COR μ = 26.982983, P(n = 10) =
   0.99994, E[1 − DR] 0.714865: `dps_sustained[armor]` = 21,840.014 + 1,459.184 = **23,299.198**; health
   30,551.232 + 1,459.184 = **32,010.416**.
8. `dmg_per_shot[armor]` = 34,225.905/15.328 = 2,232.901; `dmg_per_mag` = × 75 = 167,467.57.

---

## 14. Edge cases

"→ nn" marks an item owned by document nn and listed here only because the research put it near this topic.

| ID | Rule | Source | Where |
|---|---|---|---|
| EC-08-01 | A shot exactly at t_win counts (closed window); the inspiration includes it in its loop branch but excludes it in the no-reload branch (`floor(T·Ca)`) | `I:agg` Q18, `JS L12311-12321`, `L12353` | E-8.1a; D-081 (→ 06); oracle-safe rule 11.4 |
| EC-08-02 | A projectile fired before t_win that lands after it does not count; its procs do not exist in the view pass | `06` 6.3, 8.5 | E-8.1a, 6.3 |
| EC-08-03 | A DoT tick, Heat pulse or Blast hit landing exactly at t_win counts; later ones are pending | overview 4.1 | E-8.1a, 4.6 |
| EC-08-04 | No instance lands in the window (for example charge time > t_win): every window metric is 0; parity buckets all 0, median 0. The inspiration also returns 0 for fire rates below 1/t_win because its loop bound `Pa = floor(t_win·rate)` is 0 although a shot at t = 0 exists; ours keeps that shot | `I:agg` §2.2, Q3; `JS L12299-12321` | E-8.12, E-8.22; D-081 (→ 06) |
| EC-08-05 | Every DoT is credited in full at its hit in the inspiration, also past the window | `I:agg` §6, `I:queue` QM24, `JS L10982-10986` | 4.6; D-086 |
| EC-08-06 | Napalm (Kuva Ogris "Rocket Explosion") is the only inspiration DoT truncated at the window, by hit index time | `I:agg` Q8, `JS L10772-10774` | compat D-086 (11.1); blaze → 06, 03 |
| EC-08-07 | The inspiration spreads per-hit totals over 1-s buckets by hit index, ignoring timestamps (reload gaps and bursts vanish) and shows the median | `I:agg` §7.2-7.3, Q15; `I:feat` quirk 4 | E-8.22; D-087 |
| EC-08-08 | "Average over cycles" runs for 5 s wall clock (CPU-dependent sample count); its "Avg" tip is a median; per-bullet direct/status values keep the last run | `I:agg` §9, Q17; `I:enemy` quirk 21; `I:feat` quirk 3 | 8.8; D-088 |
| EC-08-09 | `getStatusDamageValue` multiplies one tick by `curr_duration \|\| 1` and by the count of that status in the hit; Gas is credited once per hit as `gasStacks × tick` | `JS L12197-12216`; `I:status` Q22 | D-801, D-035 (→ 03) |
| EC-08-10 | Per-bullet averages exclude napalm, Reconifex heat and Debilitate that `totalDmg` includes; Xata gets the unique-DR factor twice in `totalDmg` | `I:agg` Q10, `JS L12217-12232`, `L11998-12010` | D-801 |
| EC-08-11 | "bullet" means one hit entry: pellet, merged beam tick or melee hit, not a trigger pull | `I:agg` §7.4 | 8.8 parent hit |
| EC-08-12 | All attacks of a weapon are simulated and reported separately; nothing sums them; TTK is per attack | `I:agg` §7.5; `I:enemy` quirk 19; `I:feat` §2 | CD-12, section 9 |
| EC-08-13 | Combined timelines pair attacks by hit index and every combined proc lasts to the window end (no `time` field) | `I:agg` §8, Q4; `JS L12540-12549` | section 9; D-090 |
| EC-08-14 | Index-mode status extension (Debilitate, Toxic Lash) uses `round(N/T)` hits per second; below 0.5 hits/s the procs never reach the timeline | `I:agg` §5, Q9; `JS L10295-10310`, `L10349` | time-based only; D-091 |
| EC-08-15 | Health panel = damage with 100 % armor stripped, not damage to an unarmored enemy; its TTK ignores armor; Health, Shield and Overguard rows share one TTK | `I:feat` §12 and quirk 17; `I:agg` §7.4; `JS L12694-12715` | E-8.1b; D-802 |
| EC-08-16 | With shields and a Toxin attack the inspiration's health and armor maps hold only Toxin; its armor TTK keeps that map after the shield breaks | `I:enemy` quirk 14; `I:queue` QM16 | D-504 (→ 05); D-052 (→ 05, absorbs the former D-806) |
| EC-08-17 | Inspiration TTK: hits win ties against ticks, Heat pulses before other ticks; base durations; Blast never; Toxic Lash 8 ticks; Gas instances beyond 10 skipped; no extrapolation | `I:enemy` §9.2, quirks 16, 17; `JS L13593-13804` | D-089, D-803, D-804 |
| EC-08-18 | Inspiration TTK applies the Toxic Lash direct hit and every Toxic Lash tick to health twice (shield record, which carries the ×3 shield factor, and health record), in the shield phase and in the health phase, on shielded targets with Toxin attacks | `I:enemy` quirk 18; `JS L13735-13741`, `L13757-13759`, `L13787-13793`; `I:queue` §6.2 | D-805 |
| EC-08-19 | Target-side terms of DoT ticks frozen at the inducing hit in DPS and TTK | `I:enemy` quirk 20; `I:queue` §4 | D-031 (→ 03), D-089 |
| EC-08-20 | TTK window = DPS window; "not killed" instead of a time; the optimizer extrapolates EHP/DPS with EHP excluding armor | `I:enemy` §7, open question 9; `JS L16019-16051` | 7.2 extrapolation; D-804, D-807 |
| EC-08-21 | The optimizer's `hit_fresh` adds the status sum on top of `totalDmg` (DoT counted twice); `hit_fresh` has no UI radio | `I:agg` Q10; `I:opt` Q14; `JS L15726-15754` | section 10; D-808 |
| EC-08-22 | The optimizer's fast estimate uses `a/101` chances, one accumulator per percent shared by all mechanics, and a golden-ratio `Math.random` | `I:opt` §4.3, Q1-Q3 | not reproduced; EV + Philox (D-809) |
| EC-08-23 | The optimizer's search window (`round(100/speed)` clamped 5-20 s) differs from the honest-choice window (the user's t_win); the global window may stay changed after a run | `I:opt` §2, Q10; `I:feat` quirk 14 | section 10: one t_win |
| EC-08-24 | Queue length, combine-attack groups, heavy start counter, light-combo option, stance combo and party size are not in the inspiration's build link | `I:feat` §15, quirk 13 | all are scenario fields (4.1) |
| EC-08-25 | Every inspiration recalculation draws a new random queue; ours is reproducible from `seed` (default 0); a "new random queue" action increments the seed | `I:feat` §11; overview T-29 | E-8.16 |
| EC-08-26 | Fractional chances are rounded to whole percent before rolling in the inspiration | `I:agg` §11; `JS L10005`, `L10012`, `L10054`, `L10679` | D-017 (→ 02); E-8.17 exact |
| EC-08-27 | The wiki's DPS formulas assume full beam ramp and spool and ignore status damage; ours add DoT by Little's law and use 06's steady means | `W:Damage/Calculation` L444-459, L531-560 | E-8.14; ramp, spool → 06 |
| EC-08-28 | The wiki's "Normal Shot" (floor tier) and "Critical Shot" (ceil tier) are bounds, not expectations; the average shot is linear in CC | `W:Damage/Calculation` L356-392 | crit-tier distribution 8.4 |
| EC-08-29 | An infinite-ammo state has no reload only while it is active (Arcane Pistoleer: 12 s of infinite ammo, 60 % on a pistol weak-point kill, since U44.1.3); an Incarnon form has a finite charge magazine and reverts when it is empty, so ρ = 1 holds within one activation (`06` E-6.29); dps_sustained = dps_burst only for an attack whose whole schedule is in such a state | `F:addmul` (Arcane Pistoleer row, item 26); `F:weapon` §8.3, §13 | E-8.14; ρ → 06 |
| EC-08-30 | Shield gate: only the breaking hit and hits in the next 0.1 s are reduced; EV has no gate (TTK only) | `F:enemy` §4.3 engine note; `W:Shield` L341 | E-8.21; gate → 05 |
| EC-08-31 | Shields do not regenerate in either evaluator; MC flags runs where regeneration could have started | `05` 10.5; `F:enemy` §4.5 | 7.1 |
| EC-08-32 | Kill inside a shot: later pellets, its extra hits and later shots at the same time are not processed; shots to kill count the killing shot | `04` 6.2 | 6.4, E-8.20 |
| EC-08-33 | One-shot kill (TTK at the first fire time, possibly t = 0): T_EV = that time, κ ranks overkill | `I:opt` §4.5 (one-shot band) | E-8.26 |
| EC-08-34 | No damage can reach health (all immune, zero damage): not killed, T_EV = +∞ ("never") | – | E-8.21 |
| EC-08-35 | Median TTK = +∞ ("not killed") whenever qnt(0.5) involves an infinite order statistic: more than half of the runs not killed (R odd) or at least half (R even); the mean over killed runs is still reported | `JS L13269-13273`, `L14319-14345` (null → ∞) | E-8.19, E-8.20 |
| EC-08-36 | A view exists only when its layer exists; `auto` = armor if A0 > 0 else health | overview 4.5; `I:opt` §2 | E-8.1b, section 10 |
| EC-08-37 | Overguard-dependent caps (Cold 4, VIP Puncture 3) and the overguard ragdoll immunity: on for the whole window in the `overguard` view, off in the `health`, `armor` and `shield` views, live in the layered passes; an enemy with overguard has two view timelines | overview 4.1; `03` E-3.2, E-3.13, OQ-321; `05` OQ-529 | 4.5, 6.2, 6.4 |
| EC-08-38 | A Viral-immune target ignores T-06; immunity to "all" removes every proc and status term: EV skips all statuses | `03` §6.2 | E-8.4 |
| EC-08-39 | Procs nullified by SD ≤ −1 add nothing; a Blast proc then hits at once in P4b | `03` §5.1 | E-8.2 |
| EC-08-40 | Deterministic forced procs (stance, weapon traits, Toxic Lash) are certain: presence 1 and a certain part of the live count, not the Poisson 1 − e^{−1} per event (overview 4.2, adopted from OQ-801); a forced proc on an instance that exists with probability < 1 (fractional pellet, T-41, Melee Duplicate) is random | overview 4.2 | A-3, E-8.2, E-8.3 |
| EC-08-41 | Heat has no steady state: its pool keeps growing while refreshed, so steady metrics use the window mean | `F:status` §4.4; overview 4.2 | E-8.14 |
| EC-08-42 | Heat pulses read the strip of their own episode: the age of the episode is known given its ignition | `03` E-3.8 | E-8.8 |
| EC-08-43 | ELE and GAS ticks landing at the same time consolidate with one "+1"; tick 0 groups only within its shot (P4c) | `03` E-3.5, §7.1 | E-8.11 |
| EC-08-44 | A capped DoT instance that is replaced loses its remaining ticks; survival enters per tick | `03` §6.2 | E-8.11 |
| EC-08-45 | Tau raises the status chance of later procs: steady fixed point; window causal | `02` 4.9; `03` §8.4 | E-8.13, E-8.12 |
| EC-08-46 | CO count multiplies factors that read counted statuses (Viral, Corrosive, Puncture, Cold, Heat): expectation by status group, not E[C]·E[rest] | overview 4.2; `F:addmul` §1.2 | E-8.9 step 4; TV-08-09 |
| EC-08-47 | Sibling pellets add to each other's CO count but not to their debuffs | CD-04; `04` E-4.2 | E-8.10 |
| EC-08-48 | Child instance at the same time as its parent's pellets | – (no source) | 4.2; OQ-803 |
| EC-08-49 | Melee Duplicate and extra hits on the killing instance are not created | `04` 6.2, E-4.15 | 6.4 |
| EC-08-50 | Magnetic break procs exist only in layered passes; EV uses E[n_MAG] at the break | D-054; `03` E-3.10 | E-8.21 |
| EC-08-51 | Non-integer t_win (advanced range): parity outputs are not reported; the last `dps_series` bin is shorter | `JS L12787-12801` (integer buckets) | E-8.22, 8.1 |
| EC-08-52 | n_runs = 1: sd and CIs undefined (reported as none); the median is the single value; E-8.24 not evaluated | – | E-8.19 |
| EC-08-53 | Ammo to kill and ammo in window with cost 0 (infinite ammo): 0 | `I:opt` §4.2 (ammoSchedule absent for infinite) | E-8.20, section 10 |
| EC-08-54 | The optimizer's `prefer` bias, status-duration-only exclusion and regex exclusions are search rules | `I:opt` Q8, Q9, §3.3 | out of scope (`docs/architecture/`) |
| EC-08-55 | Bow double reload, charge cadence, burst delay scaling, battery recharge, beam ammo, first/last marks by index | `I:agg` Q1, Q2, Q5-Q7, Q16 | → 06 (D-075, D-076, D-080, D-082, D-083, D-084) |
| EC-08-56 | Slam forced statuses, 12× light combo default, decay-only heavy combo, uniform melee timing | `I:agg` Q11-Q14 | → 07, 04 (D-062 to D-065) |
| EC-08-57 | The inspiration's layer passes of one attack share their crit and proc rolls through a memo keyed `hitId:label:index`; ours share them by construction (one view pass, same keys in the layered passes) | `I:agg` §7.1; `I:queue` §1 (`JS L10313-10318`) | 4.5, 6.4 |
| EC-08-58 | The inspiration creates Armor and Shield rows from base values but fills them only when the scaled value is > 0; our armor view exists when A0 > 0 even if strips bring A_eff to 0 | `I:agg` §7.4 (`JS L9143-9146`) | E-8.1b |
| EC-08-59 | `dps_window` depends on the window's phase against the magazine cycle (Furis: 144 shots in 20 s = 7.2/s against the long-run 7.14/s); it reads as burst DPS when t_win is shorter than a magazine | `I:agg` §10 | 8.1; `dps_sustained` for the long-run value |
| EC-08-60 | In the layered pass Toxin bypasses shields (direct and ticks) but not overguard; health can reach 0 with shields up | `I:enemy` §9.2; `05` E-5.25 | E-8.21, 6.4; routing → 05 |
| EC-08-61 | Ragdoll state with a random entry (0 < ρ_RAG < 1): every instance of a proc event shares RAG, so the event is evaluated per branch and mixed; mixing per instance before a product over the instances is wrong (TV-08-30: 0.169416 against 0.1464 for the Impact presence of a 3-pellet shot) | `02` E-2.13a, TV-02-25; `03` E-3.13 | E-8.2, E-8.27; A-13, G-18 |
| EC-08-62 | External statuses (T-43): the type is present for the whole window (n_ext), own stacks fill the free slots only, and external Heat keeps one episode live with strip step 4; external stacks fire no on-proc trigger | overview T-43; `03` §6.3, OQ-336 | E-8.3, E-8.4, E-8.8, E-8.9 step 2 |
| EC-08-63 | Pellet hit fraction (T-41) below 1: a missed instance has no damage, procs, extra hits, duplicate or place in the CO order; nothing is certain any more | overview T-41; `06` E-6.24 | 4.1, E-8.2, E-8.17 |
| EC-08-64 | A late-window MC average over a span that is not a whole number of shot periods carries a phase error (Braton: +0.14 % over (20, 40]) | TV-08-20 | section 12 |

---

## 15. Inspiration differences

Rows of the overview register owned by `08`, then new rows. Toggle as overview 5.1.

| ID | Topic | Inspiration behaviour | Game / spec behaviour (source) | Engine (game profile) | Toggle |
|---|---|---|---|---|---|
| D-086 | DoT accounting | every proc's full DoT credited at the applying hit, never truncated (`JS L10982-10986`) | ticks land over time (`03` E-3.6) | landed for every metric; credited only for parity outputs and hit metrics (4.6); compat 11.1 | Compat |
| D-087 | DPS statistic | median of 1-s buckets filled by hit index (`JS L12787-12805`) | – (statistic choice) | `dps_window` = mean landed damage / t_win; `queue_dps_parity` kept (E-8.22) | Compat |
| D-088 | Averaging | 5 s wall-clock loop; "Avg" is a median (`JS L14273-14485`) | – | fixed n_runs; mean and median both shown and labelled (E-8.19, 8.8) | — |
| D-089 | TTK simulation | 11.1 list (`JS L13593-13804`; `I:enemy` §9.2) | `03` and `05` rules, SD honoured, Blast and Magnetic break included | one event model (E-8.18) for DPS and TTK | Compat |
| D-090 | Combine attack effects | timelines merged by hit index; merged procs never expire (`JS L12540-12549`) | – | merge by time with normal expiry (section 9) | — |
| D-091 | Index-mode extension | `round(N/T)` hits per second; 0 below 0.5 hits/s (`JS L10295-10310`, `L10349`) | – | time-based only | — |
| D-801 | Per-bullet averages | "avg per bullet" direct = `curr_dmg + xataTotal + dmgOnStatusEff + toxicLash.direct_hit`, status = Σ one-tick × `curr_duration` × count of the status in the hit (+ Toxic Lash ticks); `totalDmg` also holds napalm, Reconifex heat, Debilitate and Xata × `hc` twice, so avg total ≠ mean totalDmg (`JS L12197-12238`, `L11998-12010`; `I:agg` Q10) | – | one consistent definition (E-8.22): total = direct + credited status | Compat |
| D-802 | TTK rows | Health, Shield and Overguard rows show one TTK computed without armor; Armor row with armor; per attack (`JS L12694-12715`) | a real enemy has armor | headline TTK = pass L (armor applied); parity rows reproduce both (pass L0, L) | Compat |
| D-803 | TTK tie order | at equal times a hit is processed before DoT ticks and Heat pulses; Heat pulses before other ticks (`JS L13719-13800`) | `03` §7.1: P2 ticks and pulses before P4 shots | 4.3 | Compat |
| D-804 | TTK horizon | TTK bounded by the DPS window; "not killed" (`JS L12697-12715`; `I:enemy` open 9) | – | `t_ttk_max` (60 s) and EV extrapolation (7.2) | Compat |
| D-805 | Toxic Lash in TTK | when the attack has Toxin and the enemy has shields, the Toxic Lash direct hit and every Toxic Lash tick are applied to health twice, once from the shield record (whose values carry the ×3 shield factor `Ob`, D-039) and once from the health record, in the shield phase and in the health phase (`JS L13735-13741`, `L13757-13759`, `L13787-13793`; `I:enemy` quirk 18; `I:queue` §6.2) | one extra hit per parent with its own Toxin procs (`04` E-4.13, E-4.14) | once | — (every Toxic Lash scenario also touches D-037) |
| D-806 | (retired) | the Toxin-only `armorFull` map of the Armor-row TTK on shielded targets with Toxin attacks (`JS L11365`; `I:queue` QM16) is the second half of overview D-052 (owner `05`, Toggle —); the Toxin-only DPS panels are `05` D-504 (Compat) | – | the ID stays reserved; the behaviour is handled under D-052 (OQ-809) | — |
| D-807 | Optimizer TTK score | EHP = health + shield + overguard (no armor); not killed: −(T + EHP/DPS); one-shot: 0.001 + ln(1 + hit/EHP); sub-ms tie-break (`JS L16019-16051`; `I:opt` Q7) | – | E-8.21, E-8.26 | — |
| D-808 | Optimizer hit metrics | `hit_fresh` = Σ (totalDmg + status sum) of the earliest hits (DoT twice); `hit_infight` = rounded avg per bullet of the last run (`JS L15726-15797`) | – | section 10 (DoT once, expectations) | — |
| D-809 | Optimizer fast estimate | stratified `isProc` with `a/(c + 1)`, one accumulator per percent for all mechanics, golden-ratio `Math.random` (`JS L15688-15725`; `I:opt` Q1-Q3) | – | EV for search; Philox MC with common random numbers for confirmation | — |
| D-810 | Child attack schedule | every attack, children included, gets its own queue from its own stats; Catabolyst's reload attacks are continuous 12/s streams with the weapon's magazine (`I:agg` §2, §7.5) | children are created by their parent's hits (overview 2.3; `F:weapon` §10.1; `06` 9.2-9.3) | a child unit runs on its parent's shot times (section 9) | — |

Rows of other owners used by the procedures here: D-017 (exact chances, `02`), D-030 and D-031 (event order, tick-time
target state, `03`), D-048 and D-049 (gate, overflow, `05`), D-054 (Magnetic break, `03`), D-081 (shot-count bound and
the window boundary, `06`), D-052 and D-504 (Toxin-only maps, `05`).

---

## 16. Open questions

Overview questions these algorithms depend on, with the current decisions: OQ-011 (overflow and gate: CD-08 in E-8.21
and MC), OQ-302 (Heat pulse grid anchored at ignition: E-8.8), OQ-008 and OQ-304 (caps on DoT and the Heat pool:
E-8.11, E-8.8), OQ-028 (siblings do not share debuffs: E-8.10).

| ID | Question | Current decision | Evidence that would settle it |
|---|---|---|---|
| OQ-801 | (Closed 2026-11-24: overview 4.2 adopted the proposal.) Live count of s = certain forced procs + a random part, per-event presence exact from `02` E-2.18 | adopted: A-3, E-8.2, E-8.3 (the combination with the count is this document's Decision: exact zero, exact mean, zero-truncated Poisson shape) | the residual shape gap G-1 on the golden corpus |
| OQ-802 | (Closed 2026-11-24: overview T-22 and CD-12 adopted it.) Default T-22 on for families in the game profile | adopted: on in the game profile, off in the compat profile (4.1, section 9) | – |
| OQ-803 | Is a child instance (explosion) that lands at the same time as its parent's pellets part of the same shot (it does not see the pellets' procs) or a later instance (it sees them)? | same shot, after the pellets (4.2) | Simulacrum: hitscan weapon with a radial child (Opticor Vandal or Ferrox), impact applying a forced Viral proc on a fresh target: compare the radial number with and without the Viral source |
| OQ-804 | (Closed 2026-11-24: overview 4.1 adopted the per-view rule of `03` OQ-321.) Overguard-dependent caps in the views | adopted: `og_present` true in the `overguard` view, false in the `health`, `armor` and `shield` views, live in the layered passes; two view timelines on an enemy with overguard (4.5, `03` E-3.2) | the game rule is sourced (Cold 4 while overguard is present, `W:Damage/Cold_Damage` L27, U36); the view split stays a modelling choice; `05` OQ-529's test confirms the layered rule |
| OQ-805 | Mixed Heat durations in one pool (Nightwatch Napalm 3 s procs with 6 s procs): does each proc keep its own duration inside the episode for the expiry (`03` E-3.7 uses the pool maximum)? | EV: one D = maximum (5.4) | Ogris with Napalm and a Heat mod: time the Heat icon after the last weapon Heat proc |
| OQ-806 | (Closed 2026-11-24: overview 2.4 and 4.2 adopted the arrival rule.) Steady μ as the long-run mean each consumer sees at its arrival | adopted: A-10, E-8.13 (periodic schedule from an infinite past; `dps_sustained` thins it by ρ, Decision); gap G-13 retired | the late-window MC average of slow weapons (bows, snipers, launchers) against `dps_burst` (TV-08-17) |
| OQ-807 | (Closed 2026-11-24: overview CD-14 adopted the grid; `03` §7, `06` E-6.11 and `07` state their time tests on it.) One time model for the three documents | E-8.0a | – |
| OQ-808 | (Closed 2026-11-24: overview T-41 adopted a per-attack hit fraction.) Accuracy and spread for shotguns and AoE children | T-41, default 1 (all hit); application 4.1, E-8.2, E-8.17 and `06` E-6.24 | per-weapon spread data has no data source (`docs/data/`), so the fraction stays a user input |
| OQ-809 | The former D-806 (Toxin-only `armorFull` map of the Armor-row TTK) is the second half of overview D-052 (Toggle —). Request to the manager: restate D-052 to name both halves (armor-layer `elemRes` skip and the TTK map), and decide whether either half gets a Compat switch | D-806 retired; D-052 covers it with Toggle —, so shielded Toxin scenarios are not oracle-safe for the Armor-row TTK | none (register bookkeeping) |
| OQ-810 | (Closed 2026-11-24: `04` E-4.2 now follows `02`.) Encumber attribution: the event's single Encumber proc lands on instance i with probability e_i (`02` E-2.17/E-2.18) and later instances count it | `02`'s rule; E-8.2's forward pass carries it (5.6) | Simulacrum: a secondary shotgun (Kuva Brakk) with Secondary Encumber and an Adding CO mod on a fresh target: in shots where Encumber fires, which pellets' numbers carry the extra CO step |
| OQ-811 | Melee Duplicate. (Closed 2026-11-24: `04` E-4.15 (bug path) and OQ-419 state the CO-count and debuff reading and that the duplicated extra hit repeats the copied extra hit's value XH_e of the tier-1 parent, its type e_xh and the E-4.14 status rule; Decision, UNVERIFIED, in `04`.) Does the copy count the parent's procs, and does a duplicated extra hit (the Toxic Lash or Xata's Whisper bug, `04` 6.4) repeat the copied extra hit's value? | as `04` E-4.15 (TV-08-28) | the tests of `04` OQ-419 (Simulacrum with Toxic Lash: compare the two Toxin numbers of a tier-1 crit; forced Viral: is the duplicate Viral-amplified?) |

---

## 17. Test vectors

All values computed with python3 (f64; Philox and FNV-1a by an independent implementation checked against the published
known answers). Engine tolerance 1e-9 relative unless stated. "MC" vectors that give a mean from seed 0 are exact
outputs of the reference implementation of E-8.16 to E-8.19 and MUST be reproduced to 1e-9; "MC within CI" vectors give
an analytic or high-precision reference that the engine's MC mean MUST approach within 2.5758·SE.

**TV-08-01 Philox4x32-10 known answers (E-8.16).** Counter (c0, c1, c2, c3), key (k0, k1) → output words:
(0, 0, 0, 0), (0, 0) → (0x6627e8d5, 0xe169c58d, 0xbc57ac4c, 0x9b00dbd8);
(0xffffffff × 4), (0xffffffff, 0xffffffff) → (0x408f276d, 0x41c83b0e, 0xa20bc7c6, 0x6d5451fd);
(0x243f6a88, 0x85a308d3, 0x13198a2e, 0x03707344), (0xa4093822, 0x299f31d0) → (0xd16cfe09, 0x94fdcceb, 0x5001e420,
0x24126ea1).

**TV-08-02 Keyed draws (E-8.16, E-8.17).** `rng_mech`: ms_pellets 0xf351e291, crit_roll 0xa4bc7899, crit_vig 0x2f2fe9e4,
sc_count 0xe545931b, sc_type 0x95eb190c, cedo_type 0xe304b3a9, aug_type 0xf859fe59, aug_ele 0x234f47cf,
ib 0x3d387452, welt 0xecb57171, hm 0x643af04e,
st 0x4b522242, enc 0x658e6dcb, enc_type 0x6e512494, deb 0xc1597840, deb_type 0xa6c40bc5, deb_comp 0xc8e04db2
(`02`); combo_acc 0x4feff83f, combo_rc 0xa570f7a1, combo_curse 0x151631cc, glaive_volatile 0xd5e66d86 (`07`);
hit_frac 0x34e8d3d7 (T-41, E-8.17); all distinct.
(a) seed 0, run 3, anchor (a = 1, i = 5, j = 2), "crit_roll", ordinal 0: counter (0x3, 0xa4bc7899, 0x100005, 0x20000),
key (0, 0), output (0x9309936e, 0x97b774da, 0xf1618d73, 0x9d71bd6b), u = **0.5926430734280415**; ordinal 1 (half 1 of the
same block): u = **0.6150167835743386**. With CC = 1.3: tier = 1 + [0.5926 < 0.3] = **1**.
(b) seed 0xDEADBEEF12345678, run 0, shot-level draw (a = 0, i = 0, j = 0xFFFF), "ms_pellets", ordinal 0: counter
(0x0, 0xf351e291, 0x0, 0xffff0000), key (0x12345678, 0xdeadbeef), output (0x5ca4ea64, 0xe2d9566b, 0xa0a1bbbc,
0x3d345ce6), u = **0.8861288082231514**; with MS = 1.9 the shot has 1 + [u < 0.9] = **2** pellets.

**TV-08-03 Crit-only scenario: EV, MC reference, MC within CI.** One attack (index 0), SEMI 2 shots/s, shots at
t = 0, 0.5, ..., 10 (21 shots, t_win = 10), MS = 1.9, per-pellet weapon damage 100 of one type, CC = 1.3, CDM = 2.5 (final,
no quantization step in the test), SC = 0, no Vigilante, health view, neutral target, no armor. Draws: per shot
"ms_pellets" (j = 0xFFFF), per pellet j "crit_roll".
EV: E[c] = 1 + 1.3 × 1.5 = 2.95; `dps_window` = 21 × 1.9 × 295 / 10 = **1177.05**. Analytic per-run sd = **59.414202847**
(Var per shot = 1.9 × 4725 + 0.09 × 295²), SE(1000) = 1.878842.
MC (seed 0, n_runs 1000): first runs 1115.0, 1125.0, 1235.0; mean **1174.89**; sd **57.968942532**; median **1175.0**;
qnt(0.05) **1085.0**; qnt(0.95) **1270.0**; tier histogram over all runs: tier 1 **27,930**, tier 2 **11,916**.
E-8.24: |1177.05 − 1174.89| = 2.16 ≤ 2.5758 × 1.8331 + 0.02 × 1174.89 → pass (and within 1.15 SE of EV).

**TV-08-04 Capped Poisson expectations (E-8.3 with Z = e^{−μ}, so λ° = μ: Poisson per-event counts).** μ =
9.254705777777776, cap 5: E[n] = **4.929175484660303**.
Viral (cap 10): μ = 1.5: E[Vir] = **1.957652222708901**, P(n ≥ 1) = **0.7768698398515702**; μ = 4.5: E[Vir] =
**2.864110608302472**. Corrosive, μ = 7.3: E[corr_strip] = **0.6224531932124506**. μ = 39.038031644444445, cap 10:
P(n = 10) = 0.9999999916927463; with A0 = 1355, E[1 − DR] = **0.7148684510001223**.

**TV-08-05 Viral window walk (E-8.3, E-8.4, E-8.12).** SEMI 1 shot/s, shots at t = 0 .. 10 (11 shots, t_win = 10), one
pellet, pure Viral composition, weapon damage 100, CC 0, P(Viral proc) = 0.5 per shot (η = π = 0.5, no certain proc),
D_VIR = 6, cap 10, health view, neutral. Earlier shots inside (t − 6, t): k = 0, 1, 2, 3, 4, 5, 5, 5, 5, 5, 5, so μ = 0.5k
and Z = 0.5^k; λ° = 0, 0.6058599779, 1.1957576741, 1.7699313403, 2.3294115733 for k = 1 .. 5. EV E[Vir] per shot:
1, 1.5, 1.8124999999748, 2.0312499791073, 2.2031241199431, 2.3515515928594 (× 6).
EV landed **2265.6183656182**, `dps_window` **226.56183656**. Exact model (Binomial): landed **2265.625**, dps
**226.5625**, per-run sd of dps **25.079220186**; the engine's MC mean MUST lie within 2.5758·SE of 226.5625 (reference
MC, 1000 runs, other generator: 227.895, sd 24.505). Gap EV − exact = **−0.0003 %** (the zero-truncated tail above the
cap; class G-1). The superseded plain Poisson count (P(n = 0) = e^{−μ}) gave 2213.0842542892 (−2.32 %). E-8.24 passes
with probability > 1 − 1e-15 at every n_runs ≥ 1000.

**TV-08-06 Heat pool (E-8.8).** (a) Shots at t = 0, 0.5, ..., 10 (21 events), each one instance that applies one Heat
proc with probability 0.3 (η_HEA = π_HEA = 0.3 per event, E-8.2), S·X = 50 per proc (v = 15 per event), X̄ = 0.5, a = 1,
D = 6, health view, neutral, no other status, t_win = 10: EV Heat landed **1574.190682970**, dps **157.419068297**
(first ignitions, with Σ_g V_k(g) the pulse total given ignition at k: t = 0 ι 0.3, Σ_g 1978.0609005; t = 0.5 ι 0.21,
Σ_g 1654.4653961; t = 1.0 ι 0.147, Σ_g 1654.4653961), which a simulation of `03` E-3.7 reproduces (200,000 runs:
1574.862 ± 1.434); the engine's MC mean MUST lie within CI of 1574.190683 (E-8.24 passes; no gap under A-1). The
superseded Poisson presence 1 − e^{−0.3} = 0.2591817793 gave 1562.696453310 (−0.73 %).
(b) Algorithm check with per-event presence probabilities given directly: events at t = 0, 0.7, 1.9, 2.2, 4.0, 8.5,
9.1, 12.0, 13.3 with π = 0.3, 0.5, 0.2, 0.9, 0.4, 0.35, 0.6, 0.25, 0.5, v = 50·π, X̄ = 0.5, a = 1, D = 6, T = 16:
E-8.8 = brute-force enumeration of all 512 outcomes = **1492.343171**.

**TV-08-07 Heat strip counter, window (E-8.6).** D = 6, h_up = 0.5, h_dn = 1.5; per-event Heat counts are Poisson, so
π = 1 − e^{−η} (E-8.2). (a) Events at t = 0, 7.0, 7.5 with η = 1.0, 0.5, 0.5 (π = 0.6321205588, 0.3934693403,
0.3934693403), consumer at τ = 8.25: P_kh(0..4) = **0.1353352832,
0.0877948769, 0.1447492810, 0.2325441579, 0.3995764009**; P_H = 0.6321205588 (equal to brute-force enumeration of E-3.8).
(b) Events at t = 0.25·i, i = 0..39, η = 0.08 each: at τ = 3.3: **0.382892886, 0.066436078, 0.077963460, 0.091490968,
0.381216608**; τ = 7.9: **0.090717953, 0.015740551, 0.018471708, 0.036788015, 0.838281773**; τ = 9.99: **0.047834889,
0.008299873, 0.027390465, 0.052824568, 0.863650205** (simulation of E-3.8 with 200,000 samples agrees within 0.002).

**TV-08-08 Heat strip counter, steady (E-8.7).** λ = 0.6 /s, D = 6, h_up = 0.5, h_dn = 1.5: dead part (x = 0..4)
0.0007465858, 0.0010897190, 0.0026802762, 0.0065924156, 0.0162147259; live part 0.0002239757, 0.0005508914,
0.0013549743, 0.0033326990, 0.9672137371; total **0.0009705616, 0.0016406104, 0.0040352504, 0.0099251146,
0.9834284630**; E[heat_strip] = **0.4971807621** (a 3·10^6 s simulation gives 0.001017, 0.001744, 0.004137, 0.009781,
0.983321).

**TV-08-09 CO count with a correlated factor (E-8.9 step 4, E-8.10).** Adding CO, B' = B_ref = 100, A = 1.65, G_F = 1
(Y|_(C = 0) = Y0 = 265, β = B_co = 100), b_co = 0.8 per status, ρ_co = 1, single damage type, F = 0, G = 1, CC = 0,
health view. Before the shot: μ_VIR = 1.5, μ_SLA = 0.7 (Poisson counts, Z = e^{−μ}), no other status; shot of 2 pellets,
each applies Toxin with A_TOX = 0.3. Pellet 0: E[n_0] = 1.2802845361, exact E[D] = **736.3804759409** (naive
E[C]·E[Vir]: 719.2859884353, −2.32 %); pellet 1: E[n_1] = 1.5802845361, exact **783.3641292859** (naive 766.2696417803).
Shot total **1519.7446052267**. Fractional pellet count (E-8.10): with MS = 1.5 instead of 2, pellet 1 exists with
probability f = 0.5 and keeps its conditional value: shot total 736.3804759409 + 0.5 × 783.3641292859 =
**1128.0625405838**.

**TV-08-10 DoT survival under a cap, Little's law (E-8.11).** Slash on a status-capped target (cap 4), a continuous
Poisson proc stream of rate λ = 2 /s (the Poisson-stream form of 5.7), δ = 1, N = 6, weapon-and-enemy tick value 100:
R(m) for m = 0..5 = **0.857123460, 0.433470120, 0.151203883, 0.042380112, 0.010336051, 0.002291791**; expected ticks per
proc **1.4968054175**; DoT DPS **299.3610835** (uncapped: 1200).

**TV-08-11 Steady metrics (E-8.13, E-8.14; section 13).** Inputs of 00 §3.8 (Braton Prime build, Lancer level 100 Steel
Path, body hits, no conditions; arrival rule A-10, live counts E-8.3, DoT tick of overview E-13): `dps_burst[armor]`
**34,225.9046006**, `dps_burst[health]` **47,022.2953511**, `dps_sustained[armor]` **23,299.1977560**,
`dps_sustained[health]` **32,010.4161480**; components: arrival counts K_PUN = 153, K_COR = 122; Z_PUN burst
8.4351193e-5, sustained 1.5718715e-3; λ°_PUN burst 9.2376803434; E[min(n_PUN, 5)] burst 4.9284356426, sustained
4.5900851421; E[c] burst 2.8584213224, sustained 2.8008835553; E[1 − DR] burst 0.7148684509, sustained 0.7148652335;
Slash DoT burst 2,143.3936924, sustained 1,459.1841835; `dmg_per_shot[armor]` 2,232.9008743; `dmg_per_mag[armor]`
167,467.5655694. (Before the arrival rule, E-8.3 and the E-13 change: 34,237.0813035, 47,034.0352817, 23,309.3102941,
32,021.8628948.)

**TV-08-12 DoT accounting at the window edge (4.6, E-8.1a).** t_win = 20, health view, neutral, SD = 0, no other
status. (a) One Slash proc applied at t = 17 with tick value 100 (weapon side incl. "+1", enemy side ×1): ticks at
18, 19, 20, 21, 22, 23; landed in window **300** (`dps_window` contribution 15), pending **300**, credited **600**
(compat D-086 contribution 30). (b) One Electricity proc at t = 17, tick 100: ticks at 17 (P4c), 18, 19, 20, 21, 22;
landed **400**, pending **200**.

**TV-08-13 TTK, EV versus MC with the shield gate (E-8.20, E-8.21).** Target SH 100, HP 250, no armor, no overguard,
neutral; AUTO 1 shot/s from t = 0; each shot one instance of 40 non-bypass + 20 Toxin, no crit, no status, body hits.
MC (deterministic): t = 0: SH 60, HP 230; t = 1: SH 20, HP 210; t = 2: breaks the shield (a = 0.5, gate 0.05 on the
other 20) HP 210 − 21 = 189; then −60 per shot: 129, 69, 9, −51 → **TTK 6.0**, shots to kill **7**. EV (no gate):
HP 230, 210, 170, 110, 50, −10 → **T_EV = 5.0**, κ = (60 − 50)/250 = **0.04**, shots to kill **6**. With T-03 `head` on a
target whose head is a weak point (`is_weak_point`, `05` §4.3, so wp_i = 1, `02` E-2.4) with P_part = 1 and
ΣWP = ΣHS = 0 (each shot still deals 40 + 20; weak-point hits bypass the gate, factor 1, `05` E-5.25): MC t = 2: HP
210 − 20 − 20 = 170, then 110, 50, −10 → **5.0** like EV, 6 shots. If that head is instead a non-weakpoint headshot
location (`is_head` without `is_weak_point`), the gate applies (g = 0.05, `05` E-5.25, OQ-509) and MC gives the body
result, **6.0** and 7 shots. With a typical head (a weak point, as every
faction-default head of `05` §4.3; P_part = 3, every shot 120 + 60): t = 0: the shield absorbs 100, the overflow 20 passes at factor 1, HP 250 − 60 − 20 =
170; t = 1: HP −10 → MC and EV **1.0**, 2 shots. Without Toxin (60 non-bypass, HP 300, body): MC 6.0 (HP 299 after the
break), EV 6.0 with κ = (60 − 40)/300 = **0.0666667**.

**TV-08-14 Parity buckets and median (E-8.22).** t_win = 5, per-hit totals [10, 20, 30, 40, 50, 60, 70]: buckets
**18, 36, 56, 76, 94**, median **56**. Totals [300, 0, 600]: buckets **180, 120, 0, 240, 360**, median **180**. t_win = 20,
45 hits of 5: every bucket **11.25**, median 11.25.

**TV-08-15 Statistics (E-8.19).** x = [100, 120, 90, 300, 110, 105, 95, 130, 0, 115]: mean **116.5**, sd
**73.825996626**, SE 23.345829987, CI95 **[70.743014036, 162.256985964]**, CI99 **[56.365127004, 176.634872996]**,
qnt(0.05) **40.5**, qnt(0.10) **81.0**, qnt(0.25) **96.25**, median **107.5**, qnt(0.75) **118.75**, qnt(0.90) **147.0**,
qnt(0.95) **223.5**. TTK runs [2.0, 2.5, ∞, 3.0, 2.25, ∞, 2.75, 4.0]: P_kill **0.75**, median **2.875**, mean of killed
**2.75**, qnt(0.05) **2.0875**, qnt(0.95) **∞**; with four runs not killed out of 8 ([2.0, ∞, ∞, 3.0, 2.25, ∞, ∞, 4.0]) the
median is **∞** (g = 3.5 interpolates between 4.0 and ∞). Median CI99 ranks: R = 200 → (81, 120); R = 1000 → (459, 542).
R = 1 (x = [42.0]): mean 42.0, sd, SE and CIs none, median and every qnt(p) 42.0 (EC-08-52).

**TV-08-16 Oracle comparison (E-8.25).** Inspiration R = 200, median 18,492, CI99 [x_(81), x_(120)] = [18,350, 18,620];
ours R = 1000, median 18,745, CI99 [y_(459), y_(542)] = [18,700, 18,790]. Widened: [18,165.08, 18,804.92] and
[18,512.55, 18,977.45] → intersect → **pass**. With ours [18,900, 18,990] (median 18,945): [18,710.55, 19,179.45]
intersects [18,165.08, 18,804.92] → pass; with ours [19,000, 19,100] (median 19,050): [18,809.5, 19,290.5] → **fail**.

**TV-08-17 Steady mode at arrival times (A-10, E-8.3, E-8.13, E-8.14).** The weapon of TV-08-05 fired without end
(SEMI 1 shot/s, no reload, one pellet, Viral with probability 0.5 per shot (η = π = 0.5), D_VIR = 6, cap 10, weapon damage
100, health view, neutral). A shot sees K = #{k ≥ 1 : k·1 s < 6 s} = 5 earlier events (the one at τ − 6 expired in P1):
μ = 2.5, Z = 0.5^5 = 0.03125, λ° = 2.3294115733; EV `dps_burst` = 100·E[Vir] = **235.1551592859**. The exact long-run
mean (Binomial(5, 0.5) live stacks) is **235.15625** (gap −0.0005 %), which the late-window average of a long
uninterrupted MC run MUST approach within its CI. Superseded forms: the time average μ = λD = 3.0 with a Poisson count
gave 246.2563675003 (+4.72 %, the former gap G-13); a Poisson count at the arrival mean 2.5 gives 231.3416973248
(−1.62 %).

**TV-08-18 A tick at the instance's expiry time (4.3, E-8.11).** One Slash proc at t = 0, SD = 0 (D_SLA = 6, N = 6,
δ = 1), tick value 100, t_win = 20, health view: ticks at t = 1, 2, 3, 4, 5, 6; the instance's presence ends in P1 at
t = 6 and its sixth tick lands in P2 at t = 6: landed **600**, pending 0. A shot at t = 6 does not count Slash in its CO
count; a shot at t = 5.999999 (grid 5,999,999 µs) does.

**TV-08-19 DoT seed CO term against a tick-time Viral factor (E-8.9 step 4b, E-8.11).** SEMI 1 shot/s, shots at t = 0,
1, 2, ...; every shot applies Viral with a Poisson count of mean η_VIR = 0.5 (π = 1 − e^{−0.5}, so E-8.3 is the plain
Poisson), D_VIR = 6, cap 10. The shot at t_e = 5 (five earlier shots in the Viral window) seeds a Slash proc whose seed
is S = Y|_(C = 0) + b·1{present_VIR(t_e)}, Y|_(C = 0) = Y0 = 265 (G_F = 1), b = 80 (Adding CO 0.8 × B_ref 100; Viral is
the only counted status); its ticks at u = 6, 7, ..., 11 read Vir(n_VIR(u)) with n_VIR(u) counting the shots in (u − 6,
u), the shot at t_e included. E[S·Vir(u)] per tick: **788.8033300791, 786.8070990141, 785.2733453701, 784.0201120863,
782.9371094454, 782.9371094454**; the product of expectations E[S]·E[Vir(u)] is 782.9371094454 at every tick (−0.74 %,
−0.49 %, −0.30 %, −0.14 %, 0, 0; −0.28 % over the six ticks).

**TV-08-20 Realistic window and steady check (E-8.12, E-8.14).** The Braton Prime build of overview 3.8 (section 13),
Lancer level 100, Steel Path, body hits, t_win = 20. Schedule (`06` E-6.11, δ_rel = 1/FR): 225 shots in three
magazines: shots 0-74 at k/15.328 s (last 4.827766), reload 4.893006-7.043006, shots 75-149 from 7.043006 (last
11.870772), reload 11.936013-14.086013, shots 150-224 from 14.086013 to 18.913779; the third reload starts at 18.979019
and changes nothing in the window. Per shot π_PUN = 0.0594689333, π_COR = 0.2930881778 (E-8.2); each shot reads the
earlier shots within 10 s and 8 s on the grid (E-8.4) through E-8.3; Slash ticks per overview E-13. EV:
`dps_window[armor]` **22,443.1508993**, `dps_window[health]` **31,805.8211013** (direct 21,239.2716649 and
30,601.9418669; Slash DoT landed in the window 1,203.8792344). MC within CI (reference simulation with another
generator, 200,000 runs): armor 22,455.18 (SE 2.65, per-run sd 1,183.97), health 31,812.93 (SE 3.64, sd 1,628.22):
EV − MC = −0.05 % and −0.02 % (G-1: the count shape at the Puncture cap and through Corrosive's DR; a plain Poisson
count gives 22,440.5834203 and 31,804.6557025, −0.06 % and −0.03 %); E-8.24 passes at n_runs = 1000 (bound ≈ 2.5758 ×
37.44 + 0.02 × 22,455 ≈ 546). Steady check: the average of an uninterrupted (no reload) MC run over the 307 whole shot
periods after shot 306 ((19.963466, 39.992171], after every stack duration has filled), 200,000 runs: armor 34,232.93
(SE 2.30), health 47,031.71 (SE 3.06), against `dps_burst` 34,225.90 and 47,022.30 of TV-08-11: −0.02 % in both views
(G-1; with the exact Puncture count distribution the EV would give 34,234.12, +0.003 %). Averaging over (20, 40]
instead counts 307 shots for an expected 306.56 and reads +0.14 % higher (34,281.23 and 47,099.38): a phase error of
the MC window, not an EV gap (EC-08-64).

**TV-08-21 Corrosive and Heat together on the armor view (E-8.9 step 5, E-8.6).** Consumer at τ = 8.25 with the Heat
events of TV-08-07(a) (P_kh = 0.1353352832, 0.0877948769, 0.1447492810, 0.2325441579, 0.3995764009) and n_COR capped
Poisson (μ = 0.8, cap 10), A0 = 1000, no other strip: E[1 − DR(A_eff)] = **0.5997781264**; DR at the expected strips
(E[heat_strip] = 0.3504253373, E[c_corr] = 0.1581342071) gives 0.5949612283 (−0.80 %).

**TV-08-22 EV TTK extrapolation (E-8.21).** Health view (A0 = 0), no overguard, t_ttk_max = 60. At 60 s the expected
path leaves SH_rem = 600 and HP_rem = 2900; steady rates d_SH = 200 (non-bypass), d_BP = 50 (Toxin), d_HP = 250. T_SH =
3, HP_1 = 2900 − 50 × 3 = 2750, **T_EV = 60 + 3 + 2750/250 = 74.0**, `ttk_extrap` true, band 1 of E-8.26. With HP_rem =
100: HP_1 = −50, **T_EV = 60 + 100/50 = 62.0** (killed through the shield). With d_BP = d_HP = 0: **+∞**, band 2.

**TV-08-23 MC status draws and Encumber keying (E-8.16, E-8.17; `02` 4.8, E-2.17).** One attack (a = 0), shot i = 0,
exactly 2 pellets (MS = 2), CC 0, SC 1.4 per pellet (N = 1 + [u < 0.4], draw "sc_count"), weights IMP 0.2, PUN 0.3,
SLA 0.5 (draw "sc_type" per proc, categorical in overview 2.2 order), Secondary Encumber c_enc = 0.24 with π_any = 1;
seed 0. "enc" is drawn on pellet 0, then on pellet 1 if pellet 0 failed (anchors (0, 0, 0) and (0, 0, 1)); "enc_type" on
the anchor of the pellet that succeeded, ENC13 index floor(13·u).
run 0: pellet 0 u 0.1318198436 → 2 procs: 0.5712010750 SLA, 0.0533004239 IMP; pellet 1 u 0.5338028245 → 1 proc:
0.7150411073 SLA; enc 0.5035961784, 0.9697036634: no Encumber proc.
run 4: pellet 0 u 0.7135643146 → 0.8439932872 SLA; pellet 1 u 0.7554267169 → 0.7584019750 SLA; enc 0.8859910998 (fail),
0.1501950664 (pellet 1 succeeds); enc_type 0.2850568968 → index 3, **HEA** on pellet 1.
run 6: pellet 0 u 0.3759630850 → 2 procs: 0.3516695404 PUN, 0.3481029323 PUN; pellet 1 u 0.5029198950 → 0.8872380694 SLA;
enc 0.0428846312 (pellet 0 succeeds; pellet 1 is not tried); enc_type 0.3523313144 → index 4, **COL** on pellet 0.
Runs 0-999: rolled procs SLA **1,405**, PUN **834**, IMP **567**; Encumber procs **436** (expected 1000 × (1 − 0.76²) =
422.4).

**TV-08-24 DoT survival inside one event (E-8.11).** Cap 4; one event with three instances ι = 0, 1, 2 in order, each
with a Poisson count of mean η_{s,ι} = 1 (π = 1 − e^{−1}, so every E-8.3 form in E-8.11 is the plain Poisson). No later
event: η·R_s per instance **0.7557836979, 0.9292077599, 0.9956512304**, sum **2.6806426883** = E[min(Poisson(3), 4)]. A
later event of mean 1.0 before u: **0.5378900525, 0.7557836979, 0.9292077599**, sum **2.2228815103** = E[max(0, min(N_e,
4 − N_f))] (N_e ~ Poisson(3), N_f ~ Poisson(1)). Ignoring the order inside the event gives 3.0 and 2.9430355294.

**TV-08-25 Crit factor with coupled groups (E-8.9 steps 3, 4a).** c_0 = 1, h = 1, ΣCD_rel = 0, CC(n_P) = 0.30 +
0.05·n_PUN with n_PUN capped Poisson (3.0, cap 5); n_COL capped Poisson (1.5, cap 10), cold_cd in ΣCD_abs (Frozen 1.0 at
10); quantization of the base multiplier omitted for the test.
(a) Prelude of Might (`02` E-2.5): CDM0 = 2.0, +3.0 to the base while CC < 0.50: E[c] = **2.2666772997**; the form
1 + E[CC]·(E[CDM] − 1) with E[CC] = 0.4432689722, E[CDM] = 4.0555409708 gives 2.3544265056 (+3.87 %).
(b) Spiteful Defilement (`02` §4.3: +1.0 in ΣCD_abs while n < 3), CDM0 = 2.0, n = presence count of VIR (capped Poisson
1.5, cap 10), SLA (presence 1 − e^{−0.7}), PUN and COL; term E[c·Vir(n_VIR)] = **3.0838353460**; treating 1{n < 3} as an
independent factor (P(n < 3) = 0.2455568254) gives 3.1372958356 (+1.73 %).

**TV-08-26 Steady shared_lose_all (E-8.15b).** Successful triggers at λ = 0.3 /s, D = 12, m = 5, g = 1: p = 1 −
e^{−3.6} = 0.9726762776, E[stacks] = p(1 − p^5)/(1 − p) = **4.6047732160** (simulation of the shared timer, 5 × 2·10^7
s: 4.60442 ± 0.00045). λ = 0.1, D = 10, m = 3: **1.2842774175** (simulation 1.28406 ± 0.00038).

**TV-08-27 `dps_series` with a partial last bin (8.1).** t_win = 2.5, b = 1: K = 3 bins of length 1, 1, 0.5. Damage
100 at t = 0; 100 at t = 1.0; 50 at 2.2; 100 at 2.5 (= t_win); 100 at 2.5000000004 (grid 2,500,000 µs, inside); 100 at
2.5000006 (grid 2,500,001 µs, outside: not in the window). Series **100, 100, 500** (last bin (50 + 100 + 100)/0.5);
`dps_window` = 450/2.5 = **180**.

**TV-08-28 Melee Duplicate in EV (4.2, E-8.10, E-8.12).** One melee hit on a fresh target, health view, neutral, one
damage type, B' = B_ref = 100, A = 0, Adding CO b_co = 0.5 per status (ρ_co = 1), F = 0, G = 1, CC = 0.6 (k ∈ {0, 1}),
CDM = 2.0, SC 0 with one forced Slash proc per hit, Melee Duplicate rank 5 (p_dup = 1.0); direct damage only. Parent:
n = 0, Y = 100, E[c] = 1.6: **160**. Copy: weight w = p_dup·P(k = 1) = 0.6; it counts the parent's forced Slash proc
(n = 1, Y = 150) and rolls its own crit (E[c] = 1.6): 0.6 × 240 = **144**. Expected direct damage **304**; scaling the
parent by 1 + p_dup·P(k = 1) gives 256 (−15.8 %). With Toxic Lash active (p_xh = 0.30 × 2 = 0.60, Toxin): the parent's
extra hit E[XH] = 0.6 × 100 × 1.6 = 96; a tier-1 crit duplicates that extra hit instead of the melee hit (`04` 6.4 bug),
value 0.6 × 100 × 2.0 = 120 (`04` E-4.15), weight 0.6: 72; no melee copy: total **328**.

**TV-08-29 Live-count distribution (E-8.3).** (a) Five earlier events, each delivering one proc with probability 0.5
and nothing certain: μ = 2.5, Z = 0.03125, μ/(1 − Z) = 2.5806451613, λ° = **2.3294115733**; P(N = 1, 2, 3) =
**0.2433825384, 0.2834690508, 0.2201053626**; E[N] = 2.5 (uncapped). Cap 10: E[n] 2.4999563714, E[Vir] **2.3515515929**
(exact Binomial 2.5 and 2.3515625; plain Poisson(2.5) 2.4999228889 and 2.3134169732). Cap 4: E[n] **2.3578089206**
(exact 2.46875, Poisson 2.3292282572), E[Vir] 2.3160147302 (exact 2.34375, Poisson 2.2707433153): with the cap binding,
the shape is the residual gap G-1. (b) Two certain procs and μ = 0.6, cap 4: n = min(2 + Poisson(0.6), 4), P(n = 2, 3,
4) = **0.5488116361, 0.3292869817, 0.1219013822**, E[n] **2.5730897462**. (c) External stacks N_ext = 3 (T-43), own
Poisson count μ = 1.2 (Z = e^{−1.2}, λ° = 1.2), cap 4: n = 3 + min(N, 1), P(n = 4) = **0.6988057881**, E[n] =
3 + (1 − e^{−1.2}) = **3.6988057881**.

**TV-08-30 Ragdoll probability and whole-event mixing (E-8.27, E-8.2, E-8.10).** Ragdoll entries given directly: event
at t = 0 with r = 0.4, event at t = 2.5 with r = 0.5, D_RAG = 3. ρ_RAG for shots at t = 1.0, 2.9, 3.0, 5.5: **0.4, 0.7,
0.5, 0** (the entry at 0 has ended in P1 at 3.0, the one at 2.5 at 5.5). The shot at 2.9 (ρ = 0.7): 3 pellets (w = 1),
SC 0.5 each with one proc at most, weights IMP 0.4 and SLA 0.6, no Encumber, nothing present before the shot, Adding
CO 0.5 per status with B' = B_ref = 100, A = 0, G = 1, CC 0, health view, neutral. Branch RAG = 0: A_IMP = 0.2,
A_SLA = 0.3 per pellet; branch RAG = 1: A_IMP = 0 (the Impact draw delivers nothing, weights unchanged, `02` E-2.13),
A_SLA = 0.3. E[n_0, n_1, n_2] = **0, 0.36, 0.618** (branches 0.5 and 0.3 for n_1, 0.87 and 0.51 for n_2); direct damage
of pellet 2 = 100 + 50·n_2 = **130.9**, shot total **348.9**; event Impact presence π_IMP = 0.3 × (1 − 0.8³) =
**0.1464**, η_IMP = **0.18**. Mixing per instance first (A_IMP = 0.06) gives n_2 = 0.6264, 131.32 and π_IMP = 0.169416
(wrong, EC-08-61). Monte Carlo with one RAG draw per shot (4·10⁶ shots): shot total 348.878, π_IMP 0.146390, η_IMP
0.180030.

**TV-08-31 Cold count with earlier pellets, n_COL,j (E-8.10, E-8.9 step 2).** Live Cold before the shot: Poisson
count, μ = 1.2 (Z = e^{−1.2}); the shot's pellets 0 and 1 each deliver one Cold proc with probability 0.3 (w = 1, no
certain proc), so for pellet 2: K_2 has mean 0.6 and P(K_2 = 0) = z_{COL,2} = 0.49, λ° = 0.3343447296 (E-8.3).
E[n_COL,2] cap 10: **1.7999986475** (exact with K_2 ~ Binomial(2, 0.3): 1.7999991998); cap 4 (`overguard` view):
**1.7600432783** (exact 1.7623920564); Shattering Frost presence P(n_COL,2 ≥ 1) = 1 − e^{−1.2} × 0.49 = **0.8524148362**.
Joint with the crit factor's cold_cd(N_pre) (cold_cd 0 at 0, 0.10 + 0.05(n − 1) to 9, 1.0 at 10): E[n_COL,2 ·
cold_cd(N_pre)] = **0.2489660740** (exact K_2: 0.2489663048); the product of expectations 1.7999986475 × 0.0949405452 =
0.1708928530 is wrong (−31 %), because both read the same Cold count.

**TV-08-32 DUPLEX steady arrival (E-8.13, E-8.3; `06` E-6.12).** Synthetic DUPLEX attack, FR_trig 2 (EFR 4, T_per 0.5),
fired without end (no reload), one pellet per shot, Viral with probability 0.25 per shot (η = π = 0.25, nothing
certain), D_VIR = 6, cap 10, weapon damage 100, CC 0, health view, neutral. Press shot: 2 × #{k ≥ 1 : k·0.5 < 6} =
**22** earlier shots (the pair at τ − 6 expired in P1), μ = 5.5, Z = 0.75^22, λ° = 5.4870168055, E[Vir] =
**3.1129945300**; release shot: **23** (its own press shot added), μ = 5.75, Z = 0.75^23, λ° = 5.7391780712, E[Vir] =
**3.1720480535**. `dps_burst` = 2 × 100 × (3.1129945300 + 3.1720480535) = **1,257.0085166978**. The constant-rate rule
at T_per = 1/EFR (K = 23 for both shots) would give 1,268.8192214026 (+0.94 %). The exact long-run mean (Binomial(22,
0.25) and Binomial(23, 0.25) live stacks, capped at 10) is 1,260.2910407913 (gap −0.26 %, G-1 at the cap).

**TV-08-33 On/off process of a class (c)/(u) effect (E-8.18).** (T_on, T_period) in s, grid values in µs. (a) Default
uptime, Mecha N = 2 (`04` §9: 6 s every 45 s): u_e = **0.1333333333**, (6, 45), grid (6,000,000, 45,000,000). (b) The
same effect with a user uptime 0.5: (**22.5, 45**), grid (22,500,000, 45,000,000); a user uptime equal to the default
(u_e = 6/45) gives (6, 45), the process of (a). (c) A user uptime on an effect with stack duration D = 20 and no
default uptime (Proton Snap, `04` 5.3, TV-01-28 (c)): u_e = 0.5 gives (**20, 40**), u_e = 0.25 gives (**20, 80**).
(d) A user uptime 0.3 on an effect with neither a default uptime nor a stack duration: (**0.3, 1**), grid (300,000,
1,000,000). (e) Process (c) at u_e = 0.5 with φ = 30: on during [−10, 10), [30, 50), [70, 90) …; at t = 0, 9.999999,
10, 29.999999, 30, 49.999999, 50, 70: **on, on, off, off, on, on, off, on**. Over φ ~ U[0, 40), P(on at t = 5) =
**0.5** = u_e; counting only k ≥ 0 would give 5/40 = 0.125 (wrong). EV reads u_e only: TV-01-28 (c) is the same for
every cycle. Cases (a) to (e) are under T-02 `simulated`. (f) Under `all_max` and `none` the class (c) effects of (a)
to (c), the Mecha mark and Proton Snap, have **no process**: each is a point mass, on for the whole window under
`all_max` and off under `none`, whatever the default or user uptime (`04` 4.3, TV-04-51); the user uptime 0.3 of (d),
set on the uptime of a class (u) buff itself, keeps its process (0.3, 1) in every mode. A user uptime 0.3 on Vauban
passive (v = 0.25; a class (u) buff whose uptime is that of its class (a) sub-condition, the incapacitated target, a
target state the engine does not simulate; no default uptime, no stack duration) has the process (0.3, 1) under
`simulated` only (EV: direct **1.075**, DoT seed × tick **1.16875**). Under `all_max` it has no process and is on for
the whole window (**1.25** and **1.5625**); under `none` it is off (**1.00** and **1.00**) (`04` 4.3, first item).

**TV-08-34 Per-shot miss step of `reset_on = (on_miss, 1)` (E-8.15, E-8.15b).** Illustrative Double Tap-type counter
without a cap: `on_hit`, `hit_unit = pellet`, chance 1, g = 1 per hitting pellet, m = none, `reset_on = (on_miss, 1)`;
MS 2.0 (n_p = 2), T-41 f_a = 0.5, 4 shots/s and D = 2 (every shot either hits and refreshes or misses and resets, so
no timer expires); k = the count before a shot. Per shot P(miss) = **0.25**, P(h = 1) = **0.5**, P(h = 2) = **0.25**.
(a) Window walk from the fresh state: before shot 2, P(k = 0, 1, 2) = 0.25, 0.5, 0.25 (E[k] = **1**); before shot 3,
P(k = 0 … 4) = **0.25, 0.125, 0.3125, 0.25, 0.0625**, E[k] = **1.75** (E[k_{n+1}] = 0.75·E[k_n] + 1). Rejected
independent units: with the on_miss unit after the shot's pellet units, P(k = 0) before shot 2 is 0.4375 (shots that
both hit and reset) and E[k] = 0.75 and 1.3125 before shots 2 and 3; with it before them, the pellets of shot 3 read
E[k] = 1.3125 instead of 1.75. (b) Steady (E-8.15b): P(k = 0) = **0.25**, P(k = 1) = P(k = 2) = **0.125**, E[k] =
**4**, also over the shots that hit (a shot's outcome is independent of its k; renewal-reward: 16 per cycle over 4
shots per cycle); independent units give 3 (E[k] before a shot with the miss unit after the pellets; the count a
hitting shot reads with it before them). A simulation of 2·10^6 shots: 4.0008, and 4.0013 over the shots that hit.
At f_a = 1, P(miss) = 0 and k grows by 2 per shot. Computed with python3 (exact fractions).

**TV-08-35 `on_status(s)` on a shot unit with extra hits (E-8.15, E-8.2).** Illustrative: one shot of two pellets
(MS 2.0), each SC 0.5 with rolled Toxin weight w_TOX 0.2 and no forced proc; each pellet has an extra hit with one
forced, delivered Toxin proc (a Toxic Lash-type extra hit, `04` E-4.13: π_any = 1, A_TOX = 1) right after it (4.2);
Secondary Encumber c_enc 0.24 (d_TOX = 1); RAG = 0, no immune type, f_a = 1; an effect `on_status(TOX)` with
`hit_unit = shot`, chance 1. Per pellet y0 = Γ(0) = 0.5, y1 = Γ(0.8) − Γ(0) = 0.4; per extra hit y0 = 0, y1 = 1,
d_s = 0. (z°, z¹) of π'_{TOX,e} after pellet 1, extra hit 1, pellet 2, extra hit 2: (0.804, 0.0886154),
(0.61104, 0.2815754), (0.4912762, 0.3075654), (0.3733699, 0.4254717); π'_{TOX,e} = **0.2011584** (4086031/20312500;
an enumeration of the shot's outcomes gives the same, a simulation of 2·10^6 shots 0.2013). Trigger units per shot:
the shot unit with p = 0.2011584 and the two extra-hit units with p = w·A_TOX = 1 each, **2.2011584** successes per
shot. Rejected: π_{TOX,e} with the extra hits counted is 1 (3 per shot, each extra hit's Toxin counted twice); a pass
that skips the extra hits (no Encumber proc for them) gives 0.2025834 (pellet 2 finds the Encumber proc unused too
often). Without Encumber: 1 − 0.9² = 0.19. Computed with python3 (exact fractions).

**TV-08-36 Primary Debilitate procs in the DoT seed (E-8.2, E-8.11; `03` §9.8, TV-03-40).** One instance, w = 1, the
inducing instance of `03` TV-03-40 (S_ι = 130 without c, F = 0.3, X_base,TOX = 0.5 × 1.3 = 0.65, a = 1), CC 0.25,
CDM 2.0 (E[c] = 1.25), expected ordinary Toxin procs η^o_TOX = 0.4; Primary Debilitate rank 5 (p_deb = 1) with
Corrosive at 10 external stacks (T-43, P(n_COR ≥ 10) = 1) and A_COR = 0.3, so η^deb_TOX = η^deb_ELE = 0.15 (`02`
E-2.17b) and m^deb_TOX = 1.25 × 0.15 = 0.1875; health view, no CO term, cap ∞ (R = 1), F_TOX(u) = 1. Expected first
Toxin tick: 130 × 0.65 × (1.25 × 0.4 + 1.3 × 0.1875) + 1 × 0.65 × 0.4 = 42.51 (ordinary) + 20.596875 (Debilitate) =
**63.106875** (per proc at k = 0: 85.15 and 109.85, as in TV-03-40). Rejected: the Debilitate procs seeded and paid
"+1" like ordinary ones, 84.5 × 1.25 × 0.55 + 0.65 × 0.55 = 58.45125 (−7.4 %). The Debilitate ELE proc adds the seed
term 130 × 1.3 × 1.25 × 0.15 × X_base,ELE and no group "+1" (π°_{ELE,e} = 0: no ordinary ELE proc). Computed with
python3 (exact fractions); a simulation of 2·10^6 instances gives 63.15.

**TV-08-37 `target_undamaged` with a hit fraction (E-8.9 step 4d).** Illustrative Vicious Promise-type gate: one
pellet per shot, T-41 f_a = 0.5, Y = 100, health view, no CO term; off: CC 0.2, CDM 2.0 (E[c] = 1.2); on (CC0+ +0.40,
CDM0+ +2.00): CC 0.6, CDM 4.0 (E[c] = 2.8); every landed shot applies one Viral proc (`03` viral_mult: 1, 2.0, 2.25,
2.5 at n = 0 … 3; durations longer than the window). Per existing instance of shot j = 0, 1, 2, 3: P_U = 1, 0.5,
0.25, 0.125 and X = **280, 260, 257.5, 263.75** (weighted by w = 0.5: 140, 130, 128.75, 131.875); e.g. shot 1:
X_off = 120 × (0.5 × 1 + 0.5 × 2.0) = 180, X_on|σ0 = 280, X_off|σ0 = 120, X = 180 + 0.5 × 160 = 260. Rejected: an
on/off mixture at the ordinary state, P_U·E[on] + (1 − P_U)·E[off] = 300, 290, 284.375 (+15.4 %, +12.6 %, +7.8 %),
which ignores that U holds only when no Viral proc exists. At f_a = 1: 280 at shot 0 and 120·viral_mult(j) after it.
Computed with python3 (exact fractions); a simulation of 10^6 runs gives 140.23, 129.80, 128.65, 131.79.

---

## 18. Review notes

Issues of the two verifier reviews that were not applied as proposed, and why (every other issue was applied after
checking its evidence):

- Steady arrival-time count (G-13): evidence holds, but overview 2.4 and 4.2 fix the steady μ_s = λ_s·D_s, so the
  definition is kept and the bias is recorded as A-10, gap class G-13, TV-08-17 and the proposal OQ-806.
- T-22 default (family as one unit): evidence holds, but T-22's default is an overview decision; section 9 states the
  consequence and OQ-802 stays a proposal to the manager.
- Overguard caps in views: resolved by following `03` E-3.2 (spawn state, restated by `05` §18), not by keeping the
  earlier "overguard gone" rule; the per-view exception stays with the manager (OQ-804, `03` OQ-321).
- c_heat alignment request to `05`: no longer needed; `05` E-5.10 now keeps k_h after the episode, as `03` E-3.8 does.
- D-806 versus D-052: D-806 is retired rather than kept as a Compat row; the register update is asked in OQ-809.
- Toxic Lash TTK double count (D-805): applied with one correction to the evidence: in the shield phase the direct hit
  comes from the shield record and the Toxin-only health record, not the healthFull record (`JS L13735-13741`).
- Test-vector coverage: the minimum set and more were added (TV-08-17 to TV-08-28); still without a vector: the steady
  fixed point with Tau or Hunter Munitions, T-22 on versus off, overguard TTK with overflow and the expected Magnetic
  break, ELE/GAS "+1" groups in EV, Blast in EV, beam merged ticks in the walk, melee steady metrics, E-8.9 step 6.
- Undefined Y0 in E-8.9 step 2 (whole-spec review): applied in a more general form than proposed. The proposed
  `Y|_(C = 0) + B_co·C` covers only the adding form, so step 2 now gives Y = Y|_(C = 0) + β·C with β read off `04`
  E-4.3 to E-4.7 for every behaviour (fixed B_co, κ, two_bucket, stance, cond_flat_excluded, DoT exclude); Y0 keeps
  the meaning of `01` `base_y0` (before G_F), and TV-08-09 and TV-08-19 now state G_F = 1 (values unchanged).

Follow-up round (2026-11-24), applying the requests other documents made of this one after round 1. Each was checked
against the sources and the documents as they now stand (the overview as finalised); none was rejected:

- `00` A-3, E-8.2, G-1 (OQ-801 adopted): per-event presence π_{s,e} is exact (E-8.2: a forward pass over the instances
  that carries the single Encumber proc), live counts are certain procs plus a random part (E-8.3, E-8.4). The overview
  leaves the combination of exact presence and count to this document: E-8.3 keeps both the exact P(N = 0) and the
  exact mean, with a zero-truncated Poisson shape (Decision, reason under E-8.3; TV-08-29). TV-08-05 and TV-08-06(a)
  now match their exact models; G-1 is reduced to the shape at caps and nonlinear functions. The earlier note that kept
  the time average (first bullet above) is superseded.
- `00` A-10, G-13 (OQ-806 adopted): steady mode reads every count at the consumer's arrival in the periodic schedule
  (E-8.13), including Heat presence and the strip counter through E-8.5 and E-8.6 (E-8.7 stays as the Poisson-stream
  reference); `dps_sustained` thins the arrival window by ρ, the overview's cycle-average rate (Decision, UNVERIFIED
  metric choice). G-13 is retired; TV-08-11, TV-08-17 and section 13 were recomputed with python3.
- `00` §13 step 5 and E-13: the "+1" is no longer scaled by c_k (E-8.8 X̄_k, E-8.11, the ELE/GAS group term, 6.2's
  DoT record). The Slash DoT of section 13 is 2,143.394, not the 2,143.49 the request estimated: that estimate kept the
  time-average E[c] 2.858547 (2,143.488), while the arrival rule and E-8.3 give E[c] 2.858421. The MC references of
  TV-08-20 were re-simulated with the new tick (200,000 runs each). The earlier steady check over (20, 40] read
  −0.16 % and was attributed to G-1 and G-13; most of it was a window phase error (+0.14 %, EC-08-64), so the check now
  averages over whole shot periods (−0.02 %).
- `00` A-4, E-8.11, G-14 (D-037): Saryn's passive applies to every proc of the build, so Toxic Lash's Toxin procs are
  no longer the A-4 exception; G-14 keeps the remaining cases.
- `00` §4.1: S_j and H_j are display-only fields of the instance record (4.1, `07` OQ-726). `00` §4.5: per-view
  `og_present` (4.5, 6.2, 6.4, E-8.21, EC-08-37; OQ-804 closed). `00` n_ext: tied to T-43 (section 3, E-8.3, E-8.4,
  E-8.9 step 2, E-8.8 external Heat).
- `02` (E-2.13a): ρ_RAG is defined (E-8.27) and whole events are mixed over RAG (E-8.2, E-8.10), never an expected
  δ_rag; new A-13, G-18, EC-08-61 and TV-08-30.
- `03` and `04` (E-4.2): n_COL,j with the Cold procs K_j of earlier instances enters E-8.9 step 2 and E-8.10 as one
  COL group (N_pre, K_j); TV-08-31. K_j uses the E-8.3 form (the adopted overview 4.2 model), not the plain Poisson
  that `04` E-4.2's EV sentence still describes.
- `04`: Pain Points, Hata-Satya and D-420 to D-422 are in the touched-row predicates and the static guide (11.4).
  OQ-810 is closed; OQ-811 is closed for the CO and debuff reading only, because `04` E-4.15 does not say whether a
  duplicated extra hit repeats the copied extra hit's value (still a Decision here, TV-08-28).
- Not on the request list but required by the finalised overview or asked earlier by other documents: T-22 on by
  default in the game profile (4.1, section 9; OQ-802 closed), T-41 hit fraction (4.1, E-8.2, E-8.17, draw "hit_frac";
  OQ-808 closed), OQ-807 closed (CD-14), the `07` OQ-738 wording of E-8.0 (melee sub-instances), and `01`'s request to
  name ST-2/ST-3 as a nonlinear use of class (c) effects (5.10). The earlier notes above on the steady count, the
  T-22 default and the overguard caps are superseded by these overview adoptions.

Cross-document tail (2026-11-24), seven checker issues; each was checked against the current documents and applied,
none rejected:

- DUPLEX (`06` 4.2, E-6.12, E-6.26): steady period = a burst of two shots with BD = 0, T_per = 1/FR_trig, and the
  press/release arrival counts in E-8.13 (new TV-08-32, python3; the constant-rate rule would be +0.94 %).
- E-8.9 step 2: the two-bucket β carries the clamp of `04` E-4.5 and `01` E-1.11, so β ≥ 0 always and the former
  β < 0 enumeration path is removed (no number changes).
- `02` E-2.20 draws "aug_type", "aug_ele" in the 6.1 order and TV-08-02 (FNV-1a recomputed; all 22 ids distinct).
- Kohm: `dmg_per_mag` uses η_pel with the walked N_mag (8.5); η_pel is listed among the sustained means of E-8.14 and
  the schedule factors of E-8.13.
- OQ-811 closed: `04` E-4.15 (bug path) and OQ-419 now state the duplicated extra hit's value, type and status rule;
  the earlier note above that kept it open is superseded.
- 5.6: `04` E-4.2 no longer names "the same approximation"; it withdrew its Poisson form and points to E-8.10.
- E-8.27 and the 4.5 view table name `05` `cc_immune` for ragdoll immunity.

Second tail round (2026-11-27), two checker issues; both were checked against the current documents and applied,
none rejected:

- E-8.15 trigger units: `on_headshot` and `on_weak_point_hit` take hs_i and wp_i of the unit's direct instances
  (`02` E-2.4, E-2.10) instead of the T-03 value, as `04` §4.1 and E-4.9 already do, and `on_plain_hit` (`04` §4.1,
  Laetum §5.12) has its per-unit probability, so the window walk and the steady rates of E-4.9 use the same triggers.
  P(no delivered proc) is read as the probability for an instance with k = 0 (on-crit procs such as Hunter Munitions
  cannot occur there), which equals `04`'s product under CD-03 for every other proc source.
- Section 1: "Poisson stack model" became "stack-count model (E-8.3)", as in the overview 7.1 row.

Third tail round (2026-11-27), one checker issue; checked against the current documents and applied, none rejected:

- TV-08-13 head case: the head is now stated to be a weak point (`is_weak_point`, wp_i = 1, gate bypassed, TTK 5.0),
  and the non-weakpoint headshot location of `05` E-5.25 / OQ-509 (`is_head` without `is_weak_point`, g = 0.05) is
  added with its result, 6.0 and 7 shots, the body case (python3).

Contract-review spec round (2026-11-27), one checker issue (API-9, section 10); checked and applied with three
additions to the proposed wording:

- The claim is scoped to the builds the optimizer returns ranked (best, alternatives, per-mix bests, buff-portfolio
  rows): the diagnostics of the result (leave-one-out, next-best, the T-02 sensitivity score) are by definition
  scores of a changed build or scenario.
- T-02 `all_max` of the inspiration-compatible preset joins the list of applied options
  (`docs/architecture/optimizer.md` §10.2 sets conditions `all_max`; review item API-9 names it).
- The effect filters (`NO_FACTION`, `NO_ON_KILL`, `ALLOW_NEXT_SHOT` off; optimizer.md §2 step 4) zero effects of items
  that stay in the build and have no scenario input, so for such a build the calculator cannot reproduce the score; the
  exception is stated instead of claiming reproduction for every result (`min.pretty.js@7bb6` L15573-15577,
  L16250-16259).

Contract-review citation round (2026-11-27), one checker issue; checked against 00 §0.2 and the bundle and applied:

- Section 10 and the note above cited the `noOnKill` code of the bundle of 2026-11-27 under the earlier bundle's key;
  they now read `min.pretty.js@7bb6` L15573-15577 (delete `WITH_COND`) and L16250-16259 (the optimizer's faction and
  on-kill exclusions). The section 10 paragraph was reflowed to 120 characters with no change of words.

Whole-contract review tail (2026-11-27), two checker issues; both were checked against `05` E-5.10, 9.3, 13.1 and
`04` §13 D-424 (and `min.pretty.js@7bb6` L10592, L10681-10685) and applied, none rejected:

- E-8.9 step 5 (ARM): the `ability_debuff_immune = all` gate now names only the ability strips and T-07 of Σ_add
  (Corrosive Projection and companion strips are never gated, `05` 13.1), and P_pts carries the gate and the
  shields-first assignment of `05` 9.3.
- 11.4: D-424 (Gotva Prime) joins the touched-row predicates and the static guide (now D-419 to D-424).

Whole-contract review tail, second pass (2026-11-27), one checker issue; checked against `05` E-5.10, 9.3 and 13.1,
`04` §4.2 and §5.7 ("Unairu Caustic Strike 1.00 (not Str-scaled)") and the cached `W:Focus/Unairu` L67-68 and
`W:Armor` L493-494, and applied:

- E-8.9 step 5 (ARM): the Σ_add gate is now per entry, following `05` E-5.10 and 9.3: `Σ_j a_j·Str_j` with
  `a_j = 0` for each `ability_source` entry when `ability_debuff_immune = all`; Unairu Caustic Strike enters with
  Str_j = 1 and is never gated, so EV matches the MC path against an Entropic Eximus or an Eidolon. No id, input,
  field, flag, toggle or test vector changed.

Spec round on the wave-1 follow-up review (2026-12-01), two checker issues; both checked and applied, none rejected:

- T07-R2 (manager ruling "Rulings on wave 1" item 2, option (b)): 08 now takes over the inert ruling of overview 4.6
  item 1 and `05` D-501, D-502, D-510. 11.1 says that these `Compat` rows switch nothing and that a scenario whose
  enemy has `elemRes`, `innateDR` or `immun.status` data in the inspiration's enemy list is not oracle-safe in either
  profile (22, 32 and 52 records of `enemies-min.json`, 86 distinct enemies, counted with python3); E-8.25's validity
  line excludes OC1 to OC3 for such scenarios; 11.4 names the exception to "the trace decides" (no code path of ours
  can record these rows). The 11.1 text is a new paragraph after the `—`-row paragraph rather than inside it, so that
  paragraph's "therefore" still follows the sentence it refers to. The 11.4 static guide gained the matching row
  (D-501, D-502, D-510; unsafe in both profiles, as the D-419 to D-424 row). No register row, toggle, flag or id
  changed.
- T08a-R6 follow-up (`06` E-6.26 bow row, E-6.29): the uninterrupted schedule of E-8.14 (used by H_burst and the ARM
  mean of permanent flat strips in E-8.13) kept Mag = ∞ for every ranged attack, which for a bow with finite ammo or
  an exalted bow drops the nock and fires every CT + 1/FR, denser than its steady period T_per = 1/EFR = CT + T_rel.
  Their uninterrupted schedule is now their real E-6.11 schedule with the nock; E-8.14 also states that dps_sustained
  = dps_burst for them (ρ = 1 and one schedule). No id or test vector changed (no TV-08 vector uses a bow).

Spec round on the engine requests of T14 and T13b (2026-12-02; CONTRACTS.md T13b request R-T13b-1, manager ruling 7),
one checker issue; checked against E-8.18, A-12, `04` 4.3 (including that round's new "User uptime outside
`simulated`" paragraph, which leaves R-T13b-1 to this document), CONTRACTS.md's T13b section and the provisional code
(`compile/conditions.rs` `decide`), and applied, none rejected:

- E-8.18: the on-time and period of a user uptime. A user's uptime is a fraction without a period; T13b's provisional
  rule is adopted as a Decision (UNVERIFIED, no source gives a cycle): the effect's default period with on-time
  u_e·period, else its stack duration D as the on-time and period D/u_e, else a 1 s cycle; the reasons follow
  E-8.18. No better-supported rule was found (an optional period input on the override, R-T13b-1's alternative, would
  be a model change and is left to the manager). E-8.18 also states k ∈ ℤ (a run can start inside an on-interval,
  needed for P(on at t) = u_e at every t), the grid conversion of φ, T_on and T_period, and 0 < u_e < 1; A-12 and G-17
  name the rule; new TV-08-33. EV is unchanged (it reads u_e only).

Tail round on R-T14-3 and R-T13b-4 (2026-12-02; CONTRACTS.md T14 request R-T14-3, T13b requests R-T13b-1 and
R-T13b-4, manager ruling 7), two checker issues; checked against `03` §9.7 (E-3.14, E-3.15, TV-03-41, recomputed with
`python3`: 20 × 50.5 = 1010.0 without the heavy, 2 × 50.5 + 6 × 50.5 = 404.0 with it), `04` §4.3 (class (c) cells,
"User uptime outside `simulated`", EC-04-100, TV-04-51), overview §6.2 and `compile/conditions.rs` `decide`; both
applied, none rejected:

- DoT detonation in EV. 08 had no EV rule for `03` §9.7 and listed none as an approximation, while E-3.15 now removes
  the own Heat procs of T-43 external Heat at a detonation (one proc: 1010.0 in EV against 404.0 in MC). Following the
  precedent of A-9 and G-15 (Xata's Whisper), EV does not produce the detonation: new A-14 and G-19; E-8.8 (external
  Heat), E-8.11, E-8.12 and the 4.3 tick paragraph point to A-14. Two directions beyond the checker's text were added
  to G-19: an own Heat episode stays live in EV after the detonation, so later joins let the detonated pool deal
  pulses past its t_exp at τ (EV high), and on status-capped targets EV loses detonated ticks to later replacement
  (EV low). Modelling the detonation in EV would be a model change and is left to the manager.
- The T-02 mode of an uptime in E-8.18 and E-8.9 step 4c. Both now say that u_e is the uptime the T-02 mode reads
  (`04` 4.3): a class (c) uptime, the default one or a user's, only under `simulated`, a class (u) buff's own uptime
  in every mode. The checker's text qualified only the user branch of E-8.18; the default branch (the Mecha mark's
  default uptime) had the same gap, so the qualification also stands on E-8.18's "a process exists only" sentence.
  TV-08-33 gained case (f): no process under `all_max` and `none` for the class (c) cases, a class (u) user uptime
  keeps its process.

Tail of the spec round on R-T14-3, R-T13b-1 and R-T13b-4 (2026-12-02), one checker issue; checked against `04` §3.2
(Vauban passive class (a)), §4.1 (target-state sub-conditions of class (u) buffs are class (a) and follow T-02), §4.3
"User uptime outside `simulated`" (first item: the uptime of a target state the engine does not simulate, Vauban's
incapacitated target included, also as the class (a) sub-condition of a class (u) buff; second item), §5.6 and
TV-04-51, and applied, none rejected:

- The mode qualification of E-8.9 step 4c and E-8.18 named only class (c) and class (u) uptimes, so a user's uptime on
  Vauban passive (a class (u) buff whose uptime is its class (a) target state) read as a class (u) uptime and kept its
  mixture and process under `all_max` and `none`, against `04`'s point masses. Step 4c now lists the uptimes that T-02
  governs as `04` 4.3 does and states the point mass; E-8.18's "process exists only" sentence and user branch refer to
  that list; §5.10 and A-12 take u_e as the T-02 mode reads it; TV-08-33 (f) gained the Vauban case (v = 0.25,
  u = 0.3; python3: `simulated` 1.075 and 1.16875, `all_max` 1.25 and 1.5625, `none` 1.00 and 1.00).

Spec round on the engine requests of T15a and T16 (2026-12-02; CONTRACTS.md T15a requests R-T15a-7 and R-T15a-12,
manager ruling 5 of "Rulings on T15a and T16", `docs/project/inputs/engine-triage-T15a-T16.json`), one checker issue;
checked against the requests, the triage and the merged code (`ev/kernel.rs` DoT registrations, `dyn_terms`, the
step-6 path; `ev/steady.rs` `evaluator_term`, `dyn_deltas`; `mc/sim.rs` schedule and `combo_gain`), and applied, none
rejected:

- The accepted EV approximations had no gap class, so E-8.24 could not name them. New G-20 (R-T15a-7: the seed's
  E[S·c·N] factorized over the TAU group; closed form of the gap and an example recomputed with `python3`: −0.86 %),
  G-21 (R-T15a-12 (a)), G-22 ((c)), G-23 ((d)) and G-24 ((e)); no formula changed. The formulas whose exactness they
  qualify point to them (section 5 introduction, E-8.9 steps 4a and 6, E-8.11, E-8.13, §5.10), as E-8.9 step 5 does
  for G-16. Beyond the checker's text: G-21 shows no EV-versus-MC gap, because MC builds its schedule and reads its
  melee chances from the same resolution; it is kept as a class because it is a documented departure from the game
  (the precedent of G-10). G-24 lies within A-7 (step 6 takes "every other factor at its expectation") but is listed
  on its own so that the deviation flag can name it.

Tail of the spec round on the engine requests of T15a and T16 (2026-12-02; CONTRACTS.md R-T15a-6 and R-T15a-12 (f),
`docs/project/inputs/engine-triage-T15a-T16.json`), four checker issues; checked against `04` E-4.9 (rewritten this
round), §4.1, §4.2, §5.12 and TV-04-52 to TV-04-54, `01` E-1.14, §4.16 and §9 note 13, `02` §4.1, E-2.2, E-2.3,
E-2.17 and EC-02-10, `07` §7.5 and §9.4, and the provisional code (`ev/cond_stacks.rs` `consume_single`,
`steady_stacks`; `ev/steady.rs` `trigger_per_period`), and applied, none rejected; the numbers were recomputed with
`python3` (TV-04-54: 1.000000 against 0.632121, 0.51 against 0.451188, 0.035676 against 0.035360; `01` §4.16:
0.325554 against 0.632121):

- E-8.15b `consume_on`: the single-stack use probability is the exact product of `04` E-4.9 `next_shot_after` over the
  trigger units since the previous use and within D, not the Poisson form. Beyond the checker's text it is scoped to a
  refresh stack used up by each use (next_shot, next_heavy): with no_refresh_while_active, or next_shots(k) with
  k > 1, a stack can outlive the previous use or keep an older expiry, so those take the E-8.15 chain.
- E-8.15 trigger units: per-unit success probabilities for every class (b) trigger of `04` E-4.9 (crit triggers per
  unit, on_status(any), on_fire, on_miss, on_melee_input, on_throw, on_melee_hit_count, count_within and
  hits_within without consumption, next_shot_after, the three conditions that are not units); the reset_on line and
  G-6 follow. Beyond the checker's text: p_i is read on the unit's existing instances (w_ι, T-41 f_a), since `04`
  E-4.9 weights each unit by its existence (TV-04-52 at f_a = 0.8) and on_hit = 1 would contradict the new on_miss
  line at f_a < 1; on_status(any) carries w_ι in its product.
- `01` E-1.14 `binary` (§9 note 13): §5.10, E-8.15 and E-8.9 step 1 give a multi-stack class (b) member of ST-2/ST-3
  the binary form; new G-25; the section 5 introduction and the §12 preface name it.
- G-22 cites `02` §4.1 "Multishot-generated pellets" and EC-02-10 for the pellets j ≥ 1, not `01` §4.8.

Second tail of the spec round on the T15a and T16 requests (2026-12-02; `docs/project/inputs/spec-tail-T15a-T16.json`),
four checker issues; checked against `04` §4.1, §4.2, E-4.8, E-4.9 and its Double Tap, Primary Frostbite, Primary
Blight, Conjunction Voltage, Cascadia Flare and Gotva Prime rows, `02` E-2.2, E-2.15 to E-2.18 and OQ-218, `03` §6.4,
the wiki pages `W:Cascadia_Flare`, `W:Arcane_Hot_Shot`, `W:Primary_Frostbite`, `W:Primary_Blight`,
`W:Conjunction_Voltage` and `W:Double_Tap` (fetched 2026-12-02), and the code (`ev/steady.rs` `trigger_per_period`,
`mc/sim.rs` `trigger_fires`, `ev/cond_stacks.rs` `reset_cycle_mean`); three applied, one rejected as proposed:

- on_status(s), rejected as proposed (every delivered proc one event): the disagreement holds (E-8.15 counted a unit
  once, E-8.15b took the proc rate λ_s through `04` E-4.9), but the sources count one event per damage instance, not
  per proc: `W:Cascadia_Flare` §Notes "Only one stack can be added per damage instance; applying multiple Heat status
  effects, such as via Multishot or Archon Vitality in a single hit will not generate multiple stacks",
  `W:Arcane_Hot_Shot` §Notes "stacks are created per infliction of Heat status, not per proc"; the "40 procs" of the
  Frostbite, Blight and Voltage pages does not address several procs in one instance, and `02` triggers once per
  instance in every other proc-triggered rule (Secondary Cryogenic, Archon Continuity and Vitality, Debilitate).
  Resolved in that direction instead: E-8.15's entry states the per-instance event with its sources and the form for a
  unit of several instances, and E-8.15b takes λ from those units, not from λ_s. `04` E-4.9's `on_status(s)` entry
  must read the same (named in this round's report). Whether the pellets of one multishot shot give a single stack
  (the page's "via Multishot … in a single hit") is a `hit_unit` question of `04`'s rows and is not settled here.
- reset_on = (on_miss, count): applied as proposed; new TV-08-34 (python3, exact fractions; a simulation of 2·10^6
  shots agrees: 4.0008 against 4).
- on_status(any): applied; beyond the checker's text, P(no delivered proc) takes the factorization that `04` E-4.9
  gives in this round (the k = 0 factor of on_plain_hit times 1 − P(k ≥ 1)·p_HM·h_ι), so that the two documents
  state one form, and its closed form (1 − π_any,ι)·H_SLA,ι for an instance with ς_i = 1, RAG = 0 and no immune type
  (checked: without a rolled proc no Impact triggers E-2.15, and Seeking Talons then fires with p_ST on a marked
  target), so that the common case needs no enumeration.
- count_within: applied as proposed; no number changes (Final Tap, Triple Tap and Sudden Justice have chance 1).

Third tail of the spec round on the T15a and T16 requests (2026-12-02; `docs/project/inputs/spec-issues-T15a-T16.json`),
two checker issues; checked against `04` §4.1 (hit units, the `input` definition), E-4.9 (`on_status(s)`,
`on_status(any)`, `on_melee_input`) and its Cascadia Flare row (now `hit_unit = shot`), `02` E-2.15 to E-2.18, `03`
§6.4 and the code (`ev/steady.rs` `trigger_per_period`, `ev/kernel.rs` shot triggers, `mc/sim.rs`
`instance_triggers`); one applied, one applied in part:

- on_status(s) on a unit of several instances: applied for `hit_unit = shot` as proposed (the π' pass, TV-08-35,
  python3 with an enumeration and a simulation). Rejected for `hit_unit = input`: `04` §4.1 counts one unit per input
  "whatever its number of strikes, extra hits or enemies hit", and `on_melee_input` (here and in `04` E-4.9) counts
  input starts only, so an input's extra hits are no units of their own and their procs count once, inside the input's
  unit (π_{s,e} unchanged there). The E-8.15 preamble states the extra-hit rule once; on_plain_hit follows it.
- on_status(any) h_ι and the closed form: applied as proposed, with `04` E-4.9's Seeking Talons remark on h_ι = 0
  (that entry already uses the new h_ι wording).

Tail after the third, of the spec round on the T15a and T16 requests (2026-12-02;
`docs/project/inputs/spec-tail2-T15a-T16.json`), two checker issues; checked against `04` §4.1 (the `shot` definition),
E-4.9 and E-4.21, `02` E-2.17 and E-2.18, `06` E-6.24 and E-6.25, 4.2 and E-8.2 here, the cached `W:Secondary_Enervate`
(L44-46, L80) and `W:Cascadia_Flare` (L33), and the code (`ev/steady.rs` `trigger_per_period`, `mc/sim.rs`
`instance_triggers`); both applied:

- E-8.15 hit units of child instances: applied. The π' pass neutralized extra hits only, so a shot unit still counted
  the Heat of its zero-delay explosion (one Cascadia Flare stack where `04` E-4.21's "one per AoE explosion" and the
  `shot` definition give two). Beyond the checker's text: the preamble names child projectiles and marks lingering ticks
  as a Decision (UNVERIFIED), cites `W:Secondary_Enervate` L46 ("AoE attacks always count as one hit") with L44-45,
  states the input case as "instead" (an input's children are its instances, not units), describes an input unit's proc
  events with its children, and notes that a neutral step keeps z° + z¹, so instances after the unit's last one never
  move π' (TV-08-35 has no children and is unchanged).
- A-6 and G-6, Encumber sharing between units of one proc event: applied, with A-6 worded as the assumption it is. The
  checker's size "about (c_enc/13)² per pair" holds only for its example: the exact pair gap (python3, matched to 5e-16
  by an enumeration of both instances' outcomes over random π, ρ and c_enc) is
  c_enc·(π_j − ρ_j)·(c_enc/13)·[ρ_i(1 − π_i) + (π_i − ρ_i)(1 − c_enc·π_i)/13], up to c_enc²/52 = 1.1e-3, about four
  times the example's 2.6e-4, when the earlier unit's own procs of s make it take the Encumber proc; G-6 gives the
  formula, the example and the bound.

Second tail of the spec round on the T15a and T16 requests, hit units of extra hits and child instances (2026-12-02),
one checker issue; checked against 4.1, 4.2, E-8.2, E-8.10, E-8.15 and E-8.17 here, `02` §1 and E-2.17, `04` §4.1,
E-4.9 and E-4.15, `06` E-6.24, the cached `W:Extra_Hit` (L156-159) and the provisional code (`ev/kernel.rs` `absorb`,
`mc/sim.rs` `trigger_fires`); applied:

- A-6, A-3 and G-6, the tie of a derived instance to its parent: applied. A derived instance (extra hit, Melee
  Duplicate copy) exists only with its parent, a copy only after a parent tier-1 crit, and an extra hit other than
  Xata's Whisper's has its parent's crit tier, while EV weights each instance or unit by its own w_ι (the E-8.2 pass,
  the E-8.10 siblings, the E-8.15 trigger units). The checker's numbers were recomputed with `python3` (exact
  fractions; the copy case also by a simulation of 10^6 strikes, 0.3598 against 0.36). Beyond the checker's text: (1)
  the children of a parent projectile that may not exist are tied the same way (`06` E-6.24: one per parent
  projectile, so those of pellet n of a random pellet count exist only with it; headshot-only children only for a
  parent that hits under T-41), so A-6, G-6, the E-8.2 w_ι line and E-8.10 name them; (2) A-6 says "independent of its
  parent's existence and crit tier", since the copy's tie on a certain parent runs through the crit tier only; (3) the
  tie lowers EV on the tied instance's own sibling terms (E-8.10: its parent counts with w, not 1; 0.1 against 0.2 in
  the presence example), so G-6 gives both directions, and notes that a copy under `on_plain_hit` or `on_big_crit`
  would correlate negatively (no `04` §5 effect has it); (4) G-6's "`simulated` T-02 only" now excepts the presence
  and sibling part, which applies in every mode; (5) E-8.2 (the pass and w_ι) and E-8.10 state the independence
  where the implementer reads it; (6) E-8.15's crit line now states `04` E-4.9's extra-hit rule (the parent's P for
  `on_crit` and `on_tier1_crit`, 0 for Xata's Whisper and for `on_big_crit`; in an input unit an extra hit adds
  nothing), which its "its own P" left to inference and contradicted for `on_big_crit`.

Spec round B (2026-12-02; `docs/project/inputs/spec-B-input.json`), five checker issues, checked against `04` §4.1,
E-4.9, E-4.15, E-4.21, TV-04-21 and TV-04-56 as revised in this round, `02` §1, E-2.17 and E-2.18, `03` §9.5 and §9.8,
`05` E-5.10 (the term s_pun·n_PUN), `07` E-7.20, overview §3.3, 4.1 and T-44, and the cached `W:Secondary_Enervate`
(L69); all applied:

- Secondary Enervate (open item 1 of the T15a/T16 rounds): E-8.15's chain runs over (h, b, f) on the crit-rolling
  instances of each unit, raises b at most once per grid time (f is kept across a reset inside that grid time) and
  gives extra-hit and expiring-Blast units no CC and no b step; the reset_on chain line no longer names Enervate;
  E-8.15b gives the stationary distribution at each position of the steady period. Recomputed with `python3` (power
  iteration of the per-position chain): shot units 1.607273, extra-hit position 1.507273, all-unit mean 1.557273;
  projectile 1.593797, explosion 1.572082, b raised per unit 1.563952; TV-04-21 1.279708, 1.531938, 1.831333. Beyond
  the checker's text: (1) every crit-dependent quantity of the instance is mixed over h, not E[c] only (P(k ≥ 1) =
  min(1, CC) of Hunter Munitions is not linear across CC = 1 either); (2) E-8.15b names CC̄_E,u as the mean crit
  chance and takes E[c] as the mixture, as `04` E-4.21 does (the proposed "use CC̄_E,u" would read E[c] at the mean,
  wrong with Vigilante); (3) the steady state is iterated over whole periods, because with several units per period a
  reset can fall at any position, so a renewal from one reset state at one position does not apply; (4) TV-04-56 (f)
  is cited beside (e).
- Procs of extra hits (open item 4): E-8.2 η, E-8.10, E-8.11 and `on_plain_hit` as proposed (the example, parent SC
  0.5 and c_enc 0.24: 1 − 0.24·0.5·0.88 = 0.8944, checked). Beyond the checker's text: E-8.11's ELE/GAS "+1" line now
  leaves the procs of extra hits out (`03` E-3.5: they pay no "+1"; only an Encumber proc can make an extra hit's
  ELE or GAS proc), through the π' pass of E-8.15, with a Decision for a group whose oldest proc is an extra hit's.
- Draw ids of the duplicated extra hit (open item 8): applied; the proposed example "dup/xh/tox/enc" is written
  "dup/xh/<source>/enc", since `04` defines no catalogue id for Toxic Lash (the existing "xata" is only an example);
  E-8.17 names the "dup/xh/" ids.
- T-44 and X⁰: applied; beyond the checker's text, 4.4's fresh state names the melee Incarnon form from t = 0, as
  overview 4.1 does, and the inputs row lists T-44 among the toggles read here.
- Flensing Spikes in ARM: applied with `05` E-5.10's own term s_pun·n_PUN (0.20 for Flensing Spikes, `04` §5.7), not
  a "[Flensing Spikes]" indicator. Beyond the checker's text: with s_pun > 0 the PUN group is part of ARM (step 1), so
  the crit factor is multiplied inside the n_PUN sum rather than as E[1 − DR]·E[c]; step 6 enumerates the crit tier
  conditional on that n_PUN; E-8.8's pulse factor is joint with n_PUN; and A-5 no longer claims that no tick-time
  factor reads PUN: a DoT tick or Blast host hit reads n_PUN at its landing time, which EV takes as independent of
  the seed's PUN-group factors at t_e (E-8.11; new gap class G-26, EV low, size not measured).

New ids: G-26. No test vector added or changed.

Spec round B, second pass (2026-12-02), three checker issues, checked against `03` §9.5, §9.8, §10.1 and TV-03-40,
`02` E-2.17b and E-2.18, `04` §4.1, §4.2, E-4.8, E-4.9, §5.3 (Burning Hate, Leaded Gas) and §5.12 (Reaver's Rapture,
Paris Incarnon Vicious Promise), `06` E-6.24 and the cached `W:Paris_Incarnon_Genesis` (L96-103); all applied:

- Debilitate seeds and the "+1" of extra hits: E-8.11 seeds a Primary Debilitate proc S_ι·(1 + F_ι) with no "+1",
  gives an extra hit no "+1", and v_e and the ELE/GAS "+1" line follow, as proposed. E-8.2 now defines the
  per-instance η_{s,ι} and m_{s,ι} (existence weight included, as E-8.11's R_s already read η_{s,ι}; v_e drops its
  separate w_ι, same value) and their Debilitate parts. Beyond the checker's text: (1) E-8.8's "+1" (o_k): an
  episode ignited by extra-hit or Debilitate Heat procs alone has none (`03` E-3.5, §10.1), with the ELE/GAS line's
  Decision for an event that also applies an ordinary proc; (2) m^deb = E[c]·η^deb also needs A-2 (c reads PUN and
  COL, the Debilitate count the combined types); (3) the Debilitate count's n_c ≥ 10 at t_e against the tick's
  factors of c at u is a two-time pair that step 4b does not cover: taken as independent, new gap G-27 (A-5);
  (4) TV-08-36 (python3: 63.106875; simulation 63.15).
- New `04` constructs in E-8.15: trigger_cond, on_full_burst_hit, DoT ticks as units, duration = none,
  uses_own_trigger and value_cap, as proposed, with these additions: the trigger_cond probability names its
  sources (E-8.4, E-8.5, step 4d) and is 1 at a Heat pulse unit; Heat pulses are tick units too (`03` E-3.7: the
  pulse is the episode's tick), with E-8.8's live-episode probability; uses_own_trigger takes the unit's success
  given the instance's existence and covers E-8.15b; value_cap also in E-8.15b and in the class (c) linear use
  (every value_cap row of `04` §5 is class (c)); 4.3 and E-8.18 say when MC applies a uses_own_trigger gain (at the
  unit's first hitting instance) and a tick unit's gain (after the tick). The shot-unit reading follows `04` §5.3's
  "every instance of the triggering shot".
- target_undamaged: E-8.9 step 4d, changed from the proposal: (1) the product runs over proc events, since child
  instances land on their own under T-41 (`06` E-6.24); (2) "a factor at its probability" would put a probability
  into the nonlinear CC and CDM and, with f_a < 1, ignore that U holds only when no earlier own proc exists:
  X = X_off + P_U·(X_on|σ0 − X_off|σ0) is exact under A-1 (TV-08-37: the independent mixture is +15.4 % on the
  second shot); (3) overguard: U = 1 throughout the overguard view (og_present; overguard damage does not count,
  L102-103), added to 4.5's og_present table; the EV TTK path (E-8.21) and the MC flag (6.2) are stated.

New ids: E-8.9 step 4d, gap G-27, symbols `ev_deb`, `ev_pi_ord`, `ev_undamaged`, TV-08-36, TV-08-37.
