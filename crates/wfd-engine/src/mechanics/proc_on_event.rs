//! The `proc_on_event` mechanic kind: 02 §4.7.3-§4.7.5 (Hunter Munitions, Internal Bleeding, Hemorrhage, Magnetic
//! Welt, Secondary Encumber, Secondary Cryogenic, Archon Continuity; exclusive groups, `F:addmul` §8). Triggers: a crit
//! instance (E-2.16), a tier-1 crit, any hit, a proc of a status the instance carries (E-2.15: an Impact proc, the
//! ragdoll-discarded draw included, suppressed when the instance already carries the added status; E-2.17a: any
//! source), or any delivered status (E-2.17, `limit = per_event`: the instances of one proc event are tried in order
//! until one succeeds). Draws (08 E-8.16): `"ib"` / `"welt"` (Impact-triggered), `"hm"` (crit-triggered), `"enc"` and
//! `"enc_type"` (any delivered status), otherwise `"eff/<effect key>"` (and `…/type`, `…/comp`). The added proc is an
//! ordinary proc of the instance: E-13 with the hit's crit and body part (`W:Hunter_Munitions` §Notes, EC-03-58).
//! Owner: T14.

use smallvec::SmallVec;
use wfd_model::{
    DamageType, Mechanic, ProcEvent, ProcLimit, ProcOnEventParams, ProcSel, StatusSet, StatusType,
    View,
};

use super::{
    EvAcc, InstanceOutcome, McEvent, McRng, McSink, McState, MechInst, MechanicEv, MechanicImpl,
    MechanicMc, NewProc, PointState, ProcMass, add_mass, bernoulli, carried, deliverable, draw_id,
    expected_procs, gamma, is_weapon_hit, proc_apply, snapshot_for, uniform_index, with_dup,
};
use crate::EvalCtx;
use crate::ev::kernel::DotReg;
use crate::instance::TierOutcome;
use crate::resolve::ResolvedAttack;

/// The `proc_on_event` kind (domain-model.md §11.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProcOnEvent;

fn params(inst: &MechInst) -> Option<&ProcOnEventParams> {
    match &inst.mechanic {
        Mechanic::ProcOnEvent(p) => Some(p),
        _ => None,
    }
}

/// The Impact-triggered family of 02 E-2.15 (Internal Bleeding, Hemorrhage, Magnetic Welt): `on = proc` with
/// `on_status = IMP`, suppressed when the instance already carries the added status (S_r, M_r).
fn impact_family(p: &ProcOnEventParams) -> bool {
    p.on == ProcEvent::Proc && p.on_status == Some(StatusType::IMP)
}

/// The added status of a fixed-status mechanic.
fn fixed_status(p: &ProcOnEventParams) -> Option<StatusType> {
    match p.proc {
        ProcSel::Status(s) => Some(s),
        _ => None,
    }
}

/// The chance with the `chance_if` factors (02 E-2.15: ×2 below a fire rate of 2.5, strict; FR of 06, the attack's
/// `fire_rate`).
pub fn chance(p: &ProcOnEventParams, magnitude: f64, fire_rate: f64) -> f64 {
    let mut x = magnitude;
    for c in &p.chance_if {
        if fire_rate < c.fire_rate_below {
            x *= c.factor;
        }
    }
    x
}

/// The two components of a combined status (00 §2.2: BLA = HEA + COL … COR = ELE + TOX), in HCET order.
pub fn components(s: StatusType) -> Option<[StatusType; 2]> {
    let t = s.damage_type()?;
    let p = DamageType::PRIMARY_ELEMENTS;
    for (i, a) in p.iter().enumerate() {
        for b in &p[i + 1..] {
            if DamageType::combine(*a, *b) == Some(t) {
                return Some([a.status()?, b.status()?]);
            }
        }
    }
    None
}

/// The statuses of a random set in the enumeration order of 00 §2.2 (08 E-8.17 "uniform over a list").
fn set_list(set: StatusSet) -> SmallVec<[StatusType; 13]> {
    StatusType::ALL
        .iter()
        .copied()
        .filter(|s| set.has(*s))
        .collect()
}

/// The main draw id of the mechanic and its type draw.
fn names(inst: &MechInst, p: &ProcOnEventParams) -> (String, Option<String>) {
    let key = inst.key.as_str();
    let main = match (p.on, p.on_status) {
        (ProcEvent::Proc, Some(StatusType::IMP)) => {
            if fixed_status(p) == Some(StatusType::MAG) {
                "welt".to_owned()
            } else {
                "ib".to_owned()
            }
        }
        (ProcEvent::CritInstance | ProcEvent::Tier1Crit, _) => "hm".to_owned(),
        (ProcEvent::Proc, None) => "enc".to_owned(),
        _ => format!("eff/{key}"),
    };
    let second = match p.proc {
        ProcSel::Random(_) if main == "enc" => Some("enc_type".to_owned()),
        ProcSel::Random(_) => Some(format!("eff/{key}/type")),
        ProcSel::ComponentOfCombined => Some(format!("eff/{key}/comp")),
        ProcSel::Status(_) => None,
    };
    (main, second)
}

/// The trigger probability of the event `on` for one tier `k` (crit-type triggers) or for the instance (status-type
/// triggers; `None` = independent of the tier).
#[derive(Debug, Clone, Copy)]
enum Trigger {
    /// k ≥ 1.
    Crit,
    /// k = 1.
    Tier1,
    /// A probability independent of the tier (CD-03: crit and status rolls are independent).
    Status(f64),
}

impl Trigger {
    fn at(self, k: u32) -> f64 {
        match self {
            Trigger::Crit => f64::from(u8::from(k >= 1)),
            Trigger::Tier1 => f64::from(u8::from(k == 1)),
            Trigger::Status(x) => x,
        }
    }
}

/// EV trigger of a member (02 E-2.15-E-2.17): π_IB / π_W of E-2.16's forms for the Impact family (from Γ of the
/// instance's SC and the proc weights, with the forced procs), the presence of `on_status` in the instance's expected
/// procs otherwise, π_any for "any delivered status" (02 E-2.17, with the ragdoll branch of `PointState.rag`).
fn ev_trigger(
    ra: &ResolvedAttack,
    st: &PointState,
    out: &InstanceOutcome,
    p: &ProcOnEventParams,
) -> Trigger {
    match p.on {
        ProcEvent::CritInstance => Trigger::Crit,
        ProcEvent::Tier1Crit => Trigger::Tier1,
        ProcEvent::Hit => Trigger::Status(1.0),
        ProcEvent::Proc => {
            let w = &ra.status.w;
            let phi = &ra.status.forced;
            match p.on_status {
                Some(StatusType::IMP) => {
                    let t = fixed_status(p).unwrap_or(StatusType::SLA);
                    let (wi, wt) = (w[StatusType::IMP.index()], w[t.index()]);
                    let pi = if phi[t.index()] >= 1.0 {
                        0.0
                    } else if phi[StatusType::IMP.index()] >= 1.0 {
                        gamma(out.sc, 1.0 - wt)
                    } else {
                        gamma(out.sc, 1.0 - wt) - gamma(out.sc, 1.0 - wi - wt)
                    };
                    Trigger::Status(pi.max(0.0))
                }
                Some(s) => {
                    let (_, pres) = expected_procs(out);
                    Trigger::Status(pres[s.index()])
                }
                None => {
                    // π_any of 02 E-2.17 in the RAG branch of the call (02 E-2.13a).
                    let rag = st.rag >= 0.5;
                    let delivered_forced = StatusType::ALL
                        .iter()
                        .any(|s| phi[s.index()] >= 1.0 && !(rag && *s == StatusType::IMP));
                    let total: f64 = w.iter().sum();
                    let pi = if delivered_forced {
                        1.0
                    } else if total <= 0.0 {
                        0.0
                    } else {
                        let d = if rag { w[StatusType::IMP.index()] } else { 0.0 };
                        1.0 - gamma(out.sc, d)
                    };
                    Trigger::Status(pi)
                }
            }
        }
    }
}

/// The member's expected success mass and crit-weighted mass over the instance's tiers, with the earlier members of
/// its exclusive group (at most one proc among them: `Π_j (1 − p_j·t_j)`, triggers independent across members except
/// through the tier, 02 E-2.16), and its marginal success probability.
fn ev_mass(
    cx: &EvalCtx,
    inst: &MechInst,
    ra: &ResolvedAttack,
    st: &PointState,
    out: &InstanceOutcome,
) -> Option<(f64, f64, f64)> {
    let p = params(inst)?;
    if !is_weapon_hit(out.inst.kind) {
        return None;
    }
    let fr = ra.firing.fire_rate;
    let own = chance(p, inst.magnitude, fr).clamp(0.0, 1.0);
    let t = ev_trigger(ra, st, out, p);
    let others: SmallVec<[(f64, Trigger); 1]> = inst
        .group
        .iter()
        .map(|g| {
            (
                chance(&g.params, g.magnitude, fr).clamp(0.0, 1.0),
                ev_trigger(ra, st, out, &g.params),
            )
        })
        .collect();
    let TierOutcome::Expected { dist, c } = out.tier else {
        return None;
    };
    let mut mass = 0.0;
    let mut c_mass = 0.0;
    let mut marginal = 0.0;
    for (i, (pk, ck)) in dist.p.iter().zip(c).enumerate() {
        let k = dist.base + i as u32;
        let free: f64 = others.iter().map(|(q, tr)| 1.0 - q * tr.at(k)).product();
        let x = own * t.at(k);
        mass += pk * x * free;
        c_mass += pk * ck * x * free;
        marginal += pk * x;
    }
    let _ = cx;
    // 02 E-2.17: the per-event limit; pellet j of a shot of identical pellets is tried after j earlier ones.
    if p.limit == ProcLimit::PerEvent {
        let omega = (1.0 - marginal).max(0.0).powi(st.pellet as i32);
        mass *= omega;
        c_mass *= omega;
        marginal *= omega;
    }
    Some((mass, c_mass, marginal))
}

/// The statuses the success adds, with their shares (a fixed status 1; a random set uniform over its members, the
/// undeliverable ones dropped at application; a component of the triggering combined status 1/2 each).
fn ev_targets(
    cx: &EvalCtx,
    st: &PointState,
    p: &ProcOnEventParams,
) -> SmallVec<[(StatusType, f64); 13]> {
    let rag = st.rag >= 0.5;
    let ok = |s: StatusType| !cx.cs.enemy.immune.has(s) && !(rag && s == StatusType::IMP);
    match p.proc {
        ProcSel::Status(s) => SmallVec::from_iter([(s, f64::from(u8::from(ok(s))))]),
        ProcSel::Random(set) => {
            let list = set_list(set);
            let n = list.len().max(1) as f64;
            list.into_iter()
                .map(|s| (s, f64::from(u8::from(ok(s))) / n))
                .collect()
        }
        ProcSel::ComponentOfCombined => p
            .on_status
            .and_then(components)
            .map(|cs| {
                cs.iter()
                    .map(|s| (*s, f64::from(u8::from(ok(*s))) / 2.0))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

impl MechanicEv for ProcOnEvent {
    /// The DoT of the added procs (03 E-3.4): an ordinary proc of the instance whose seed carries the crit factor of
    /// the tiers on which it occurs (C1 for crit-only procs, 00 §4.2; E-2.16 crit-weighted forms).
    fn ev_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &PointState,
        out: &InstanceOutcome,
        _view: View,
        acc: &mut EvAcc,
    ) {
        let Some(p) = params(inst) else { return };
        let Some((mass, c_mass, _)) = ev_mass(cx, inst, ra, st, out) else {
            return;
        };
        if mass <= 0.0 {
            return;
        }
        let count = f64::from(p.count.max(1));
        for (s, share) in ev_targets(cx, st, p) {
            if share <= 0.0 || !crate::status::dot::is_damaging(s) {
                continue;
            }
            let weight = mass * share * count;
            acc.dots.push(DotReg {
                status: s,
                weight,
                snap: snapshot_for(
                    cx,
                    ra,
                    out,
                    s,
                    NewProc::ordinary(out.seed * c_mass / mass, c_mass / mass, st.t),
                ),
            });
        }
    }

    /// 02 E-2.15-E-2.18: the expected added procs. The presence of an Impact-family proc adds its mass (it occurs only
    /// without the status already carried, so the events are disjoint). A fixed status s added on a carried status t
    /// (Archon Continuity: COR on TOX, E-2.17a) follows E-2.18's `A_s ← A_{t,s}`: the presence of s gains
    /// P(t ∧ ¬s) ([`gain_without`]), not an independent union. Every other trigger combines independently.
    fn ev_procs(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &PointState,
        out: &InstanceOutcome,
        procs: &mut ProcMass,
    ) {
        let Some(p) = params(inst) else { return };
        let Some((mass, _, marginal)) = ev_mass(cx, inst, ra, st, out) else {
            return;
        };
        let count = f64::from(p.count.max(1));
        for (s, share) in ev_targets(cx, st, p) {
            if share <= 0.0 {
                continue;
            }
            let i = s.index();
            procs.mass[i] += mass * share * count;
            if impact_family(p) {
                procs.presence[i] = (procs.presence[i] + mass * share).min(1.0);
            } else if let (ProcEvent::Proc, Some(t), ProcSel::Status(_)) =
                (p.on, p.on_status, &p.proc)
                && t != s
            {
                // E-2.18: A_s ← A_{t, s}; marginal = chance·ω·A_t, so the gain is chance·ω·P(t ∧ ¬s).
                let (_, pres) = expected_procs(out);
                let a_t = pres[t.index()];
                if a_t > 0.0 {
                    let g = gain_without(cx, ra, out, t, s) / a_t;
                    procs.presence[i] = (procs.presence[i] + marginal * share * g).min(1.0);
                }
            } else {
                add_mass(procs, s, 0.0, marginal * share);
            }
        }
    }
}

/// P(the instance carries t and no s), 02 E-2.18 (the `A_S` union form with S = {t, s}, H_S = 1): from the rolled procs
/// (N = floor(SC_r) + Bernoulli(frac), multinomial over w, Γ of E-2.12) and the delivered forced procs φ exactly,
/// `Γ(1 − w_s) − Γ(1 − w_t − w_s)` (t forced: `Γ(1 − w_s)`; s forced: 0); the part of A_t from other sources
/// (Encumber, triggered procs) beyond the rolled and forced one is taken as independent of the rolled s, the Encumber
/// correction ε_S of E-2.18 left out (approximation, CONTRACTS.md "T14"). Immune types deliver nothing.
fn gain_without(
    cx: &EvalCtx,
    ra: &ResolvedAttack,
    out: &InstanceOutcome,
    t: StatusType,
    s: StatusType,
) -> f64 {
    let imm = &cx.cs.enemy.immune;
    let delivered = |x: StatusType| !imm.has(x);
    let w = |x: StatusType| {
        if delivered(x) {
            ra.status.w[x.index()]
        } else {
            0.0
        }
    };
    let forced = |x: StatusType| delivered(x) && ra.status.forced[x.index()] >= 1.0;
    let (_, pres) = expected_procs(out);
    let a_t = pres[t.index()];
    if forced(s) || a_t <= 0.0 {
        return 0.0;
    }
    let no_s = gamma(out.sc, 1.0 - w(s));
    let (rf, a_t_rf) = if forced(t) {
        (no_s, 1.0)
    } else {
        (
            no_s - gamma(out.sc, 1.0 - w(t) - w(s)),
            1.0 - gamma(out.sc, 1.0 - w(t)),
        )
    };
    let other = (a_t - a_t_rf).max(0.0);
    (rf.max(0.0) + other * no_s).min(a_t)
}

impl MechanicMc for ProcOnEvent {
    /// 02 E-2.15-E-2.17a: the trigger, one Bernoulli of the chance (no draw for a certain outcome), at most one proc per
    /// instance among the members of an exclusive group, at most one success per proc event with
    /// `limit = per_event` (the instances tried in order), the added status (fixed, uniform over a set, or a component
    /// of the triggering combined status) as an ordinary proc of the instance.
    fn mc_instance(
        &self,
        cx: &EvalCtx,
        inst: &MechInst,
        ra: &ResolvedAttack,
        st: &mut McState,
        ev: &McEvent,
        out: &InstanceOutcome,
        rng: &mut McRng,
        sink: &mut McSink,
    ) {
        let Some(p) = params(inst) else { return };
        let TierOutcome::Rolled { k, c } = out.tier else {
            return;
        };
        if !is_weapon_hit(out.inst.kind) {
            return;
        }
        let slot = inst.mech_slot.map(usize::from);
        if p.limit == ProcLimit::PerEvent
            && let Some(n) = slot
            && st.mech[n].event == Some(ev.seq)
        {
            return; // the event's proc already landed (02 E-2.17)
        }
        // The instance's own procs: rolled, plus the forced procs of 02 E-2.20 that `proc_on_event` members on `hit`
        // added before (02 §4.8 steps 8-9: E-2.15 and E-2.17 count them; R-T16-2).
        let (f0, f1) = (usize::from(sink.forced.0), usize::from(sink.forced.1));
        let own = |s: StatusType| -> u32 {
            let rolled = match out.procs {
                crate::instance::ProcOutcome::Rolled(x) => u32::from(x[s.index()]),
                crate::instance::ProcOutcome::Expected(_) => 0,
            };
            let forced: u32 = sink
                .procs
                .get(f0..f1.min(sink.procs.len()))
                .unwrap_or(&[])
                .iter()
                .filter(|q| q.status == s && q.anchor == out.inst.anchor)
                .map(|q| u32::from(q.stacks))
                .sum();
            rolled + forced
        };
        let triggered = match (p.on, p.on_status) {
            (ProcEvent::CritInstance, _) => k >= 1,
            (ProcEvent::Tier1Crit, _) => k == 1,
            (ProcEvent::Hit, _) => true,
            (ProcEvent::Proc, Some(StatusType::IMP)) => {
                // E-2.15: I (a carried Impact proc, also when the ragdoll discards it) and not S_r / M_r.
                let t = fixed_status(p).unwrap_or(StatusType::SLA);
                own(StatusType::IMP) > 0 && own(t) == 0
            }
            (ProcEvent::Proc, Some(s)) => carried(out, sink, s) > 0 && deliverable(cx, st, s),
            (ProcEvent::Proc, None) => StatusType::ALL
                .iter()
                .any(|s| own(*s) > 0 && deliverable(cx, st, *s)),
        };
        if !triggered {
            return;
        }
        let (main, second) = names(inst, p);
        let x = chance(p, inst.magnitude, ra.firing.fire_rate);
        if !bernoulli(rng, draw_id(inst, out, 0, &main), x) {
            return;
        }
        if p.limit == ProcLimit::PerEvent
            && let Some(n) = slot
        {
            st.mech[n].event = Some(ev.seq);
        }
        let s = match p.proc {
            ProcSel::Status(s) => s,
            ProcSel::Random(set) => {
                let list = set_list(set);
                let name = second.clone().unwrap_or_default();
                list[uniform_index(rng, draw_id(inst, out, 1, &name), list.len())]
            }
            ProcSel::ComponentOfCombined => {
                let Some(cs) = p.on_status.and_then(components) else {
                    return;
                };
                let name = second.clone().unwrap_or_default();
                cs[uniform_index(rng, draw_id(inst, out, 1, &name), 2)]
            }
        };
        // Exclusive group: at most one proc per instance among the members (F:addmul §8, 02 E-2.16).
        if !inst.group.is_empty()
            && sink
                .procs
                .iter()
                .any(|q| q.status == s && q.anchor == out.inst.anchor)
        {
            return;
        }
        // An ordinary proc of the instance: its seed carries the instance's G, Devouring Attrition's factor included.
        let snap = snapshot_for(
            cx,
            ra,
            out,
            s,
            NewProc::ordinary(out.seed * c * sink.g_mult, c, ev.t),
        );
        sink.procs
            .push(proc_apply(cx, ra, out, s, p.count.max(1), Some(snap), 0.0));
        if p.on == ProcEvent::Hit {
            let end = u8::try_from(sink.procs.len()).unwrap_or(u8::MAX);
            if sink.forced.1 == 0 {
                sink.forced.0 = end.saturating_sub(1);
            }
            sink.forced.1 = end;
        }
    }

    /// The main draw (`"ib"`, `"welt"`, `"hm"`, `"enc"` or `"eff/<effect key>"`) and the type draw when the status is
    /// chosen (`"enc_type"`, `"eff/<effect key>/type"` or `…/comp`), then their `"dup/"` forms (a Melee Duplicate
    /// copy's draws, 08 E-8.17; `with_dup`).
    fn mechanic_ids(&self, inst: &MechInst) -> SmallVec<[Box<str>; 2]> {
        let Some(p) = params(inst) else {
            return SmallVec::new();
        };
        let (main, second) = names(inst, p);
        let mut v: SmallVec<[Box<str>; 2]> = SmallVec::from_iter([main.into()]);
        if let Some(s) = second {
            v.push(s.into());
        }
        with_dup(v)
    }
}

impl MechanicImpl for ProcOnEvent {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_of_the_combined_statuses() {
        use StatusType as S;
        assert_eq!(components(S::BLA), Some([S::HEA, S::COL]));
        assert_eq!(components(S::COR), Some([S::ELE, S::TOX]));
        assert_eq!(components(S::GAS), Some([S::HEA, S::TOX]));
        assert_eq!(components(S::SLA), None);
    }
}
