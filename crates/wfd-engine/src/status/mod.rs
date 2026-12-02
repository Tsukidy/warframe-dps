//! Status effects (ST-10; spec 03): the status rules from the bundle (03 §4.1), caps (E-3.2) and debuff functions
//! (E-3.3), DoT ticks (E-13, 03 E-3.4-E-3.6), Heat (03 §10), Blast (03 §11), the Magnetic break (03 §13), the
//! distinct-status count (03 §14), extra hits (E-14), and the application of procs to the MC run state (03 §6, §8,
//! §9.7). Pure functions over a [`crate::StageCtx`]; the evaluators decide when they run. Owner: T14.

pub mod apply;
pub mod blast;
pub mod distinct;
pub mod dot;
pub mod extra_hit;
pub mod heat;
pub mod magnetic_break;
pub mod rules;

pub use dot::{ProcSnapshot, dot_tick};
pub use extra_hit::{ExtraHitOut, HitWeaponSide, extra_hit};
pub use rules::CAP_UNBOUNDED;

#[cfg(test)]
mod timeline_tests;
