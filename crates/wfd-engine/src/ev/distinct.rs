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
}
