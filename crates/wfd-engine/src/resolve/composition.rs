//! ST-2 composition (00 E-2; 01 §4.9-§4.12: physical, stance physical, Phoenix Talons, conversions after the physical
//! step, elements, the weakness-element map of Table 4.10-A). 01 §4.1: steps 9-10 are repeated per stance hit when
//! S^phys_t differs (EC-01-34) and per target layer when a target-dependent effect is active (EC-01-38, EC-01-39), so
//! L3 keeps the inputs ([`ComposeInputs`]) and the evaluators recompose per strike with [`compose`] (contract review
//! ENG-4). Owner: T13.

use wfd_model::{
    CompatFlags, DamageType, DamageTypeSet, DamageVec, Ips, N_DT, N_ST, NcElem, StatKey, StatusSet,
};

use crate::StageCtx;
use crate::elements::{ElemOutcome, GatedElem, OrderKey, POS_ARCANE_PERK, final_type};
use crate::resolve::base::BaseVector;
use crate::resolve::quantize::quantize;
use crate::resolve::status_chance::proc_weights;
use crate::stats::StatVecF;

/// 01 §4.11 element combination, the stage form of [`crate::elements::combine`] (one implementation, T06).
pub use crate::elements::combine as combine_elements;

/// Largest number of `convert_damage` mechanics acting after the physical step on one attack (01 E-1.9;
/// domain-model.md §11.2); a build with more on one attack is rejected at L2 (`EngineError::UnsupportedMechanic`).
pub const MAX_CONVERSIONS: usize = 2;

/// One `convert_damage` mechanic of the attack (domain-model.md §11.2; 01 E-1.9, D-009, D-101), resolved at L1: the
/// `param` target applied, the scope checked.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ConvResolved {
    /// The converted types (`from`; `all` = every type).
    pub from: DamageTypeSet,
    /// The target.
    pub to: ConvTo,
    /// The fraction converted (default 1; 0 = an empty entry).
    pub fraction: f64,
}

/// Target of a conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ConvTo {
    /// A fixed type (resolved from a type or an item parameter).
    Type(DamageType),
    /// The target's weakness element for conversions on this layer ([`TargetWeakness::convert_to`]; Reactive
    /// Storm, Table 4.10-A).
    #[default]
    TargetWeakness,
}

/// The target-dependent inputs of 01 E-1.9 for one target layer (Table 4.10-A, keyed on 05's `damage_faction`):
/// T07 and L3 fill one for the non-overguard layers and one for the overguard layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TargetWeakness {
    /// The type a `target_weakness` conversion converts to on this layer; `None` = the conversion is skipped (the
    /// weakness is Impact, the overguard layer is present, or the health type is not listed: Reactive Storm "stays
    /// IMP", EC-01-38, D-101).
    pub convert_to: Option<DamageType>,
    /// The type `target_weakness` element entries take on this layer (`ElemOutcome.weakness`); `None` = no element
    /// (an unlisted health type: Sentient Incision, D-102, OQ-110). On the overguard layer COR (EC-01-39).
    pub element: Option<DamageType>,
}

/// The inputs of 01 E-1.6-E-1.9 of one attack (fixed size, `Copy`), kept in `ResolvedAttack.compose` so the
/// composition can be recomputed per stance strike and per target layer without the stat vector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComposeInputs {
    /// B'_t / B' per type (E-1.6, E-1.9).
    pub share: DamageVec,
    /// P_t, the physical bonuses (IMP, PUN, SLA; E-1.6).
    pub phys: [f64; 3],
    /// pt, Phoenix Talons (E-1.7).
    pub pt: f64,
    /// E_t per type after the element combination of the attack, `target_weakness` entries excluded
    /// (`ElemOutcome.sums`).
    pub elem: DamageVec,
    /// Σ of the `target_weakness` element entries (`ElemOutcome.weakness`).
    pub weakness: f64,
    /// The `convert_damage` mechanics acting after the physical step (`conv[..n_conv]`).
    pub conv: [ConvResolved; MAX_CONVERSIONS],
    /// Number of live entries of `conv`.
    pub n_conv: u8,
    /// Table 4.10-A on the layers other than overguard (index 0) and on the overguard layer (index 1).
    pub layers: [TargetWeakness; 2],
    /// The final type each primary element (HCET order: HEA, COL, ELE, TOX) ends in after the element combination
    /// of the attack ([`crate::elements::final_type`]): E-1.9 adds an innate primary's base share B'_p/B' to the
    /// final type of its group. Addition (CONTRACTS.md T13): `elem` alone cannot say where an innate base goes.
    pub innate_to: [DamageType; 4],
    /// E_all of 04 E-4.13a: Σ of the attack's elemental **mod** bonuses, combined into a secondary element or not
    /// ([`elemental_mod_sum`]; `status::extra_hit::elemental_bonus_total` reads it for Xata's Whisper on a Blast
    /// detonation). Addition (CONTRACTS.md T13c, request R-T14-7).
    pub elem_mod: f64,
}

/// 04 E-4.13a E_all (request R-T14-7; T13c): Σ of the elemental **mod** bonuses of the attack, combined into a
/// secondary element or not (combination keeps the sum); the non-mod elemental additions (weapon arcanes, Incarnon
/// perks, warframe arcanes, shards, buffs, custom stats, innate elements) are excluded (04's Decision, UNVERIFIED).
/// A mod entry is a positioned entry of `el.entries` (L2) at a main-slot or exilus position, 01 §4.10.1 positions
/// 0-8 (`OrderKey.class_rank` < [`POS_ARCANE_PERK`]): only mods and rivens sit there (the weapon arcane and perk
/// slots are position 9, the other sources sit at 10 and after). Gated entries (`el.gated`, 01 E-1.14) count at the
/// factor `active` returns for them (`None`: off). Limits: an outcome without `entries` (one [`crate::elements::combine`]
/// or the optimizer's `ElementSolver` built directly) gives 0, and a non-combining element of a mod (none in the
/// catalogue) sits with the non-combining additions and is not counted.
pub fn elemental_mod_sum(
    el: &ElemOutcome,
    mut active: impl FnMut(&GatedElem) -> Option<f64>,
) -> f64 {
    let is_mod = |k: &OrderKey| k.class_rank < POS_ARCANE_PERK;
    let mut s: f64 = el
        .entries
        .iter()
        .filter(|(k, _, _)| is_mod(k))
        .map(|(_, _, v)| *v)
        .sum();
    for g in &el.gated {
        if is_mod(&g.elem.0)
            && let Some(f) = active(g)
        {
            s += g.elem.2 * f;
        }
    }
    s
}

impl Default for ComposeInputs {
    /// An empty composition (no base, no bonus, every primary its own final type).
    fn default() -> Self {
        ComposeInputs {
            share: [0.0; N_DT],
            phys: [0.0; 3],
            pt: 0.0,
            elem: [0.0; N_DT],
            weakness: 0.0,
            conv: [ConvResolved::default(); MAX_CONVERSIONS],
            n_conv: 0,
            layers: [TargetWeakness::default(); 2],
            innate_to: DamageType::PRIMARY_ELEMENTS,
            elem_mod: 0.0,
        }
    }
}

impl ComposeInputs {
    /// The inputs of one attack (E-1.6-E-1.9): the base shares of `base`, the physical bonuses and Phoenix Talons of
    /// `sv`, the element outcome `el` (its `sums`, `weakness` and combinations, plus any non-combining `elem_nc`
    /// value `sv` carries, 01 §4.10.3), the after-physical conversions `conv` (at most [`MAX_CONVERSIONS`]; more are
    /// ignored, L2 rejects them) and the Table 4.10-A rows of the two layer kinds.
    pub fn new(
        base: &BaseVector,
        sv: &StatVecF,
        el: &ElemOutcome,
        conv: &[ConvResolved],
        layers: [TargetWeakness; 2],
    ) -> ComposeInputs {
        let mut share = [0.0; N_DT];
        if base.total != 0.0 {
            for (s, b) in share.iter_mut().zip(base.b.iter()) {
                *s = b / base.total;
            }
        }
        let mut elem = el.sums;
        for nc in NcElem::ALL {
            elem[nc.damage_type().index()] += sv.get(StatKey::ElemNc(*nc));
        }
        let mut c = ComposeInputs {
            share,
            phys: [
                sv.get(StatKey::Phys(Ips::IMP)),
                sv.get(StatKey::Phys(Ips::PUN)),
                sv.get(StatKey::Phys(Ips::SLA)),
            ],
            pt: sv.get(StatKey::PhoenixTalons),
            elem,
            weakness: el.weakness,
            layers,
            innate_to: DamageType::PRIMARY_ELEMENTS.map(|p| final_type(el, p)),
            // The constant mod entries (every gated entry off); L3 sets the gate state's value.
            elem_mod: elemental_mod_sum(el, |_| None),
            ..ComposeInputs::default()
        };
        for (slot, cv) in c.conv.iter_mut().zip(conv.iter()) {
            *slot = *cv;
            c.n_conv += 1;
        }
        c
    }

    /// r_t of 01 E-1.9 for the stance physical multipliers `stance_phys` on the layer `og` (overguard) or the
    /// others, in the order of E-1.9 (sums over types in `DamageType` order, 01 §4.1).
    pub fn ratios(&self, ctx: &StageCtx, stance_phys: [f64; 3], og: bool) -> DamageVec {
        let tw = self.layers[usize::from(og)];
        let mut r = [0.0; N_DT];
        // E-1.6: the physical step.
        let mut omega = [0.0; 3];
        for (i, t) in DamageType::IPS.iter().enumerate() {
            let x = self.share[t.index()] * (1.0 + self.phys[i]) * (1.0 + stance_phys[i]);
            r[t.index()] = x;
            omega[i] = x.max(0.0);
        }
        // E-1.7: Phoenix Talons, a flat share after physical mods split by the modded physical weights.
        if self.pt != 0.0 {
            if ctx.compat.contains(CompatFlags::D007_PHOENIX_TALONS) {
                // D-007: the inspiration's ×(1 + pt) on the physical types (×1.3 at max rank, JS L9254-9256).
                for t in DamageType::IPS {
                    r[t.index()] *= 1.0 + self.pt;
                }
            } else {
                let total: f64 = omega.iter().sum();
                if total > 0.0 {
                    for (i, t) in DamageType::IPS.iter().enumerate() {
                        r[t.index()] += self.pt * omega[i] / total;
                    }
                }
            }
            ctx.trace.touch_row("D-007");
        }
        // E-1.9: conversions after the physical step (Reactive Storm: to the layer's weakness element, skipped when
        // Table 4.10-A gives none).
        let mut eta = [0.0; N_DT];
        for cv in &self.conv[..usize::from(self.n_conv).min(MAX_CONVERSIONS)] {
            let to = match cv.to {
                ConvTo::Type(t) => Some(t),
                ConvTo::TargetWeakness => tw.convert_to,
            };
            let Some(to) = to else { continue };
            for t in DamageType::IPS {
                if cv.from.has(t) && t != to {
                    let moved = cv.fraction * r[t.index()];
                    eta[to.index()] += moved;
                    r[t.index()] -= moved;
                }
            }
        }
        // E-1.9: element groups (E_t holds ê of each group's primaries), innate bases of the primaries at their
        // final type, the other non-physical bases, the non-combining additions η_t.
        for t in DamageType::ALL {
            let i = t.index();
            if DamageType::IPS.contains(t) {
                continue;
            }
            if let Some(p) = crate::elements::hcet_index(*t) {
                let share = self.share[i];
                if share != 0.0 {
                    r[self.innate_to[p].index()] += share;
                }
            } else {
                r[i] += self.share[i];
            }
        }
        for (x, e) in r.iter_mut().zip(self.elem.iter()) {
            *x += e;
        }
        if self.weakness != 0.0
            && let Some(e) = tw.element
        {
            r[e.index()] += self.weakness;
        }
        for (x, e) in r.iter_mut().zip(eta.iter()) {
            *x += e;
        }
        r
    }
}

/// One composition (01 E-1.9, E-1.10; 00 E-9): r_t, q_t and the proc weights w_s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Composition {
    /// r_t (E-2).
    pub ratio: DamageVec,
    /// q_t (E-3).
    pub ratio_q: DamageVec,
    /// w_s (E-9).
    pub w: [f64; N_ST],
}

/// E-2 / 01 E-1.9: the composition ratios r_t from the base vector, the physical buckets of `sv`, the stance physical
/// multipliers `stance_phys` (S^phys_t of IMP, PUN, SLA; 07 §7.2), the element outcome, the conversions acting after
/// the physical step `conv` (Reactive Storm) and the target-dependent inputs `tw` of the layer (Table 4.10-A). The
/// `conv` and `tw` parameters are additions (contract review ENG-4). T13.
pub fn ratios(
    ctx: &StageCtx,
    base: &BaseVector,
    sv: &StatVecF,
    stance_phys: [f64; 3],
    el: &ElemOutcome,
    conv: &[ConvResolved],
    tw: &TargetWeakness,
) -> DamageVec {
    ComposeInputs::new(base, sv, el, conv, [*tw, *tw]).ratios(ctx, stance_phys, false)
}

/// 01 E-1.9, E-1.10 and 00 E-9 from the kept inputs: the composition of one stance strike with the physical
/// multipliers `stance_phys` (07 §8.2 `MeleeHit.s_phys`; `[0.0; 3]` for an attack without stance physical bonus) on
/// the overguard layer (`og`) or the others, with the target's status immunities `immune`. The evaluators call it
/// per strike when `stance_phys` differs from the attack's own and per layer (contract review ENG-4). T13.
pub fn compose(
    ctx: &StageCtx,
    c: &ComposeInputs,
    stance_phys: [f64; 3],
    og: bool,
    immune: StatusSet,
) -> Composition {
    let ratio = c.ratios(ctx, stance_phys, og);
    let ratio_q = quantize(ctx, &ratio);
    Composition {
        ratio,
        ratio_q,
        w: proc_weights(&ratio_q, immune),
    }
}

/// The set of types a conversion names (`ConvFrom` resolved; `All` is every type). Both readers restrict it to the
/// physical types, as E-1.9 and E-1.13 convert only IPS ("Bw_c += Σ_{t∈IPS} Bw_t").
pub fn conv_from_set(from: &wfd_model::ConvFrom) -> DamageTypeSet {
    match from {
        wfd_model::ConvFrom::All => DamageTypeSet::all(),
        wfd_model::ConvFrom::Types(t) => *t,
    }
}
