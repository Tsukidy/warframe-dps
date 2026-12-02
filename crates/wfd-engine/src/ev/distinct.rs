//! The expected distinct-status count (08 E-8.10): `E[n] = Σ_s (1 − e^{−μ_s})` + externals (T-06, T-43); T-05
//! `weapon_types` and `manual` replace it; the sequential-pellet correction of 00 §4.2. Owner: T15a.
//!
//! The CO count of instance j of a shot is `n_j = n_ext + Σ_s [1{present_s(σ_S)} + (1 − 1{present_s(σ_S)})·a_{s,j}]`
//! with `a_{s,j} = 1 − z_{s,j}` from the forward pass of 08 E-8.2 over the earlier instances of the shot
//! ([`SiblingPass`]): each indicator is a single-group function, so a term that reads a status group through another
//! factor pairs the sibling part with that factor at 0 stacks (siblings' procs change no debuff, CD-04). The COL count
//! of Secondary Shiver and Shattering Frost is `n_COL,j = min(cap, N_pre + K_j)` with K_j the Cold procs of the earlier
//! instances in the E-8.3 form (TV-08-31).

use wfd_model::{N_ST, StatusType};

use crate::ev::dot::ProcCount;
use crate::ev::poisson::poisson_binomial;

/// The sibling part of instance j of a shot (08 E-8.10): `a_{s,j}`, the probability that an earlier instance of the
/// shot delivered s, and K_j, the Cold procs delivered before j.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Siblings {
    /// a_{s,j} = 1 − z_{s,j}.
    pub a: [f64; N_ST],
    /// K_j in the E-8.3 form.
    pub k_col: ProcCount,
    /// Σ_{j' < j} w_{j'}·E[N_s,j'] (the E-8.3 mean of the earlier instances' procs of s).
    pub eta: [f64; N_ST],
    /// The certain procs of s of the earlier instances.
    pub certain: [f64; N_ST],
}

impl Default for Siblings {
    /// The first instance of a shot: no sibling.
    fn default() -> Self {
        Siblings {
            a: [0.0; N_ST],
            k_col: ProcCount::ZERO,
            eta: [0.0; N_ST],
            certain: [0.0; N_ST],
        }
    }
}

impl Siblings {
    /// The procs of s of the earlier instances in the E-8.3 form (08 E-8.9 step 4b: the part of the seed's window
    /// W_g(t) inside its own shot, E-8.10).
    pub fn count(&self, s: StatusType) -> ProcCount {
        let i = s.index();
        ProcCount {
            certain: self.certain[i],
            eta: self.eta[i],
            z: 1.0 - self.a[i],
        }
    }
}

/// The forward pass of 08 E-8.2 over the instances of one proc event, in the order of 08 §4.2 (pellets, extra hits,
/// Melee Duplicate copies, zero-delay children): the running z_{s} = P(no instance so far delivered s), the event's
/// η, the certain procs and the Cold procs so far. Without Encumber `z ← z·(1 − w·A_s)` (02 E-2.18; the Encumber
/// coupling of E-2.17 enters through the mechanic's presence, taken as independent of the instance's own procs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiblingPass {
    /// z_s so far.
    pub z: [f64; N_ST],
    /// η_s so far (Σ w·E[N_s]).
    pub eta: [f64; N_ST],
    /// Certain procs so far (instances with w = 1 and A = 1).
    pub certain: [f64; N_ST],
}

impl Default for SiblingPass {
    fn default() -> Self {
        SiblingPass {
            z: [1.0; N_ST],
            eta: [0.0; N_ST],
            certain: [0.0; N_ST],
        }
    }
}

impl SiblingPass {
    /// The sibling part the next instance sees.
    pub fn siblings(&self) -> Siblings {
        let mut a = [0.0; N_ST];
        for (x, z) in a.iter_mut().zip(self.z) {
            *x = 1.0 - z;
        }
        let i = StatusType::COL.index();
        Siblings {
            a,
            k_col: ProcCount {
                certain: self.certain[i],
                eta: self.eta[i],
                z: self.z[i],
            },
            eta: self.eta,
            certain: self.certain,
        }
    }

    /// Adds one instance with existence weight `w`, per-status presence `presence` (A_s: ≥ 1 delivered proc), expected
    /// procs `eta` (E[N_s] given that it exists) and certain procs `certain` (counted only when `w` = 1).
    pub fn add(
        &mut self,
        w: f64,
        presence: &[f64; N_ST],
        eta: &[f64; N_ST],
        certain: &[f64; N_ST],
    ) {
        for s in 0..N_ST {
            self.z[s] *= 1.0 - w * presence[s];
            self.eta[s] += w * eta[s];
            if w >= 1.0 && presence[s] >= 1.0 {
                self.certain[s] += certain[s];
            }
        }
    }

    /// π_s of the event so far (`1 − z_s`, 08 E-8.2).
    pub fn pi(&self) -> [f64; N_ST] {
        let mut out = [0.0; N_ST];
        for (o, z) in out.iter_mut().zip(self.z) {
            *o = 1.0 - z;
        }
        out
    }
}

/// The count groups of 08 E-8.9 step 2 / 03 E-3.12: one per status type, KND and LIF merged (exclusive, so n ≤ 17).
/// `group_of(KND) == group_of(LIF)`.
pub fn group_of(s: StatusType) -> usize {
    match s {
        StatusType::LIF => StatusType::KND.index(),
        _ => s.index(),
    }
}

/// The presence of each count group before the shot (P(present_g(σ_S)) from the live counts), with KND and LIF merged
/// as `1 − (1 − P_KND)·(1 − P_LIF)` (08 §5.3 KND, LIF row).
pub fn group_presence(present: &[f64; N_ST]) -> [f64; N_ST] {
    let mut out = *present;
    let k = StatusType::KND.index();
    let l = StatusType::LIF.index();
    out[k] = 1.0 - (1.0 - present[k]) * (1.0 - present[l]);
    out[l] = 0.0;
    out
}

/// The probability that the sibling-extended indicator of group g is 1 for instance j: `P_g + (1 − P_g)·a_{g,j}` (KND
/// and LIF merged like [`group_presence`]).
pub fn indicator(present_g: f64, a: &Siblings, g: usize) -> f64 {
    let a_g = if g == StatusType::KND.index() {
        let l = StatusType::LIF.index();
        1.0 - (1.0 - a.a[g]) * (1.0 - a.a[l])
    } else {
        a.a[g]
    };
    present_g + (1.0 - present_g) * a_g
}

/// 08 E-8.10: `E[n_j] = n_ext + Σ_{groups without external stacks} [P_g + (1 − P_g)·a_{g,j}]` with T-05 = expected.
/// `present` is the group presence before the shot ([`group_presence`]); `external` marks the types with external
/// stacks (counted in `n_ext`, not through their indicator).
pub fn expected_n(present: &[f64; N_ST], sib: &Siblings, external: &[bool; N_ST]) -> f64 {
    let mut n = 0.0;
    for g in 0..N_ST {
        if g == StatusType::LIF.index() {
            continue;
        }
        if external[g] || (g == StatusType::KND.index() && external[StatusType::LIF.index()]) {
            n += 1.0;
        } else {
            n += indicator(present[g], sib, g);
        }
    }
    n
}

/// The law of the distinct count n_j as a Poisson-binomial over the group indicators (08 E-8.9 step 4a): `out[r] =
/// P(n_j = r)` (external groups count 1). For predicates on n itself (Spiteful Defilement n < 3, `StateVar::Distinct*`).
pub fn distinct_law(
    present: &[f64; N_ST],
    sib: &Siblings,
    external: &[bool; N_ST],
) -> smallvec::SmallVec<[f64; 18]> {
    let mut ps: smallvec::SmallVec<[f64; 18]> = smallvec::SmallVec::new();
    for g in 0..N_ST {
        if g == StatusType::LIF.index() {
            continue;
        }
        let ext =
            external[g] || (g == StatusType::KND.index() && external[StatusType::LIF.index()]);
        ps.push(if ext {
            1.0
        } else {
            indicator(present[g], sib, g)
        });
    }
    poisson_binomial(&ps)
}

/// The delivered presence `A_s` and the expected count `E[N_s]` of the rolled and forced procs of one instance with
/// status chance `sc` (SC_r, or b·SC_r of a merged beam tick), proc weights `w` and forced procs `forced` (02 E-2.12 to
/// E-2.14): `N = floor(SC) + Bernoulli(frac(SC))` procs each of type s with probability w_s, so `E[N_s] = SC·w_s + φ_s`
/// and `A_s = 1 − Γ(1 − w_s)` with `Γ(z) = (1 − f)·z^n + f·z^{n+1}`; a forced proc makes `A_s = 1`. `immune` and `rag`
/// (IMP not delivered on a ragdolled target, weights not renormalized, 02 E-2.13) remove deliveries; `status_ok` false
/// (ς = 0) removes every proc.
pub fn own_procs(
    sc: f64,
    w: &[f64; N_ST],
    forced: &[f64; N_ST],
    immune: wfd_model::StatusSet,
    rag: bool,
    status_ok: bool,
) -> ([f64; N_ST], [f64; N_ST]) {
    let mut a = [0.0; N_ST];
    let mut eta = [0.0; N_ST];
    if !status_ok {
        return (a, eta);
    }
    let sc = sc.max(0.0);
    let n = sc.floor();
    let f = sc - n;
    for s in StatusType::ALL {
        let i = s.index();
        if immune.has(*s) || (rag && *s == StatusType::IMP) {
            continue;
        }
        let gamma = |z: f64| (1.0 - f) * libm::pow(z, n) + f * libm::pow(z, n + 1.0);
        let rolled = if w[i] > 0.0 {
            1.0 - gamma(1.0 - w[i])
        } else {
            0.0
        };
        a[i] = if forced[i] >= 1.0 { 1.0 } else { rolled };
        eta[i] = sc * w[i] + forced[i];
    }
    (a, eta)
}

/// P(the instance delivers no proc of its own) (02 E-2.17 `1 − π_any`; 08 E-8.15 `on_plain_hit`): 0 with a delivered
/// forced proc, else `Γ(1 − Σ_{delivered s} w_s)` with `Γ(z) = (1 − f)·z^n + f·z^{n+1}` over the rolled procs (the
/// weights of undelivered types are not renormalized, 02 E-2.13); 1 when ς = 0.
pub fn own_no_proc(
    sc: f64,
    w: &[f64; N_ST],
    forced: &[f64; N_ST],
    immune: wfd_model::StatusSet,
    rag: bool,
    status_ok: bool,
) -> f64 {
    if !status_ok {
        return 1.0;
    }
    let delivered = |s: StatusType| !immune.has(s) && !(rag && s == StatusType::IMP);
    if StatusType::ALL
        .iter()
        .any(|s| delivered(*s) && forced[s.index()] >= 1.0)
    {
        return 0.0;
    }
    let sum: f64 = StatusType::ALL
        .iter()
        .filter(|s| delivered(**s))
        .map(|s| w[s.index()])
        .sum();
    let sc = sc.max(0.0);
    let n = sc.floor();
    let f = sc - n;
    let z = (1.0 - sum).clamp(0.0, 1.0);
    (1.0 - f) * libm::pow(z, n) + f * libm::pow(z, n + 1.0)
}

/// One instance of a proc event for 02 E-2.17 (Secondary Encumber), in the order of 08 §4.2: each pellet followed by
/// its extra hits and its Melee Duplicate copy, then the zero-delay children with their extra hits. Addition of T15b.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EncInstance {
    /// w_ι: its existence probability (08 E-8.2; T-41, frac(MS), p_dup·P(parent k = 1)).
    pub w: f64,
    /// a_enc,i = c_enc·π_any,i (02 E-2.17; 1 × c_enc for an extra hit with a delivered forced proc).
    pub a: f64,
    /// The earlier instance whose existence this one's implies (its parent: the pellet of an extra hit or a copy, the
    /// parent projectile of a headshot-only child); `None` for a pellet, a merged tick or an ordinary child.
    pub parent: Option<usize>,
}

/// 02 E-2.17 over the instances of one proc event: `e_i = a_enc,i·Π_{i' before i}(1 − w_i'·a_enc,i')`, the probability
/// that the event's Encumber proc lands on i given that i exists, and `P_enc,e = 1 − Π_i (1 − w_i·a_enc,i)`. w_i' of
/// an earlier instance is its existence given that i exists: 1 for i's parent chain (a derived instance or a
/// headshot-only child exists only with its parent) and for the extra hits of that parent before i, otherwise its own
/// w (taken as independent of i's existence, 08 A-6, G-6). The text names the conditional w_i' "given that i exists"
/// with 08 E-8.2's w_ι; open item 02 E-2.17 (docs/project/open-items.md §17) proposes exactly this reading (CONTRACTS.md
/// "T15b"). Addition of T15b.
pub fn encumber_pass(inst: &[EncInstance]) -> (smallvec::SmallVec<[f64; 8]>, f64) {
    let mut e = smallvec::SmallVec::new();
    let ancestors = |i: usize| -> smallvec::SmallVec<[usize; 4]> {
        let mut out = smallvec::SmallVec::new();
        let mut cur = inst[i].parent;
        while let Some(p) = cur {
            if out.contains(&p) {
                break;
            }
            out.push(p);
            cur = inst.get(p).and_then(|x| x.parent);
        }
        out
    };
    for i in 0..inst.len() {
        let anc = ancestors(i);
        let mut free = 1.0;
        for (j, x) in inst.iter().enumerate().take(i) {
            // The parent chain and the parent's own extra hits before i exist whenever i does.
            let tied = anc.contains(&j) || x.parent.is_some_and(|p| anc.contains(&p) && x.a > 0.0);
            let w = if tied { 1.0 } else { x.w.clamp(0.0, 1.0) };
            free *= 1.0 - w * x.a;
        }
        e.push(inst[i].a * free);
    }
    let p: f64 = 1.0
        - inst
            .iter()
            .map(|x| 1.0 - x.w.clamp(0.0, 1.0) * x.a)
            .product::<f64>();
    (e, p)
}

/// One step of the forward pass of 08 E-8.2 for status s: an instance with existence w, `y0 = H_s·qnD_s` (no own s and
/// no delivered status), `y1 = H_s·(q0_s − qnD_s)` (no own s but some delivered status) and `d_s` (1 when a proc of s
/// added by Encumber would be delivered: s in ENC13 and not immune). Addition of T15b.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassStep {
    /// w_ι.
    pub w: f64,
    /// y0_ι.
    pub y0: f64,
    /// y1_ι.
    pub y1: f64,
    /// d_s of the instance.
    pub d_s: f64,
}

/// The forward pass of 08 E-8.2 with the event's single Encumber proc (02 E-2.17): the state (z°, z¹) = P(no proc of s
/// delivered so far, and the Encumber proc still unused / already used on another type), start (1, 0), each step
/// updated from the values before it:
/// `z° ← (1 − w)·z° + w·z°·(y0 + y1·(1 − c_enc))`, `z¹ ← (1 − w)·z¹ + w·(z°·y1·c_enc·(1 − d_s/13) + z¹·(y0 + y1))`.
/// `1 − (z° + z¹)` after the last step is π_{s,e}; with the steps of the instances outside a trigger unit made neutral
/// (y0 = 1 − π_any, y1 = π_any, d_s = 0) it is the π'_{s,e} of 08 E-8.15 (TV-08-35). Addition of T15b.
pub fn encumber_presence_pass(steps: &[PassStep], c_enc: f64) -> (f64, f64) {
    let enc13 = f64::from(crate::spec_constants::ENCUMBER_TYPES);
    let (mut z0, mut z1) = (1.0, 0.0);
    for s in steps {
        let w = s.w.clamp(0.0, 1.0);
        let n0 = (1.0 - w) * z0 + w * z0 * (s.y0 + s.y1 * (1.0 - c_enc));
        let n1 =
            (1.0 - w) * z1 + w * (z0 * s.y1 * c_enc * (1.0 - s.d_s / enc13) + z1 * (s.y0 + s.y1));
        z0 = n0;
        z1 = n1;
    }
    (z0, z1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    #[test]
    fn tv_04_08_sequential_pellets() {
        // Fresh target, SC 0.5, two types with w = (0.25, 0.75), MS 2.6 (pellets 0, 1 certain, pellet 2 weight 0.6),
        // b_co 0.8, B' = B_ref = 100, A = 1.65: A_s per pellet 0.125, 0.375; E[n_1] 0.5, E[n_2] 0.84375; Σ w·E[C]
        // 0.805; Σ w·E[Y] 769.5.
        let mut w = [0.0; N_ST];
        w[StatusType::IMP.index()] = 0.25;
        w[StatusType::SLA.index()] = 0.75;
        let (a, eta) = own_procs(
            0.5,
            &w,
            &[0.0; N_ST],
            wfd_model::StatusSet::empty(),
            false,
            true,
        );
        assert!(close(a[StatusType::IMP.index()], 0.125, 1e-15));
        assert!(close(a[StatusType::SLA.index()], 0.375, 1e-15));
        let present = [0.0; N_ST];
        let ext = [false; N_ST];
        let mut pass = SiblingPass::default();
        let weights = [1.0, 1.0, 0.6];
        let mut e_n = [0.0; 3];
        for (j, wj) in weights.iter().enumerate() {
            e_n[j] = expected_n(&present, &pass.siblings(), &ext);
            pass.add(*wj, &a, &eta, &[0.0; N_ST]);
        }
        assert!(close(e_n[0], 0.0, 1e-15));
        assert!(close(e_n[1], 0.5, 1e-15));
        assert!(close(e_n[2], 0.84375, 1e-15));
        let e_c: f64 = weights.iter().zip(e_n).map(|(w, n)| w * 0.8 * n).sum();
        assert!(close(e_c, 0.805, 1e-14));
        let e_y: f64 = weights
            .iter()
            .zip(e_n)
            .map(|(w, n)| w * (265.0 + 100.0 * 0.8 * n))
            .sum();
        assert!(close(e_y, 769.5, 1e-14));
    }

    #[test]
    fn distinct_law_matches_the_mean() {
        let mut present = [0.0; N_ST];
        present[StatusType::VIR.index()] = 0.7;
        present[StatusType::SLA.index()] = 0.5;
        let mut sib = Siblings::default();
        sib.a[StatusType::TOX.index()] = 0.3;
        let ext = [false; N_ST];
        let law = distinct_law(&present, &sib, &ext);
        let mean: f64 = law.iter().enumerate().map(|(r, p)| r as f64 * p).sum();
        assert!(close(mean, expected_n(&present, &sib, &ext), 1e-14));
        assert!(close(mean, 1.5, 1e-14));
    }

    #[test]
    fn tv_02_12_encumber_over_extra_hits_and_copies() {
        // 02 TV-02-12, the rows of extra hits and Melee Duplicate copies (c_enc 0.24):
        // pellet SC 0.3 (a 0.072) and its Toxic Lash extra hit with a delivered forced TOX (a 0.24): P_enc 0.29472,
        // e_pellet 0.072, e_extra 0.22272 (without the extra hit 0.072);
        let one = [
            EncInstance {
                w: 1.0,
                a: 0.072,
                parent: None,
            },
            EncInstance {
                w: 1.0,
                a: 0.24,
                parent: Some(0),
            },
        ];
        let (e, p) = encumber_pass(&one);
        assert!(
            close(p, 0.29472, 1e-15) && close(e[0], 0.072, 1e-15) && close(e[1], 0.22272, 1e-15)
        );
        assert!(close(encumber_pass(&one[..1]).1, 0.072, 1e-15));
        // two pellets, each with that extra hit: e 0.072, 0.22272, 0.05078016, 0.1570799616; P_enc 0.5025801216;
        let two = [
            EncInstance {
                w: 1.0,
                a: 0.072,
                parent: None,
            },
            EncInstance {
                w: 1.0,
                a: 0.24,
                parent: Some(0),
            },
            EncInstance {
                w: 1.0,
                a: 0.072,
                parent: None,
            },
            EncInstance {
                w: 1.0,
                a: 0.24,
                parent: Some(2),
            },
        ];
        let (e, p) = encumber_pass(&two);
        for (x, want) in e.iter().zip([0.072, 0.22272, 0.05078016, 0.1570799616]) {
            assert!(close(*x, want, 1e-15), "{x} {want}");
        }
        assert!(close(p, 0.5025801216, 1e-15));
        // a melee hit (SC 0.5, a 0.12) with a Melee Duplicate copy that exists with w = 1 × 0.5: P_enc 0.1728, e_hit
        // 0.12, e_copy 0.1056 given that it exists, 0.0528 per hit.
        let dup = [
            EncInstance {
                w: 1.0,
                a: 0.12,
                parent: None,
            },
            EncInstance {
                w: 0.5,
                a: 0.12,
                parent: Some(0),
            },
        ];
        let (e, p) = encumber_pass(&dup);
        assert!(close(p, 0.1728, 1e-15) && close(e[0], 0.12, 1e-15));
        assert!(close(e[1], 0.1056, 1e-15) && close(dup[1].w * e[1], 0.0528, 1e-15));
    }

    #[test]
    fn tv_08_35_on_status_shot_unit_with_extra_hits() {
        // 08 TV-08-35: two pellets (SC 0.5, w_TOX 0.2: y0 0.5, y1 0.4), each followed by a Toxic Lash extra hit (a
        // neutral step of the π' pass: y0 0, y1 1, d_s 0); c_enc 0.24, d_TOX 1. (z°, z¹) after each step: (0.804,
        // 0.0886154), (0.61104, 0.2815754), (0.4912762, 0.3075654), (0.3733699, 0.4254717); π' 0.2011584
        // (4086031/20312500); successes per shot 2.2011584 (the two extra-hit units with w·A_TOX = 1). Without Encumber
        // 1 − 0.9² = 0.19; the rejected pass that skips the extra hits gives 0.2025834.
        let pellet = PassStep {
            w: 1.0,
            y0: 0.5,
            y1: 0.4,
            d_s: 1.0,
        };
        let xh = PassStep {
            w: 1.0,
            y0: 0.0,
            y1: 1.0,
            d_s: 0.0,
        };
        let steps = [pellet, xh, pellet, xh];
        let want = [
            (0.804, 0.0886154),
            (0.61104, 0.2815754),
            (0.4912762, 0.3075654),
            (0.3733699, 0.4254717),
        ];
        for (k, (a, b)) in want.iter().enumerate() {
            let (z0, z1) = encumber_presence_pass(&steps[..=k], 0.24);
            assert!(
                (z0 - a).abs() < 5e-8 && (z1 - b).abs() < 5e-8,
                "{k}: {z0} {z1}"
            );
        }
        let (z0, z1) = encumber_presence_pass(&steps, 0.24);
        let pi = 1.0 - z0 - z1;
        assert!(close(pi, 4086031.0 / 20312500.0, 1e-14), "{pi}");
        assert!((pi - 0.2011584).abs() < 5e-8);
        assert!((pi + 2.0 - 2.2011584).abs() < 5e-8);
        let (a, b) = encumber_presence_pass(&steps, 0.0);
        assert!(close(1.0 - a - b, 0.19, 1e-15));
        let (a, b) = encumber_presence_pass(&[pellet, pellet], 0.24);
        assert!((1.0 - a - b - 0.2025834).abs() < 5e-8);
    }
}
