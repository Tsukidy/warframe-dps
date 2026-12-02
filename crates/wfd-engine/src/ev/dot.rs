//! Expected DoT damage per proc (08 E-8.11): ticks at their landing times with the target state then (CD-05), cap
//! survival R_s(e, u), the ELE/GAS "+1" per tick group, Blast host hits per A-9. Owner: T15a.
//!
//! A DoT registration ([`DotTerm`]) keeps the seed of its procs split into the part that no tick-time factor reads and
//! one term per status group whose presence indicator at t_e (the CO count of the seed, E-8.10) a tick reads again at
//! u (Viral, Magnetic, Corrosive and Heat through ARM): the two-time expectation of 08 E-8.9 step 4b,
//! `E[1{present_g(t)}·f_g(u)] = E[f_g(u)] − P(no proc in W_g(t))·E[f_g(u) | no proc in W_g(t)]`, is formed by the caller
//! that knows the events (the steady period here, the window walk in T15b) through [`DotTerm::tick`].

use smallvec::SmallVec;
use wfd_model::StatusType;

use crate::ev::poisson::LiveCount;
use crate::status::CAP_UNBOUNDED;

/// The E-8.3 form of a proc count without a cap: certain part, mean of the rest, probability that the rest is 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProcCount {
    /// Certain procs.
    pub certain: f64,
    /// Mean of every proc (certain included).
    pub eta: f64,
    /// Probability of zero procs of the random part (read when `certain` is 0).
    pub z: f64,
}

impl ProcCount {
    /// No procs.
    pub const ZERO: ProcCount = ProcCount {
        certain: 0.0,
        eta: 0.0,
        z: 1.0,
    };

    /// A Poisson count of mean η (π = 1 − e^{−η}).
    pub fn poisson(eta: f64) -> ProcCount {
        ProcCount {
            certain: 0.0,
            eta,
            z: libm::exp(-eta),
        }
    }

    /// The sum of independent counts: certain parts and means add, zero probabilities multiply.
    pub fn plus(self, o: ProcCount) -> ProcCount {
        ProcCount {
            certain: self.certain + o.certain,
            eta: self.eta + o.eta,
            z: self.z * o.z,
        }
    }

    /// As an uncapped [`LiveCount`].
    pub fn live(&self) -> LiveCount {
        LiveCount {
            certain: self.certain.round().max(0.0) as u32,
            mu: (self.eta - self.certain).max(0.0),
            z: self.z,
            n_ext: 0,
            cap: CAP_UNBOUNDED,
        }
    }
}

/// 08 E-8.11: `η_ι·R_s(ι, u) = Σ_{r ≥ 0} P(N_ι ≥ r + 1)·P(X_ι(u) ≤ cap − 1 − r)`, the expected procs of instance ι
/// still live at u, with N_ι the instance's own procs and X_ι(u) the later procs of s (the later instances of its event
/// and the later events before u), both in the E-8.3 form. `cap` = [`CAP_UNBOUNDED`]: η_ι (R = 1).
pub fn surviving(own: ProcCount, later: ProcCount, cap: u8) -> f64 {
    if cap == CAP_UNBOUNDED {
        return own.eta;
    }
    let cap = u32::from(cap);
    let n = own.live();
    let x = later.live();
    // P(N ≥ r + 1) for r < cap and P(X ≤ j) for j < cap.
    let mut p_n = vec![0.0; cap as usize + 1];
    n.for_each(|k, p| {
        let k = k.min(cap) as usize;
        p_n[k] += p;
    });
    let mut p_x = vec![0.0; cap as usize];
    x.for_each(|k, p| {
        if (k as usize) < p_x.len() {
            p_x[k as usize] += p;
        }
    });
    // Tails and cumulative sums.
    let mut ge = vec![0.0; cap as usize + 1]; // ge[r] = P(N ≥ r)
    let mut acc = 0.0;
    for r in (0..=cap as usize).rev() {
        acc += p_n[r];
        ge[r] = acc;
    }
    let mut cdf = vec![0.0; cap as usize]; // cdf[j] = P(X ≤ j)
    let mut c = 0.0;
    for j in 0..cap as usize {
        c += p_x[j];
        cdf[j] = c;
    }
    (0..cap as usize)
        .map(|r| ge[r + 1] * cdf[cap as usize - 1 - r])
        .sum()
}

/// One DoT registration of an instance (08 E-8.11; engine.md §7.3): the expected weapon-side tick of its procs of
/// `status`, `E[(S·X·m + a·X·η)]`, split by the groups a tick reads again ([`DotTerm::tick`]).
#[derive(Debug, Clone, PartialEq)]
pub struct DotTerm {
    /// The status (SLA, TOX, ELE, GAS).
    pub status: StatusType,
    /// The proc time t_e (s).
    pub t: f64,
    /// N_s ticks.
    pub ticks: u32,
    /// δ_s, the first-tick delay (1 for SLA and TOX, 0 for ELE and GAS: tick 0 in P4c).
    pub delta: f64,
    /// The instance's own procs of s (E-8.3 form; survival).
    pub own: ProcCount,
    /// The weapon-side value of the procs' ticks whose groups no tick reads again: `X·E[S'·c·N] + a·X·η` (S' the seed
    /// with the two-time indicators at their full value 1, so the [`DotTerm::tt`] terms are subtracted in
    /// [`DotTerm::tick`]).
    pub base: f64,
    /// Per two-time group g: `(g, coef, p0)` with coef = `b_g·X·E[c·N]` (the CO term of the seed for g, already counted
    /// in `base` as if present) and p0 = P(the seed saw g absent) (E-8.9 step 4b; 0 when a certain proc made it
    /// present).
    pub tt: SmallVec<[(StatusType, f64, f64); 4]>,
    /// The "+1" belongs to one tick group per landing point (ELE, GAS; 03 E-3.5), not to each proc: the caller adds
    /// `a·X̄·presence` per group (E-8.11) and `base` holds no "+1" for these statuses; this is `a·X` of the procs.
    pub group_plus_one: f64,
    /// The procs of s of the later instances of the same event (08 E-8.11: they count in X_ι(u) for the survival of
    /// these procs under a cap); filled by `ev::kernel::event`.
    pub later: ProcCount,
    /// The weight the registration carries (1 at the instance; × its existence weight in an event): the share of the
    /// "+1" group presence (`group_plus_one`) and of the proc counts the caller attributes to it.
    pub weight: f64,
    /// Per two-time group g of [`DotTerm::tt`]: the procs of g of the earlier instances of the seed's shot (E-8.3 form),
    /// the part of W_g(t_e) inside the shot (08 E-8.9 step 4b, E-8.10), which the caller's conditional state at a tick
    /// leaves out together with the earlier events within D_g.
    pub sib: SmallVec<[(StatusType, ProcCount); 3]>,
    /// The unit the procs belong to: 0 the event's own attack, k ≥ 1 its zero-delay child k − 1
    /// (`ev::kernel::event_unit`; 08 E-8.14 credits a unit with its own procs' DoT).
    pub owner: u8,
}

impl DotTerm {
    /// The registration with its weights multiplied by `k` (an existence weight, a RAG branch weight): `base` and the
    /// two-time coefficients scale, the proc counts of the survival stay conditional on the instance.
    pub fn scaled(&self, k: f64) -> DotTerm {
        let mut d = self.clone();
        d.base *= k;
        for t in &mut d.tt {
            t.1 *= k;
        }
        d.group_plus_one *= k;
        d.weight *= k;
        d
    }

    /// `η_ι·R_s(ι, u)/η_ι`: the survival of these procs at a tick whose later procs of other events are `others`
    /// (08 E-8.11), 1 without a cap.
    pub fn survival(&self, others: ProcCount, cap: u8) -> f64 {
        if cap == CAP_UNBOUNDED || self.own.eta <= 0.0 {
            return 1.0;
        }
        surviving(self.own, self.later.plus(others), cap) / self.own.eta
    }

    /// The expected weapon-side tick at u times the tick-time enemy factor, `E[(S·X·m + a·X·η)·F_s(u)]` (before
    /// survival): `(base)·E[F] − Σ_g coef_g·p0_g·E[F | no proc of g in W_g(t_e)]` where `f` is E[F_s(u)] and `f_cond(g)`
    /// the conditional expectation (E-8.9 step 4b). Without two-time terms it is `base·E[F]`.
    pub fn tick(&self, f: f64, f_cond: &dyn Fn(StatusType) -> f64) -> f64 {
        let mut v = self.base * f;
        for (g, coef, p0) in &self.tt {
            if *p0 > 0.0 && *coef != 0.0 {
                v -= coef * p0 * f_cond(*g);
            }
        }
        v
    }
}

/// Little's law (08 §5.7) for a continuous Poisson proc stream of rate λ (one proc per event): the survival of tick m
/// of a proc, `R(m) = P(Poisson(λ·(δ + m)) ≤ cap − 1)` (TV-08-10).
pub fn stream_survival(rate: f64, delta: f64, m: u32, cap: u8) -> f64 {
    if cap == CAP_UNBOUNDED {
        return 1.0;
    }
    let x = ProcCount::poisson(rate * (delta + f64::from(m)));
    surviving(
        ProcCount {
            certain: 1.0,
            eta: 1.0,
            z: 0.0,
        },
        x,
        cap,
    )
}

/// Stage adapter `dot_survival` (08 E-8.11, Little's law of §5.7; T15a, CONTRACTS.md "T15a"). Two forms:
/// `{ rate, delta, ticks, cap?, tick? }` (a continuous Poisson stream, one proc per event) → `{ survival: [R(m)],
/// ticks_per_proc, dps_dot }` (`dps_dot` = λ·tick·Σ R); `{ cap, instances: [[η, π, c?] …], later?: [η, π, c?] }` (one
/// event's instances in order, an optional later event before u) → `{ eta_r: [η_ι·R_s(ι, u)], eta_r_sum }`.
pub fn stage_dot_survival(
    v: &serde_json::Value,
) -> Result<serde_json::Value, crate::stage_registry::StageError> {
    use crate::stage_registry::{as_num, bad, num, num_or, only};
    use serde_json::json;
    only(
        v,
        "dot_survival",
        &[
            "rate",
            "delta",
            "ticks",
            "cap",
            "tick",
            "instances",
            "later",
        ],
    )?;
    let cap = match v.get("cap") {
        None | Some(serde_json::Value::Null) => CAP_UNBOUNDED,
        Some(x) => u8::try_from(as_num(x, "cap")? as u64).map_err(|_| bad("cap: out of range"))?,
    };
    let count = |e: &serde_json::Value| -> Result<ProcCount, crate::stage_registry::StageError> {
        let a = e.as_array().ok_or_else(|| bad("[η, π, c?] expected"))?;
        let eta = as_num(a.first().ok_or_else(|| bad("η"))?, "η")?;
        let pi = as_num(a.get(1).ok_or_else(|| bad("π"))?, "π")?;
        let c = match a.get(2) {
            Some(x) => as_num(x, "c")?,
            None => 0.0,
        };
        Ok(ProcCount {
            certain: c,
            eta,
            z: 1.0 - pi,
        })
    };
    if let Some(list) = v.get("instances") {
        let list = list.as_array().ok_or_else(|| bad("instances: a list"))?;
        let inst: Vec<ProcCount> = list.iter().map(count).collect::<Result<_, _>>()?;
        let later = match v.get("later") {
            Some(e) => count(e)?,
            None => ProcCount::ZERO,
        };
        let mut out = Vec::with_capacity(inst.len());
        for i in 0..inst.len() {
            let mut x = later;
            for o in &inst[i + 1..] {
                x = x.plus(*o);
            }
            out.push(surviving(inst[i], x, cap));
        }
        let sum: f64 = out.iter().sum();
        return Ok(json!({ "eta_r": out, "eta_r_sum": sum }));
    }
    let rate = num(v, "rate")?;
    let delta = num_or(v, "delta", 1.0)?;
    let ticks = num(v, "ticks")? as u32;
    let tick = num_or(v, "tick", 1.0)?;
    let surv: Vec<f64> = (0..ticks)
        .map(|m| stream_survival(rate, delta, m, cap))
        .collect();
    let per: f64 = surv.iter().sum();
    Ok(json!({ "survival": surv, "ticks_per_proc": per, "dps_dot": rate * tick * per }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    #[test]
    fn tv_08_10_little_law_under_a_cap() {
        let want = [
            0.857123460,
            0.433470120,
            0.151203883,
            0.042380112,
            0.010336051,
            0.002291791,
        ];
        let mut sum = 0.0;
        for (m, w) in want.iter().enumerate() {
            let r = stream_survival(2.0, 1.0, m as u32, 4);
            assert!((r - w).abs() < 5e-10, "m = {m}: {r}");
            sum += r;
        }
        assert!(close(sum, 1.4968054175, 5e-10));
        assert!(close(2.0 * 100.0 * sum, 299.3610835, 5e-10));
        let unc: f64 = (0..6)
            .map(|m| stream_survival(2.0, 1.0, m, CAP_UNBOUNDED))
            .sum();
        assert!(close(2.0 * 100.0 * unc, 1200.0, 1e-15));
    }

    #[test]
    fn tv_08_24_survival_inside_one_event() {
        let p = ProcCount::poisson(1.0);
        let no_later = [
            surviving(p, p.plus(p), 4),
            surviving(p, p, 4),
            surviving(p, ProcCount::ZERO, 4),
        ];
        for (x, w) in no_later
            .iter()
            .zip([0.7557836979, 0.9292077599, 0.9956512304])
        {
            assert!(close(*x, w, 5e-10), "{x} {w}");
        }
        assert!(close(no_later.iter().sum(), 2.6806426883, 5e-10));
        let later = [
            surviving(p, p.plus(p).plus(p), 4),
            surviving(p, p.plus(p), 4),
            surviving(p, p, 4),
        ];
        for (x, w) in later.iter().zip([0.5378900525, 0.7557836979, 0.9292077599]) {
            assert!(close(*x, w, 5e-10), "{x} {w}");
        }
        assert!(close(later.iter().sum(), 2.2228815103, 5e-10));
    }

    #[test]
    fn tv_08_19_seed_co_term_against_tick_time_viral() {
        // Shots at t = 0, 1, 2, … each with a Poisson Viral count of mean 0.5, D 6, cap 10. The shot at t_e = 5 seeds a
        // Slash proc with S = 265 + 80·1{present_VIR(t_e)}; ticks at u = 6 … 11 read Vir(n_VIR(u)), the shots in
        // (u − 6, u). The seed's window W(5) holds the shots 0 … 4.
        let vir = |n: u32| crate::enemy::debuff_mult(n as u8);
        let live = |from: i32, u: i32| {
            // Shots f with from ≤ f < u and f + 6 > u.
            let k = (from.max(u - 5)..u).count();
            LiveCount::poisson(0.5 * k as f64, 10)
        };
        let p0 = (-0.5f64 * 5.0).exp();
        let term = DotTerm {
            status: StatusType::SLA,
            t: 5.0,
            ticks: 6,
            delta: 1.0,
            own: ProcCount::poisson(1.0),
            base: 265.0 + 80.0,
            tt: smallvec::smallvec![(StatusType::VIR, 80.0, p0)],
            group_plus_one: 0.0,
            later: ProcCount::ZERO,
            weight: 1.0,
            sib: SmallVec::new(),
            owner: 0,
        };
        let want = [
            788.8033300791,
            786.8070990141,
            785.2733453701,
            784.0201120863,
            782.9371094454,
            782.9371094454,
        ];
        for (m, w) in want.iter().enumerate() {
            let u = 6 + m as i32;
            let f = live(0, u).expect(vir);
            let fc = live(5, u).expect(vir);
            let x = term.tick(f, &|_| fc);
            assert!(close(x, *w, 5e-11), "u = {u}: {x} {w}");
        }
    }
}
