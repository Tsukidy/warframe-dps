//! Enemy side (engine.md §6; spec 05): scaling with the f32 blend of NP-2, Steel Path, Eximus, party and overguard
//! rules ([`scaling`]); A0 and A_eff (E-15, [`armor`]); E-12's enemy side per layer and ST-9 routing ([`layers`]);
//! attenuation, flat DR, adaptation and T-28 ([`dr`]); body parts and head-crit ([`parts`]). Owner: T07.

pub mod armor;
pub mod dr;
pub mod layers;
pub mod parts;
pub mod scaling;

pub use armor::{ArmorStrips, armor_dr, corr_strip, effective_armor, flat_factor};
pub use dr::{
    EnemyNotes, adapt_res, adaptation_after_instance, adaptation_hit_cap, adaptation_of,
    adaptation_reset, attenuate, dps_input, dps_multiplier,
};
pub use layers::{
    AdaptationState, InstanceClass, LayeredHit, Pools, RouteOut, TargetStateView, debuff_mult,
    instance_on_layer, instance_on_layer_types, route_layered,
};
pub use parts::{body_part, faction_default_parts, scaled_part, select_part};
pub use scaling::{
    GAME_CONSTANT_KEYS, ScaledEnemy, ScaledPart, eximus_step, level_multiplier, np2_blend,
    party_factor, scale_enemy, try_scale_enemy,
};
