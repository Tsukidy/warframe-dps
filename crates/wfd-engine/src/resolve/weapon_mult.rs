//! ST-5 weapon multipliers (01 §4.15 faction F; 04 §3 multiplier groups G, G_F, M_OG and the other stages of
//! `Rules.mult_groups`, domain-model.md §14). Owner: T13.

use wfd_model::{FactionSel, MultSlot, MultStage, Rules, StatKey};

use crate::StageCtx;
use crate::compile::scenario::MultSlotTable;
use crate::stats::StatVecF;

/// The static weapon-side multipliers of one attack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponMult {
    /// F, the faction bucket (applied as 1 + F).
    pub faction: f64,
    /// Π G (groups of stage `G`).
    pub g: f64,
    /// Π G_F (groups of stage `GF`).
    pub g_f: f64,
    /// M_OG (stage `overguard_only`).
    pub m_og: f64,
    /// Π of stage `dot_only` groups (M_dot parts of the weapon side).
    pub dot_only: f64,
}

/// ST-5: the static multipliers from the `mult.<n>` slots of `sv` and the faction bucket. T13.
///
/// Each `mult.<n>` slot holds its group's factor `1 + Σ members` (`StatVec::to_f64`); the stage multiplies the groups
/// of each stage (04 §3: members add, groups multiply). The `spot`, `target_vuln` and `sc_vuln` groups are not
/// weapon-side multipliers here: L3 reads them for M_son, V and M_sc,t. A group with `twice_on_two_bucket` enters
/// G_F a second time on `two_bucket` attacks ([`weapon_mult_for`]).
pub fn weapon_mult(ctx: &StageCtx, sv: &StatVecF, slots: &MultSlotTable) -> WeaponMult {
    weapon_mult_for(ctx, sv, slots, false)
}

/// [`weapon_mult`] for an attack of `mproj_mode = two_bucket` when `two_bucket` is true: Eclipse and Garuda (the
/// groups flagged `twice_on_two_bucket`) multiply G_F twice (04 §3.1, §3.4, E-4.5).
pub fn weapon_mult_for(
    ctx: &StageCtx,
    sv: &StatVecF,
    slots: &MultSlotTable,
    two_bucket: bool,
) -> WeaponMult {
    let mut out = WeaponMult {
        faction: sv.get(StatKey::Faction),
        g: 1.0,
        g_f: 1.0,
        m_og: 1.0,
        dot_only: 1.0,
    };
    for (n, g) in slots.groups.iter().enumerate() {
        let Some(def) = ctx.rules.mult_groups.get(g.idx()) else {
            continue;
        };
        let Some(slot) = u8::try_from(n).ok().and_then(MultSlot::new) else {
            continue;
        };
        let f = sv.get(StatKey::Mult(slot));
        match def.stage {
            MultStage::G => out.g *= f,
            MultStage::GF => {
                out.g_f *= f;
                if two_bucket && def.twice_on_two_bucket {
                    out.g_f *= f;
                }
            }
            MultStage::OverguardOnly => out.m_og *= f,
            MultStage::DotOnly => out.dot_only *= f,
            MultStage::Spot | MultStage::TargetVuln | MultStage::ScVuln => {}
        }
    }
    out
}

/// 01 E-1.12: `F(f) = Σ_s value_s·[faction_group(f) ∈ applies_to(s) or s universal]` for the target faction whose
/// `bane_of` list (`Rules.factions`, 01 Tables 4.15-B and 4.15-C, D-008) is `target_bane_of`: a source
/// `faction = ["grineer"]` applies to every target whose `bane_of` holds `"grineer"`; `faction = "any"` (Roar, Damage
/// Blessing, Summoner's Wrath) to every target. The engine sums the same rule at L1 into the `faction` row (T06's
/// lowering); this is the stage form. T13.
pub fn faction_bucket(target_bane_of: &[&str], sources: &[(f64, FactionSel)]) -> f64 {
    sources
        .iter()
        .filter(|(_, sel)| match sel {
            FactionSel::Any => true,
            FactionSel::Of(slugs) => slugs.iter().any(|s| target_bane_of.contains(&&**s)),
        })
        .map(|(v, _)| v)
        .sum()
}

/// The `bane_of` slugs of the faction `slug` in `rules` (`None` when the table has no such faction).
pub fn bane_of<'r>(rules: &'r Rules, slug: &str) -> Option<Vec<&'r str>> {
    let f = rules.factions.iter().find(|f| &*f.slug == slug)?;
    Some(
        f.bane_of
            .iter()
            .filter_map(|id| rules.factions.iter().find(|x| x.id == *id))
            .map(|x| &*x.slug)
            .collect(),
    )
}
