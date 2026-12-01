//! Body parts and head-crit capability (05 §4.3; 02 E-2.8, E-2.10): the T-03 part (`body`, `head`, `weak_point`,
//! `part(<name>)`), weak spots of T-32, faction head rules (05 §4.3), Critical Promotion and `crit_disabled` parts.
//! Owner: T07.
//!
//! The part records are data (`Enemy.parts`, built by the data pipeline from the body-part tables, the Multis strings
//! and the hand rows of 05 §4.3); the engine only selects. A record without parts gets the faction default of 05 §4.3
//! F (`Rules.body_parts.faction_heads`). The weak spots of T-32 are a `Spot`-stage factor of 02 E-2.10 on the part
//! chosen here (T13), not a part of their own.

use smallvec::SmallVec;
use wfd_model::{BodyPart, HitLocation, NameKey, PartColumn, Rules};

use crate::enemy::dr::EnemyNotes;
use crate::enemy::scaling::{PartFlags, ScaledPart};

/// The part names of the 05 §4.3 F faction default and of the `body` rule ("the `general` part named `Body`").
const BODY: &str = "Body";
const HEAD: &str = "Head";

/// The parts of 05 §4.3 F for a record without part data: `{Head, weak_point}` with the faction's head multiplier
/// and head-crit factor, and `{Body, P = 1, h = 1, general}` (the first matching `faction_heads` row; a row with no
/// factions is the fallback; without any row the head is P = 1, h = 1).
pub fn faction_default_parts(rules: &Rules, faction_slug: &str) -> SmallVec<[BodyPart; 4]> {
    let row = rules
        .body_parts
        .faction_heads
        .iter()
        .find(|r| r.factions.iter().any(|f| &**f == faction_slug))
        .or_else(|| {
            rules
                .body_parts
                .faction_heads
                .iter()
                .find(|r| r.factions.is_empty())
        });
    let (head_mult, headcrit) = row.map_or((1.0, 1.0), |r| (r.head_mult, r.headcrit));
    let part = |name: &str, column, mult, wp, head, h, default| BodyPart {
        name: NameKey::new(name),
        column,
        part_mult: mult,
        is_weak_point: wp,
        is_head: head,
        headcrit: h,
        tier_add: 0,
        crit_disabled: false,
        wp_bonus_ok: true,
        part_dr: 0.0,
        status_ok: true,
        non_body: false,
        no_armor: false,
        no_faction_mod: false,
        is_default: default,
    };
    let mut out = SmallVec::new();
    out.push(part(
        HEAD,
        PartColumn::WeakPoint,
        head_mult,
        true,
        true,
        headcrit,
        false,
    ));
    out.push(part(
        BODY,
        PartColumn::General,
        1.0,
        false,
        false,
        1.0,
        true,
    ));
    out
}

/// The `body` part of 05 §4.3: the part with `is_default` (the hand row's `default_part`); else the `general` part
/// named `Body`; else the first `general` part with P = 1 in list order (MOA: Legs); else the first part. A
/// `non_body` part is never the body part. `None` only for an empty list (or one of `non_body` parts only).
#[allow(clippy::float_cmp)] // "P = 1" is an exact data value (05 §4.3)
pub fn body_part(parts: &[BodyPart]) -> Option<usize> {
    let ok = |p: &&BodyPart| !p.non_body;
    let pos = |f: &dyn Fn(&BodyPart) -> bool| parts.iter().position(|p| ok(&p) && f(p));
    pos(&|p| p.is_default)
        .or_else(|| pos(&|p| p.column == PartColumn::General && p.name.as_str() == BODY))
        .or_else(|| pos(&|p| p.column == PartColumn::General && p.part_mult == 1.0))
        .or_else(|| pos(&|_| true))
}

/// The T-03 part of 05 §4.3 (00 §6.1 T-03), deterministic in list order, and the note of a fallback: `head` = the
/// first `is_head` part that is not `non_body` (none: the body, `NO_HEAD_PART`); `weak_point` = the first
/// `is_weak_point` part that is not a head (a `non_body` weak point qualifies; none: the body, `NO_WEAK_POINT`);
/// `part(<name>)` = the part of that name (none: the body, `PART_UNKNOWN`, an input error that
/// [`crate::enemy::try_scale_enemy`] rejects); `body` = [`body_part`].
pub fn select_part(parts: &[BodyPart], loc: &HitLocation) -> (Option<usize>, EnemyNotes) {
    let body = body_part(parts);
    match loc {
        HitLocation::Body => (body, EnemyNotes::NONE),
        HitLocation::Head => match parts.iter().position(|p| p.is_head && !p.non_body) {
            Some(i) => (Some(i), EnemyNotes::NONE),
            None => (body, EnemyNotes::NO_HEAD_PART),
        },
        HitLocation::WeakPoint => match parts.iter().position(|p| p.is_weak_point && !p.is_head) {
            Some(i) => (Some(i), EnemyNotes::NONE),
            None => (body, EnemyNotes::NO_WEAK_POINT),
        },
        HitLocation::Part(name) => match parts.iter().position(|p| &p.name == name) {
            Some(i) => (Some(i), EnemyNotes::NONE),
            None => (body, EnemyNotes::PART_UNKNOWN),
        },
    }
}

/// The scaled form of a part (05 §4.3). With T-28 off (`unique_dr` false) `part_dr` is 0 (05 §15.5). The part's
/// other flags are [`part_flags`] (`ScaledPart` keeps the frozen field set of T02a; CONTRACTS.md "T07").
pub fn scaled_part(p: &BodyPart, unique_dr: bool) -> ScaledPart {
    ScaledPart {
        multiplier: p.part_mult,
        headcrit: p.headcrit,
        tier_add: p.tier_add,
        weak_point: p.is_weak_point,
        headshot: p.is_head && !p.non_body,
        non_body: p.non_body,
        crit_disabled: p.crit_disabled,
        part_dr: if unique_dr { p.part_dr } else { 0.0 },
    }
}

/// The flags of a part that [`ScaledPart`] does not carry (05 §4.3, E-5.24): `no_armor` and `no_faction_mod`
/// (implied by `non_body`), `status_ok` (cleared by `non_body`), `wp_bonus_ok`. Addition (T07).
pub fn part_flags(p: &BodyPart) -> PartFlags {
    PartFlags {
        no_armor: p.no_armor || p.non_body,
        no_faction_mod: p.no_faction_mod || p.non_body,
        status_ok: p.status_ok && !p.non_body,
        wp_bonus_ok: p.wp_bonus_ok,
    }
}

// Exact comparisons are the contract of these vectors (binary32 bit for bit, 05 §24; exact data values).
#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    fn part(name: &str, column: PartColumn, mult: f64, wp: bool, head: bool, h: f64) -> BodyPart {
        BodyPart {
            name: NameKey::new(name),
            column,
            part_mult: mult,
            is_weak_point: wp,
            is_head: head,
            headcrit: h,
            tier_add: 0,
            crit_disabled: false,
            wp_bonus_ok: true,
            part_dr: 0.0,
            status_ok: true,
            non_body: false,
            no_armor: false,
            no_faction_mod: false,
            is_default: false,
        }
    }

    /// TV-05-32: part selection on Nox, MOA, Juggernaut, Jordas Golem and Isolator Bursa (part lists as 05 §4.3
    /// describes them).
    #[test]
    fn enemy_tv_05_32_part_selection() {
        use PartColumn::*;
        // Nox: Body 1x; Weak Point Helmet 2x (headshot, headcrit), Head 3x.
        let nox = [
            part("Body", General, 1.0, false, false, 1.0),
            part("Helmet", WeakPoint, 2.0, true, true, 2.0),
            part("Head", WeakPoint, 3.0, true, true, 2.0),
        ];
        let (i, n) = select_part(&nox, &HitLocation::Head);
        assert_eq!(
            (nox[i.unwrap()].name.as_str(), n),
            ("Helmet", EnemyNotes::NONE)
        );
        let (i, _) = select_part(&nox, &HitLocation::Part(NameKey::new("Head")));
        assert_eq!(nox[i.unwrap()].part_mult, 3.0);
        // MOA: Legs 1x, Gun 0.5x; Head 1x* (no headcrit), Fanny Pack 3x*† (weak point, not a head).
        let moa = [
            part("Legs", General, 1.0, false, false, 1.0),
            part("Gun", General, 0.5, false, false, 1.0),
            part("Head", WeakPoint, 1.0, true, true, 1.0),
            part("Fanny Pack", WeakPoint, 3.0, true, false, 1.0),
        ];
        assert_eq!(select_part(&moa, &HitLocation::Head).0, Some(2));
        assert_eq!(select_part(&moa, &HitLocation::WeakPoint).0, Some(3));
        assert_eq!(select_part(&moa, &HitLocation::Body).0, Some(0));
        // Juggernaut: no head, no weak point (maw and belly are Other-column bodyshots): fallbacks with flags.
        let jugg = [
            part("Body", General, 1.0, false, false, 2.0),
            part("Maw", Other, 10.0, false, false, 4.0),
            part("Belly", Other, 10.0, false, false, 4.0),
        ];
        assert_eq!(
            select_part(&jugg, &HitLocation::Head),
            (Some(0), EnemyNotes::NO_HEAD_PART)
        );
        assert_eq!(
            select_part(&jugg, &HitLocation::WeakPoint),
            (Some(0), EnemyNotes::NO_WEAK_POINT)
        );
        let (i, _) = select_part(&jugg, &HitLocation::Part(NameKey::new("Maw")));
        let maw = scaled_part(&jugg[i.unwrap()], true);
        assert_eq!(
            (maw.multiplier, maw.headcrit, maw.headshot, maw.weak_point),
            (10.0, 4.0, false, false)
        );
        assert_eq!(
            select_part(&jugg, &HitLocation::Part(NameKey::new("Tail"))),
            (Some(0), EnemyNotes::PART_UNKNOWN)
        );
        // Jordas Golem: hand row default_part = Engines (Body 0x).
        let mut engines = part("Engines", General, 1.0, false, false, 2.0);
        engines.is_default = true;
        let jordas = [part("Body", General, 0.0, false, false, 2.0), engines];
        assert_eq!(body_part(&jordas), Some(1));
        // Isolator Bursa: default part Front 0.4.
        let mut front = part("Front", General, 0.4, false, false, 1.0);
        front.is_default = true;
        let bursa = [part("Body", General, 1.0, false, false, 1.0), front];
        assert_eq!(bursa[body_part(&bursa).unwrap()].part_mult, 0.4);
        // Eidolon: body P 2, h 2 (per-enemy page, EC-05-49); a radial hit uses the body part: non-crit ×2, a yellow
        // crit with CDM 2 has c = 1 + (h·CDM − 1) = 4, ×8 (the crit factor itself is 02's, T13).
        let mut eb = part("Body", General, 2.0, false, false, 2.0);
        eb.is_default = true;
        let eidolon = [eb, part("Head", WeakPoint, 3.0, true, true, 2.0)];
        let b = scaled_part(&eidolon[body_part(&eidolon).unwrap()], true);
        assert_eq!(b.multiplier * (1.0 + (b.headcrit * 2.0 - 1.0)), 8.0);
        // Scaldra Dedicant: Upper Body 2x (headcrit), Arms 1x, Legs 1x: the first General part with P = 1.
        let dedicant = [
            part("Upper Body", General, 2.0, false, false, 2.0),
            part("Arms", General, 1.0, false, false, 1.0),
            part("Legs", General, 1.0, false, false, 1.0),
        ];
        assert_eq!(body_part(&dedicant), Some(1));
    }

    /// TV-05-41, TV-05-42: Hemocyte's body is its head weak spot (the outer skin, P 0, is never chosen); a `non_body`
    /// part is never the body part or the T-03 head, and implies no armor, no φ and no status.
    #[test]
    fn enemy_tv_05_41_and_42_special_parts() {
        use PartColumn::*;
        let mut spot = part("Head Weak Spot", WeakPoint, 1.0, true, true, 2.0);
        spot.is_default = true;
        let hemocyte = [part("Outer Skin", General, 0.0, false, false, 1.0), spot];
        let b = body_part(&hemocyte).unwrap();
        assert_eq!((hemocyte[b].part_mult, hemocyte[b].headcrit), (1.0, 2.0));
        let mut shield = part("Shield", Other, 1.0, false, false, 1.0);
        shield.non_body = true;
        shield.is_default = true;
        let symbilyst = [
            shield.clone(),
            part("Body", General, 1.0, false, false, 1.0),
        ];
        assert_eq!(body_part(&symbilyst), Some(1));
        let sp = scaled_part(&shield, true);
        assert!(!sp.headshot && sp.non_body);
        let f = part_flags(&shield);
        assert!(f.no_armor && f.no_faction_mod && !f.status_ok && f.wp_bonus_ok);
        assert_eq!(part_flags(&symbilyst[1]), PartFlags::default());
    }

    /// 05 §4.3 F: a record without part data gets `{Head, weak_point}` and `{Body}`; T-28 off zeroes part DR.
    #[test]
    fn enemy_faction_default_parts_and_part_dr() {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/fixtures/mini/rules.json"))
                .unwrap();
        let p = faction_default_parts(&rules, "corpus");
        assert_eq!(
            (p[0].part_mult, p[0].headcrit, p[0].is_head),
            (3.0, 1.0, true)
        );
        assert_eq!(body_part(&p), Some(1));
        let p = faction_default_parts(&rules, "murmur");
        assert_eq!(p[0].part_mult, 1.5);
        let p = faction_default_parts(&rules, "no_such_faction");
        assert_eq!((p[0].part_mult, p[0].headcrit), (3.0, 1.0));
        let mut backpack = part("Backpack", PartColumn::Other, 1.0, false, false, 1.0);
        backpack.part_dr = 0.30;
        assert_eq!(scaled_part(&backpack, true).part_dr, 0.30);
        assert_eq!(scaled_part(&backpack, false).part_dr, 0.0);
    }
}
