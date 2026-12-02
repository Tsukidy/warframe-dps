//! Weapon assembly (engine.md §2): kitgun and zaw parts applied to the base weapon record (06, 07 §9.9), the
//! progenitor bonus V_t of E-1 (01 §4.3, T-24), and the exalted Strength scaling factor m_str (01 E-1.1, T-31,
//! T-20/T-33). Runs once at L0. Owner: T13.

use smallvec::SmallVec;
use wfd_model::{
    Attack, AttackKey, AttackRoles, Build, Bundle, CoBehaviour, DamageType, ExaltedScaling,
    KitgunChamber, MeleeClass, ModularKind, ModularPart, NameKey, ReloadSpec, ShotType, StatusType,
    StrengthMode, Toggles, Weapon, WeaponId, ZawHand, ZawStrike,
};

use crate::error::EngineError;
use crate::spec_constants::{
    MELEE_FR_TOL_WIKI, PROGENITOR_V10_SCALE, ZAW_HEAVY_SLAM_FACTOR, ZAW_PLAGUE_SPLIT_TYPES,
    ZAW_SLAM_SC,
};

/// The weapon a scenario evaluates, with its modular parts and scenario-level base modifiers applied.
#[derive(Debug, Clone, PartialEq)]
pub struct AssembledWeapon {
    /// The bundle record the weapon came from.
    pub id: WeaponId,
    /// The assembled record: attacks with kitgun chamber + grip + loader or zaw strike + grip + link stats applied.
    pub weapon: Weapon,
    /// Progenitor element and its value v of E-1 (`V_t = v·Σ B0` for t = e_v); `None` without a progenitor.
    pub progenitor: Option<ProgenitorBonus>,
    /// m_str per attack of `weapon.attacks` (index = `AttackIdx`): Str·R_r for the attacks of a model-1 exalted
    /// weapon (01 E-1.1, Table 4.3-A), with R_r from the attack's own table `Attack.exalted_s` when it has one
    /// (Noctua's active attack) and from `Weapon.exalted` otherwise; 1 for every other attack and weapon. Per attack
    /// since contract review N-3 (pass 3; was one `f64` per weapon, which `Attack.exalted_s` of M-1 contradicts). The
    /// model 2 and 3 terms (`A += m_r·Str − 1`, `A += p_r·Str`) are not here: T13 adds them to the A bucket
    /// (`ABuckets.a`, `base_scalar`).
    pub m_str: SmallVec<[f64; 4]>,
}

impl AssembledWeapon {
    /// m_str of `atk`, an attack of the assembled record (matched by `Attack.key`); 1 when the attack is not found
    /// or `m_str` has no entry for it.
    pub fn m_str_of(&self, atk: &Attack) -> f64 {
        self.weapon
            .attacks
            .iter()
            .position(|a| a.key == atk.key)
            .and_then(|i| self.m_str.get(i).copied())
            .unwrap_or(1.0)
    }
}

/// The progenitor bonus of E-1 (01 §4.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProgenitorBonus {
    /// The element e_v.
    pub element: DamageType,
    /// The fraction v.
    pub v: f64,
}

/// Assembles the build's weapon for a scenario (parts of `build.variant`, progenitor T-24, exalted rank T-31 and
/// Strength T-20/T-33). T13.
///
/// - Kitgun (06 E-6.30): the chamber's per-grip damage map, fire rate, charge time and range; CC0, CDM0, SC0 = the
///   chamber's plus the loader's; Mag0 = the chamber's magazine of the loader's tier; R0 = the loader's reload.
///   `build.variant.kitgun` names (grip, loader).
/// - Zaw (07 E-7.42): strike + grip + link with the grip's hand type τ; class `Z_s.Type[τ]`; `B_zaw = (Σ_t Z_s.Damage_t
///   + Z_g.Damage + Z_l.Damage)·Z_s.Multi[τ].Base` spread over the strike's types (Plague Keewar and Kripath: the
///   added damage split equally over their four types); CC0 = strike + link, CDM0 = strike, SC0 = strike + link;
///   FR_src = grip + link + strike speed (snapped by E-7.1 in `melee_resolved`). Every attack with the strike's types
///   (light, heavy, slide) takes the assembled base; a slam takes `Leap·B_zaw` Impact and a heavy slam `3·B_zaw`
///   Blast (07 §9.9, Decision UNVERIFIED, OQ-719) when the record has them. `build.variant.zaw` names (grip, link).
/// - Progenitor (01 E-1.2, T-24): `build.variant.progenitor` on a weapon with a `progenitor` spec, v = v10/1000.
/// - m_str (01 E-1.1, T-31): model 1 `Str·R_r` with `R_r = s_r/s_3` from the attack's own table when it has one
///   (Noctua), else the weapon's; Str = T-20 under T-33 `manual`, 1 under `derive` (the build's Strength is an L2
///   finalizer; L3 multiplies the model-1 base by it, [`m_str_derive_factor`]).
///
/// A modular weapon without its parts, or a part index the bundle lacks, is `EngineError::MissingData`. T13.
pub fn assemble(
    b: &Bundle,
    build: &Build,
    toggles: &Toggles,
) -> Result<AssembledWeapon, EngineError> {
    let missing = |what: &str| EngineError::MissingData { what: what.into() };
    let src = b
        .weapons
        .get(build.weapon.idx())
        .ok_or_else(|| missing("weapon"))?;
    // L3 resolves an attack record of every build attack (`resolve::point`): a weapon without one is missing data.
    if src.attacks.is_empty() {
        return Err(missing("weapon attacks"));
    }
    let mut weapon = src.clone();
    if let Some(m) = &src.modular {
        match m.kind {
            ModularKind::Kitgun => {
                let chamber = b
                    .modular
                    .chambers
                    .get(usize::from(m.base))
                    .ok_or_else(|| missing("kitgun chamber"))?;
                let (g, l) = build
                    .variant
                    .kitgun
                    .ok_or_else(|| missing("variant.kitgun (grip, loader)"))?;
                let loader = b
                    .modular
                    .loaders
                    .get(usize::from(l))
                    .ok_or_else(|| missing("kitgun loader"))?;
                assemble_kitgun(&mut weapon, chamber, g, loader)?;
            }
            ModularKind::Zaw => {
                let strike = b
                    .modular
                    .strikes
                    .get(usize::from(m.base))
                    .ok_or_else(|| missing("zaw strike"))?;
                let (g, l) = build
                    .variant
                    .zaw
                    .ok_or_else(|| missing("variant.zaw (grip, link)"))?;
                let grip = b
                    .modular
                    .grips
                    .get(usize::from(g))
                    .ok_or_else(|| missing("zaw grip"))?;
                let link = b
                    .modular
                    .links
                    .get(usize::from(l))
                    .ok_or_else(|| missing("zaw link"))?;
                let z = zaw_assemble(strike, grip, link);
                apply_zaw(&mut weapon, &z);
            }
        }
    }
    let progenitor = match (&weapon.progenitor, &build.variant.progenitor) {
        (Some(_), Some(p)) => Some(ProgenitorBonus {
            element: p.element,
            v: f64::from(p.v10) / PROGENITOR_V10_SCALE,
        }),
        _ => None,
    };
    let str_l0 = match toggles.strength_mode {
        StrengthMode::Manual => toggles.strength,
        StrengthMode::Derive => 1.0,
    };
    let m_str = weapon
        .attacks
        .iter()
        .map(|a| model1_rank_factor(&weapon, a, toggles.exalted_rank).map_or(1.0, |r| r * str_l0))
        .collect();
    Ok(AssembledWeapon {
        id: build.weapon,
        weapon,
        progenitor,
        m_str,
    })
}

/// R_r = s_r/s_3 of 01 E-1.1 model 1 for `atk` (its own `exalted_s` table, else the weapon's), `None` for every other
/// model or a weapon that is not exalted. A rank above 3 reads rank 3.
pub fn model1_rank_factor(w: &Weapon, atk: &Attack, rank: u8) -> Option<f64> {
    let s = match (&atk.exalted_s, &w.exalted) {
        (Some(s), Some(ExaltedScaling::BaseXStr { .. })) => *s,
        (_, Some(ExaltedScaling::BaseXStr { s })) => *s,
        _ => return None,
    };
    let r = usize::from(rank.min(3));
    Some(if s[3] != 0.0 { s[r] / s[3] } else { 1.0 })
}

/// The factor L3 applies to the model-1 base under T-33 `derive`: the build's Strength `1 + Σ strength` (04 E-4.10),
/// since `assemble` stored m_str with Str = 1 (the Strength is an L2 finalizer); 1 under `manual` or for any other
/// weapon.
pub fn m_str_derive_factor(w: &AssembledWeapon, toggles: &Toggles, strength_sum: f64) -> f64 {
    match (toggles.strength_mode, &w.weapon.exalted) {
        (StrengthMode::Derive, Some(ExaltedScaling::BaseXStr { .. })) => 1.0 + strength_sum,
        _ => 1.0,
    }
}

/// 06 E-6.30 on the record of a kitgun chamber.
fn assemble_kitgun(
    w: &mut Weapon,
    c: &KitgunChamber,
    grip: u16,
    loader: &ModularPart,
) -> Result<(), EngineError> {
    let by_grip =
        c.by_grip
            .iter()
            .find(|x| x.grip == grip)
            .ok_or_else(|| EngineError::MissingData {
                what: "kitgun chamber stats for the grip".into(),
            })?;
    for a in w.attacks.iter_mut() {
        a.base = by_grip.damage;
        a.fire.rate = by_grip.fire_rate;
        a.fire.charge_time = by_grip.charge_time;
        if by_grip.range.is_some() {
            a.range = by_grip.range;
        }
        a.cc = c.cc + loader.cc;
        a.cd = c.cd + loader.cd;
        a.sc = c.sc + loader.sc;
    }
    let mag = loader
        .magazine_tier
        .as_deref()
        .and_then(|t| c.magazine_by_tier.get(t))
        .copied()
        .ok_or_else(|| EngineError::MissingData {
            what: "kitgun magazine of the loader's tier".into(),
        })?;
    if let Some(m) = w.magazine.as_mut() {
        m.size = mag;
    }
    if let Some(r0) = loader.reload {
        w.reload = ReloadSpec::Standard { time: r0 };
    }
    Ok(())
}

/// The assembled values of a zaw (07 E-7.42).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZawAssembly {
    /// The hand type τ of the grip.
    pub hand: ZawHand,
    /// The class `Z_s.Type[τ]`.
    pub class: MeleeClass,
    /// B_zaw.
    pub b_zaw: f64,
    /// B0_t of the strike attacks.
    pub base: wfd_model::DamageVec,
    /// CC0 = strike + link.
    pub cc0: f64,
    /// CDM0 = strike.
    pub cdm0: f64,
    /// SC0 = strike + link.
    pub sc0: f64,
    /// FR_src = grip + link + strike speed (before the E-7.1 snap).
    pub fr_src: f64,
    /// `Z_s.Multi[τ].Leap` (the slam multiplier).
    pub leap: f64,
}

/// 07 E-7.42: strike + grip + link. A grip without a hand type is one-handed. T13.
pub fn zaw_assemble(strike: &ZawStrike, grip: &ModularPart, link: &ModularPart) -> ZawAssembly {
    let hand = grip.hand.unwrap_or(ZawHand::OneHanded);
    let h = match hand {
        ZawHand::OneHanded => 0,
        ZawHand::TwoHanded => 1,
    };
    let sum: f64 = strike.damage.iter().sum();
    let b_zaw = (sum + grip.damage + link.damage) * strike.multi[h].base;
    let mut base = strike.damage;
    if strike.plague_split {
        let add = (b_zaw - sum) / ZAW_PLAGUE_SPLIT_TYPES;
        for x in base.iter_mut().filter(|x| **x != 0.0) {
            *x += add;
        }
    } else if sum != 0.0 {
        for x in base.iter_mut() {
            *x = *x * b_zaw / sum;
        }
    }
    ZawAssembly {
        hand,
        class: strike.class[h],
        b_zaw,
        base,
        cc0: strike.cc + link.cc,
        cdm0: strike.cd,
        sc0: strike.sc + link.sc,
        fr_src: grip.speed + link.speed + strike.speed,
        leap: strike.multi[h].leap,
    }
}

/// Writes a zaw assembly into the strike's weapon record. The zaw slam and heavy slam are not in the data (07 §9.9):
/// a record without them gets them appended (the next attack indices, slugs `slam_attack` and `heavy_slam_attack`,
/// cloned from the Normal Attack, radial (`ShotType::Aoe`), CO `none` as every slam, 04 D2); a record that has them
/// (a pipeline that synthesizes them) is rewritten. Either way: `Slam Attack` = Leap·B_zaw Impact with forced Impact,
/// `Heavy Slam Attack` = 3·B_zaw Blast with forced Lifted, the strike's CC and CDM, SC 0.10 (Decision, UNVERIFIED,
/// OQ-719). The class falloff radius is not a data field: the synthesized slams carry no falloff record, which the
/// single-target evaluation at the epicentre does not need (d_aoe = 0, Φ = 1; 07 E-7.32, 06 §8.2).
fn apply_zaw(w: &mut Weapon, z: &ZawAssembly) {
    // E-7.1: FR_w is the snapped FR_src (the zaw sum takes the wiki tolerance 0.005); `MeleeData.fr_base` holds FR_w,
    // and so does every attack's `fire.rate` (the strike record's own rates are the strike's alone).
    let fr_w = crate::resolve::melee::snap_base_speed(z.fr_src, MELEE_FR_TOL_WIKI);
    let normal = w
        .attacks
        .iter()
        .position(|a| a.roles.contains(AttackRoles::NORMAL))
        .unwrap_or(0);
    for (role, slug) in [
        (AttackRoles::SLAM, "slam_attack"),
        (AttackRoles::HEAVY_SLAM, "heavy_slam_attack"),
    ] {
        if w.attacks.iter().any(|a| a.roles.contains(role)) {
            continue;
        }
        let (Some(src), Ok(idx)) = (w.attacks.get(normal), u8::try_from(w.attacks.len())) else {
            continue;
        };
        let mut a = src.clone();
        a.key = AttackKey {
            slug: slug.into(),
            idx,
        };
        a.name = NameKey::new(format!("{}#{slug}", w.unique_name.as_str()));
        a.roles = role;
        a.shot = ShotType::Aoe;
        a.parent = None;
        a.multishot = 1.0;
        a.falloff = None;
        a.radius = None;
        a.range = None;
        a.co.behaviour = CoBehaviour::None;
        a.synthesized = None;
        a.is_heavy = None;
        a.passives.clear();
        w.attacks.push(a);
    }
    for a in w.attacks.iter_mut() {
        if a.roles.contains(AttackRoles::HEAVY_SLAM) {
            // 07 §9.9: `Heavy Slam Attack` = 3·B_zaw Blast with forced Lifted (Decision, OQ-719).
            let mut v = [0.0; wfd_model::N_DT];
            v[DamageType::BLA.index()] = ZAW_HEAVY_SLAM_FACTOR * z.b_zaw;
            a.base = v;
            a.forced = SmallVec::from_slice(&[StatusType::LIF]);
            a.sc = ZAW_SLAM_SC;
        } else if a.roles.contains(AttackRoles::SLAM) {
            // 07 §9.9: `Slam Attack` = Leap·B_zaw Impact with forced Impact (Decision, OQ-719).
            let mut v = [0.0; wfd_model::N_DT];
            v[DamageType::IMP.index()] = z.leap * z.b_zaw;
            a.base = v;
            a.forced = SmallVec::from_slice(&[StatusType::IMP]);
            a.sc = ZAW_SLAM_SC;
        } else {
            a.base = z.base;
            a.sc = z.sc0;
        }
        a.cc = z.cc0;
        a.cd = z.cdm0;
        a.fire.rate = fr_w;
    }
    if let Some(md) = w.melee.as_mut() {
        md.class = z.class;
        md.fr_base = fr_w;
    }
}

#[cfg(test)]
// Exact comparisons are intended: the assembled values are copies of the data (no arithmetic).
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::compile::testkit::{build, mini};
    use wfd_model::{ModularKind, ProgenitorPick};

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(1.0)
    }

    fn modular(b: &Bundle, kind: ModularKind) -> &Weapon {
        b.weapons
            .iter()
            .find(|w| w.modular.as_ref().is_some_and(|m| m.kind == kind))
            .expect("fixture modular weapon")
    }

    /// 07 E-7.42 on the fixture zaw (TV-07-07 first row, Balla + Peye + Jai): B_zaw 216, IMP 10.8, PUN 129.6, SLA 75.6,
    /// FR_src 1.166 → FR_w 70/60, CC0 0.18, SC0 0.18, class Dagger.
    #[test]
    fn assemble_zaw_tv_07_07_balla_peye_jai() {
        let b = mini();
        let w = modular(&b, ModularKind::Zaw);
        let mut bd = build(w);
        bd.variant.zaw = Some((0, 0));
        let a = assemble(&b, &bd, &Toggles::default()).expect("zaw assembles");
        let atk = &a.weapon.attacks[0];
        assert!(close(atk.base[DamageType::IMP.index()], 10.8));
        assert!(close(atk.base[DamageType::PUN.index()], 129.6));
        assert!(close(atk.base[DamageType::SLA.index()], 75.6));
        assert!(close(atk.base.iter().sum::<f64>(), 216.0));
        assert!(close(atk.cc, 0.18) && close(atk.sc, 0.18));
        let md = a.weapon.melee.as_ref().expect("melee data");
        assert!(close(md.fr_base * 60.0, 70.0));
        assert_eq!(md.class, MeleeClass::Dagger);
        // The heavy attack synthesized from the normal attack takes the same base.
        assert_eq!(a.weapon.attacks[1].base, atk.base);
        // Every attack runs at FR_w (E-7.1 on the zaw sum).
        assert!(
            a.weapon
                .attacks
                .iter()
                .all(|x| close(x.fire.rate * 60.0, 70.0))
        );
        // 07 §9.9: the record has no slams, so assembly appends them: Slam Attack = Leap·B_zaw = 2 × 216 Impact with
        // forced Impact, Heavy Slam Attack = 3 × 216 Blast with forced Lifted, the strike's CC and CDM, SC 0.10, radial,
        // CO `none`; m_str covers them.
        assert_eq!(a.weapon.attacks.len(), 4);
        assert_eq!(a.m_str.len(), 4);
        for (i, role, ty, total, forced) in [
            (
                2,
                AttackRoles::SLAM,
                DamageType::IMP,
                432.0,
                StatusType::IMP,
            ),
            (
                3,
                AttackRoles::HEAVY_SLAM,
                DamageType::BLA,
                648.0,
                StatusType::LIF,
            ),
        ] {
            let s = &a.weapon.attacks[i];
            assert_eq!((s.key.idx, s.roles), (i as u8, role));
            assert!(close(s.base[ty.index()], total) && close(s.base.iter().sum::<f64>(), total));
            assert_eq!(s.forced.as_slice(), &[forced]);
            assert!(close(s.cc, 0.18) && close(s.cd, atk.cd) && close(s.sc, 0.10));
            assert_eq!(s.shot, wfd_model::ShotType::Aoe);
            assert_eq!(s.co.behaviour, CoBehaviour::None);
        }
        // A record that already has its slams (a pipeline that synthesizes them) is rewritten, not extended.
        let mut b2 = b.clone();
        let wi = b2.weapons.iter().position(|x| x.id == w.id).expect("index");
        b2.weapons[wi] = a.weapon.clone();
        let again = assemble(&b2, &bd, &Toggles::default()).expect("zaw assembles");
        assert_eq!(again.weapon.attacks.len(), 4);
        assert!(close(again.weapon.attacks[2].sc, 0.10));
        // Without its parts the zaw cannot be assembled.
        bd.variant.zaw = None;
        assert!(matches!(
            assemble(&b, &bd, &Toggles::default()),
            Err(EngineError::MissingData { .. })
        ));
    }

    /// 06 E-6.30 on the fixture kitgun (Catchmoon chamber, grip index 1, the loader): the chamber's per-grip damage and
    /// fire rate, CC0/CDM0/SC0 = chamber + loader, Mag0 of the loader's tier, R0 the loader's reload.
    #[test]
    fn assemble_kitgun_e_6_30() {
        let b = mini();
        let w = modular(&b, ModularKind::Kitgun);
        let mut bd = build(w);
        bd.variant.kitgun = Some((1, 0));
        let a = assemble(&b, &bd, &Toggles::default()).expect("kitgun assembles");
        let c = &b.modular.chambers[0];
        let g = c.by_grip.iter().find(|x| x.grip == 1).expect("grip 1");
        let l = &b.modular.loaders[0];
        let atk = &a.weapon.attacks[0];
        assert_eq!(atk.base, g.damage);
        assert!(close(atk.fire.rate, g.fire_rate));
        assert!(
            close(atk.cc, c.cc + l.cc) && close(atk.cd, c.cd + l.cd) && close(atk.sc, c.sc + l.sc)
        );
        let tier = l.magazine_tier.as_deref().expect("tier");
        assert!(close(
            a.weapon.magazine.as_ref().expect("magazine").size,
            c.magazine_by_tier[tier]
        ));
        assert_eq!(
            a.weapon.reload,
            ReloadSpec::Standard {
                time: l.reload.expect("loader reload")
            }
        );
    }

    /// 01 E-1.1 model 1 (Glory: s = 75 / 100 / 125 / 150) and E-1.2 (progenitor): m_str = Str·s_r/s_3 at T-31 rank r;
    /// a progenitor pick on a weapon with a progenitor spec gives v = v10/1000.
    #[test]
    fn assemble_exalted_rank_and_progenitor() {
        let b = mini();
        let glory = b
            .weapons
            .iter()
            .find(|w| matches!(w.exalted, Some(ExaltedScaling::BaseXStr { .. })))
            .expect("exalted fixture weapon");
        let bd = build(glory);
        let mut t = Toggles {
            strength: 1.5,
            ..Toggles::default()
        };
        t.exalted_rank = 1;
        let a = assemble(&b, &bd, &t).expect("assembles");
        let s = match &glory.exalted {
            Some(ExaltedScaling::BaseXStr { s }) => *s,
            _ => unreachable!(),
        };
        let atk0 = &a.weapon.attacks[0];
        let expect = match atk0.exalted_s {
            Some(own) => 1.5 * own[1] / own[3],
            None => 1.5 * s[1] / s[3],
        };
        assert!(close(a.m_str_of(atk0), expect));
        let kuva = b
            .weapons
            .iter()
            .find(|w| w.progenitor.is_some())
            .expect("progenitor fixture weapon");
        let mut bd = build(kuva);
        bd.variant.progenitor = Some(ProgenitorPick {
            element: DamageType::HEA,
            v10: 600,
        });
        let a = assemble(&b, &bd, &Toggles::default()).expect("assembles");
        assert_eq!(
            a.progenitor,
            Some(ProgenitorBonus {
                element: DamageType::HEA,
                v: 0.6
            })
        );
    }
}
