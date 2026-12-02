//! Counter-based random numbers (08 E-8.16): Philox4x32-10 keyed by the seed, with counter (run, mechanic id, attack
//! and shot index, sub-instance and block index); the k-th draw of a (run, anchor, mechanic) uses block k >> 1 and
//! half k & 1, mapped to u = m·2^−53 ∈ [0, 1). Known answers TV-08-01 and TV-08-02 are unit tests here. Owner: T16.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use crate::error::EngineError;
use crate::mc::events::Anchor;
use crate::mc::keys::MechanicId;

/// Philox4x32-10 round multipliers (08 E-8.16).
pub const PHILOX_M: [u32; 2] = [0xD251_1F53, 0xCD9E_8D57];
/// Philox4x32-10 Weyl key increments (08 E-8.16).
pub const PHILOX_W: [u32; 2] = [0x9E37_79B9, 0xBB67_AE85];

/// 08 E-8.16: Philox4x32-10 of counter `ctr` under key `key`. T16.
pub fn philox4x32_10(ctr: [u32; 4], key: [u32; 2]) -> [u32; 4] {
    // Implemented by T14 for the MC side of the mechanics (CONTRACTS.md T14; T16 keeps ownership): the round of
    // E-8.16, the key bumped by the Weyl constants before rounds 2..10.
    fn mulhilo(a: u32, b: u32) -> (u32, u32) {
        let p = u64::from(a) * u64::from(b);
        ((p >> 32) as u32, p as u32)
    }
    let mut c = ctr;
    let mut k = key;
    for round in 0..10 {
        if round > 0 {
            k[0] = k[0].wrapping_add(PHILOX_W[0]);
            k[1] = k[1].wrapping_add(PHILOX_W[1]);
        }
        let (hi0, lo0) = mulhilo(PHILOX_M[0], c[0]);
        let (hi1, lo1) = mulhilo(PHILOX_M[1], c[2]);
        c = [hi1 ^ c[1] ^ k[0], lo1, hi0 ^ c[3] ^ k[1], lo0];
    }
    c
}

/// a < 4096 (08 E-8.16 counter word c2).
const ANCHOR_A_LIMIT: u16 = 1 << 12;
/// i < 2^20 (08 E-8.16 counter word c2).
const ANCHOR_I_LIMIT: u32 = 1 << 20;
/// 2^−53, the unit of the 53-bit uniform of E-8.16.
const UNIT_53: f64 = 1.0 / (1u64 << 53) as f64;

/// The next ordinal per (anchor, mechanic) of one run: reusable scratch of a worker thread (engine.md §8.2).
///
/// A hashed table keyed by (anchor, mechanic) (request R-T14-5 of CONTRACTS.md "T14": the earlier linear search over
/// a never-pruned list was quadratic in a run's (anchor, mechanic) pairs). [`OrdinalTable::clear`] keeps the
/// allocation, so a worker that reuses one table across runs allocates only while a run needs more entries than any
/// before it. The key packs (a, i, j, mechanic) into one `u128`, hashed with a multiplicative mix (no new dependency).
#[derive(Debug, Clone, Default)]
pub struct OrdinalTable {
    map: HashMap<u128, u32, BuildHasherDefault<KeyHasher>>,
}

impl OrdinalTable {
    /// An empty table.
    pub fn new() -> Self {
        OrdinalTable::default()
    }

    /// Forgets every ordinal (start of a run); keeps the allocation.
    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// Number of (anchor, mechanic) pairs drawn from in this run.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Whether no draw was made in this run.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// The ordinal of the next draw of `mech` at `anchor`, advancing the counter.
    fn take(&mut self, anchor: Anchor, mech: MechanicId) -> u32 {
        let key = (u128::from(anchor.a) << 96)
            | (u128::from(anchor.i) << 64)
            | (u128::from(anchor.j) << 32)
            | u128::from(mech.0);
        let k = self.map.entry(key).or_insert(0);
        let x = *k;
        *k = k.saturating_add(1);
        x
    }
}

/// The hasher of [`OrdinalTable`]: the key is one `u128` (`write_u128`); its two halves are folded with the 64-bit
/// golden-ratio multiplier and a final xor-shift. Deterministic (no random state), which the reduction in run order
/// does not need but keeps a run's memory behaviour identical across processes.
#[derive(Debug, Clone, Copy, Default)]
pub struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        let x = self.0;
        x ^ (x >> 29)
    }

    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0.rotate_left(5) ^ u64::from(*b)).wrapping_mul(MIX);
        }
    }

    fn write_u128(&mut self, x: u128) {
        let lo = x as u64;
        let hi = (x >> 64) as u64;
        self.0 = (self.0 ^ lo).wrapping_mul(MIX);
        self.0 = (self.0.rotate_left(23) ^ hi).wrapping_mul(MIX);
    }
}

/// 2^64/φ, the multiplicative hash constant (Knuth); a bit pattern, not a spec number.
const MIX: u64 = 0x9E37_79B9_7F4A_7C15;

/// The keyed draw source of one run (engine.md §8.2): the Philox key from the seed, the run, the current anchor, the
/// per-mechanic ordinal counters and a sticky range error.
///
/// An index outside the ranges of 08 E-8.16 is an error, never wrapped and never a panic: [`McRng::set_anchor`]
/// returns it, and [`McRng::next_u`] (whose callers, the mechanics, return nothing) records the first one, e.g. a
/// block index b ≥ 65536 after 131,072 draws of one mechanic at one anchor. The simulator calls [`McRng::check`]
/// after each event and fails the evaluation with that error (`Engine::mc`, `Engine::timeline`).
#[derive(Debug)]
pub struct McRng<'r> {
    key: [u32; 2],
    run: u32,
    anchor: Anchor,
    ordinals: &'r mut OrdinalTable,
    error: Option<EngineError>,
}

impl<'r> McRng<'r> {
    /// A draw source for run `run` under `seed` (key (seed mod 2^32, floor(seed / 2^32))), anchored at the run's
    /// first shot; `ordinals` is cleared.
    pub fn new(seed: u64, run: u32, ordinals: &'r mut OrdinalTable) -> Self {
        ordinals.clear();
        McRng {
            key: [seed as u32, (seed >> 32) as u32],
            run,
            anchor: Anchor::default(),
            ordinals,
            error: None,
        }
    }

    /// The run index (counter word c0).
    pub fn run(&self) -> u32 {
        self.run
    }

    /// The Philox key.
    pub fn key(&self) -> [u32; 2] {
        self.key
    }

    /// The current anchor.
    pub fn anchor(&self) -> Anchor {
        self.anchor
    }

    /// Moves to another anchor; an index outside the E-8.16 ranges is `EngineError::RngIndexRange`, never wrapped.
    /// T16.
    pub fn set_anchor(&mut self, anchor: Anchor) -> Result<(), EngineError> {
        // Implemented by T14 (CONTRACTS.md T14; T16 keeps ownership): a < 4096, i < 2^20 (j < 65536 by its type).
        if anchor.a >= ANCHOR_A_LIMIT {
            return Err(EngineError::RngIndexRange {
                what: "attack index a".into(),
                value: u64::from(anchor.a),
            });
        }
        if anchor.i >= ANCHOR_I_LIMIT {
            return Err(EngineError::RngIndexRange {
                what: "shot index i".into(),
                value: u64::from(anchor.i),
            });
        }
        self.anchor = anchor;
        Ok(())
    }

    /// The next uniform u ∈ [0, 1) of mechanic `mech` at the current anchor (E-8.16 draw rule: ordinal k uses block
    /// b = k >> 1, half k & 1). When b would be ≥ 65536, or after an earlier range error, it records
    /// `EngineError::RngIndexRange { what: "block", .. }` (the first error is kept), draws nothing and returns 0.0;
    /// the run's results are then discarded through [`McRng::check`]. T16.
    pub fn next_u(&mut self, mech: MechanicId) -> f64 {
        // Implemented by T14 (CONTRACTS.md T14; approved, T16 keeps ownership): ordinal k of (anchor, mechanic), block
        // b = k >> 1, half k & 1; m = ((x_hi << 32) | x_lo) >> 11, u = m·2^−53. The ordinal comes from the hashed
        // table (T16, R-T14-5).
        if self.error.is_some() {
            return 0.0;
        }
        let anchor = self.anchor;
        let k = self.ordinals.take(anchor, mech);
        let b = k >> 1;
        if b > u32::from(u16::MAX) {
            self.error = Some(EngineError::RngIndexRange {
                what: "block".into(),
                value: u64::from(b),
            });
            return 0.0;
        }
        let ctr = [
            self.run,
            mech.0,
            (u32::from(anchor.a) << 20) | anchor.i,
            (u32::from(anchor.j) << 16) | b,
        ];
        let x = philox4x32_10(ctr, self.key);
        let (lo, hi) = if k & 1 == 0 {
            (x[0], x[1])
        } else {
            (x[2], x[3])
        };
        let m = ((u64::from(hi) << 32) | u64::from(lo)) >> 11;
        m as f64 * UNIT_53
    }

    /// The draw of ordinal 0 of mechanic `mech` at `anchor`, without taking it or moving the current anchor: the value
    /// the first [`McRng::next_u`] of that mechanic at that anchor returns. The simulator reads a child instance's
    /// T-41 `hit_frac` draw (always its first draw of that mechanic, 08 E-8.17) before the instance is processed, to
    /// know whether its headshot-only children exist (06 E-6.24). A range error as [`McRng::set_anchor`].
    pub fn peek_first(&self, anchor: Anchor, mech: MechanicId) -> Result<f64, EngineError> {
        if anchor.a >= ANCHOR_A_LIMIT {
            return Err(EngineError::RngIndexRange {
                what: "attack index a".into(),
                value: u64::from(anchor.a),
            });
        }
        if anchor.i >= ANCHOR_I_LIMIT {
            return Err(EngineError::RngIndexRange {
                what: "shot index i".into(),
                value: u64::from(anchor.i),
            });
        }
        let ctr = [
            self.run,
            mech.0,
            (u32::from(anchor.a) << 20) | anchor.i,
            u32::from(anchor.j) << 16,
        ];
        let x = philox4x32_10(ctr, self.key);
        let m = ((u64::from(x[1]) << 32) | u64::from(x[0])) >> 11;
        Ok(m as f64 * UNIT_53)
    }

    /// The first range error of this run, if any (08 E-8.16; engine.md §8.2).
    pub fn error(&self) -> Option<&EngineError> {
        self.error.as_ref()
    }

    /// `Err` with the first range error of this run; the simulator calls it after each event.
    pub fn check(&self) -> Result<(), EngineError> {
        match &self.error {
            None => Ok(()),
            Some(e) => Err(e.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_splits_the_seed() {
        let mut ord = OrdinalTable::new();
        let rng = McRng::new(0xDEAD_BEEF_1234_5678, 3, &mut ord);
        assert_eq!(rng.key(), [0x1234_5678, 0xDEAD_BEEF]);
        assert_eq!(rng.run(), 3);
    }

    #[test]
    fn tv_08_01_philox_known_answers() {
        assert_eq!(
            philox4x32_10([0; 4], [0; 2]),
            [0x6627e8d5, 0xe169c58d, 0xbc57ac4c, 0x9b00dbd8]
        );
        assert_eq!(
            philox4x32_10([0xffff_ffff; 4], [0xffff_ffff; 2]),
            [0x408f276d, 0x41c83b0e, 0xa20bc7c6, 0x6d5451fd]
        );
        assert_eq!(
            philox4x32_10(
                [0x243f6a88, 0x85a308d3, 0x13198a2e, 0x03707344],
                [0xa4093822, 0x299f31d0]
            ),
            [0xd16cfe09, 0x94fdcceb, 0x5001e420, 0x24126ea1]
        );
    }

    #[test]
    fn tv_08_02_keyed_draws() {
        // (a) seed 0, run 3, anchor (a = 1, i = 5, j = 2), "crit_roll", ordinals 0 and 1
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(0, 3, &mut ord);
        rng.set_anchor(Anchor { a: 1, i: 5, j: 2 })
            .expect("anchor in range");
        let crit = MechanicId(0xa4bc7899);
        assert!((rng.next_u(crit) - 0.5926430734280415).abs() < 1e-15);
        assert!((rng.next_u(crit) - 0.6150167835743386).abs() < 1e-15);
        // (b) seed 0xDEADBEEF12345678, run 0, shot-level draw (a = 0, i = 0, j = 0xFFFF), "ms_pellets", ordinal 0
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(0xDEAD_BEEF_1234_5678, 0, &mut ord);
        rng.set_anchor(Anchor {
            a: 0,
            i: 0,
            j: Anchor::SHOT_LEVEL_J,
        })
        .expect("anchor in range");
        assert!((rng.next_u(MechanicId(0xf351e291)) - 0.8861288082231514).abs() < 1e-15);
    }

    #[test]
    #[allow(clippy::float_cmp)] // the same keyed draw, bit for bit
    fn peek_first_is_the_first_draw_and_takes_nothing() {
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(0, 3, &mut ord);
        let a = Anchor { a: 1, i: 5, j: 2 };
        let crit = MechanicId(0xa4bc7899);
        let peek = rng.peek_first(a, crit).expect("in range");
        assert!((peek - 0.5926430734280415).abs() < 1e-15);
        rng.set_anchor(a).expect("in range");
        assert_eq!(rng.next_u(crit), peek);
        assert!((rng.next_u(crit) - 0.6150167835743386).abs() < 1e-15);
        assert_eq!(rng.peek_first(a, crit).expect("in range"), peek);
    }

    #[test]
    fn a_fresh_draw_source_has_no_error() {
        let mut ord = OrdinalTable::new();
        let rng = McRng::new(7, 0, &mut ord);
        assert!(rng.error().is_none());
        assert!(rng.check().is_ok());
    }

    #[test]
    fn block_index_overflow_is_a_sticky_error() {
        // E-8.16: 131,072 draws of one mechanic at one anchor use blocks 0 … 65535; the next needs b = 65536, an
        // error with no wrap-around. The draw source records it and the run reports it through `check`.
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(0, 0, &mut ord);
        rng.set_anchor(Anchor { a: 0, i: 0, j: 0 })
            .expect("anchor in range");
        let m = MechanicId(0xa4bc7899);
        for _ in 0..131_072 {
            let _ = rng.next_u(m);
        }
        assert!(rng.check().is_ok());
        let _ = rng.next_u(m);
        assert!(matches!(
            rng.check(),
            Err(EngineError::RngIndexRange { .. })
        ));
    }

    #[test]
    fn anchors_out_of_range_are_errors() {
        let mut ord = OrdinalTable::new();
        let mut rng = McRng::new(0, 0, &mut ord);
        assert!(
            rng.set_anchor(Anchor {
                a: 4096,
                i: 0,
                j: 0
            })
            .is_err()
        );
        assert!(
            rng.set_anchor(Anchor {
                a: 0,
                i: 1 << 20,
                j: 0
            })
            .is_err()
        );
    }
}
