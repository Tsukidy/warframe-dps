//! Name normalisation shared by the derive steps: slugs, damage-type and proc names, polarities, rarities, wiki
//! trigger strings (06 §4.2), shot types.

use wfd_model::{CrowdControl, DamageType, Polarity, Rarity, ShotType, StatusType, Trigger};

/// The slug rule of the bundle (attack keys, synthetic uniqueNames `wfd:enemy/<sub-module>/<slug>`, domain-model.md
/// §2; the enemy slug function of T10-2): ASCII-lowercase; every run of characters other than `a-z0-9` becomes one
/// `_`; leading and trailing `_` dropped; letters with diacritics lose them first (`é` → `e`). `"Heavy Slam Attack"` →
/// `heavy_slam_attack`, `"Executioner Garesh"` → `executioner_garesh`, `"Kuva Trokarian"` → `kuva_trokarian`,
/// `"3.5x Zoom Radial Attack"` → `3_5x_zoom_radial_attack`. An empty result is `_`.
pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for ch in s.chars() {
        let ch = fold_diacritic(ch);
        if ch.is_ascii_alphanumeric() {
            if gap && !out.is_empty() {
                out.push('_');
            }
            gap = false;
            out.push(ch.to_ascii_lowercase());
        } else {
            gap = true;
        }
    }
    if out.is_empty() { "_".into() } else { out }
}

fn fold_diacritic(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'A',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'È' | 'É' | 'Ê' | 'Ë' => 'E',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        _ => c,
    }
}

/// The damage type of a wiki damage-map key (`"Impact"`, `"Heat"`, `"Void"`, `"True"`, …).
pub fn damage_type(name: &str) -> Option<DamageType> {
    Some(match name.trim() {
        "Impact" => DamageType::IMP,
        "Puncture" => DamageType::PUN,
        "Slash" => DamageType::SLA,
        "Heat" => DamageType::HEA,
        "Cold" => DamageType::COL,
        "Electricity" => DamageType::ELE,
        "Toxin" => DamageType::TOX,
        "Blast" => DamageType::BLA,
        "Radiation" => DamageType::RAD,
        "Gas" => DamageType::GAS,
        "Magnetic" => DamageType::MAG,
        "Viral" => DamageType::VIR,
        "Corrosive" => DamageType::COR,
        "Void" => DamageType::VOI,
        "Tau" => DamageType::TAU,
        "True" => DamageType::TRU,
        "Cinematic" => DamageType::CIN,
        "Finisher" => DamageType::FIN,
        _ => return None,
    })
}

/// A forced-proc name of the data after 03 §4.2 (02 §4.7 normalisation: spaces removed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcName {
    /// A status type.
    Status(StatusType),
    /// Crowd control only (kept on hit records where the model has a field).
    Cc(Option<CrowdControl>),
}

/// 03 §4.2: the meaning of a forced-proc name; `None` = unknown (a data-build error of 02 §4.7).
pub fn proc_name(name: &str) -> Option<ProcName> {
    let n: String = name.chars().filter(|c| !c.is_whitespace()).collect();
    use ProcName::{Cc, Status};
    Some(match n.as_str() {
        "Impact" | "Knockback" => Status(StatusType::IMP),
        "Puncture" | "Weakened" => Status(StatusType::PUN),
        "Slash" | "Bleed" => Status(StatusType::SLA),
        "Heat" => Status(StatusType::HEA),
        "Cold" => Status(StatusType::COL),
        "Electricity" | "TeslaChain" => Status(StatusType::ELE),
        "Toxin" => Status(StatusType::TOX),
        "Blast" | "Detonate" => Status(StatusType::BLA),
        "Radiation" => Status(StatusType::RAD),
        "Gas" => Status(StatusType::GAS),
        "Magnetic" => Status(StatusType::MAG),
        "Viral" => Status(StatusType::VIR),
        "Corrosive" => Status(StatusType::COR),
        "Void" => Status(StatusType::VOI),
        "Tau" => Status(StatusType::TAU),
        "Microwave" => Status(StatusType::MIC),
        "Lifted" => Status(StatusType::LIF),
        "Knockdown" => Status(StatusType::KND),
        "Ragdoll" => Cc(Some(CrowdControl::Ragdoll)),
        "Stagger" => Cc(Some(CrowdControl::Stagger)),
        "BigStagger" => Cc(Some(CrowdControl::BigStagger)),
        "Stun" => Cc(Some(CrowdControl::Stun)),
        "Finisher" => Cc(Some(CrowdControl::Finisher)),
        "Disarmed" => Cc(Some(CrowdControl::Disarmed)),
        "Blind" | "Impair" | "" => Cc(None),
        _ => return None,
    })
}

/// A wiki polarity name (`"Madurai"`, `"Bar"` is Naramon, `"D"` Madurai …); `None` for `"None"`/empty/unknown.
pub fn polarity(name: &str) -> Option<Polarity> {
    Some(match name.trim() {
        "Madurai" | "V" => Polarity::Madurai,
        "Vazarin" | "D" => Polarity::Vazarin,
        "Naramon" | "Bar" | "Dash" => Polarity::Naramon,
        "Zenurik" | "Ability" | "Scratch" => Polarity::Zenurik,
        "Unairu" | "R" | "Ward" => Polarity::Unairu,
        "Penjaga" | "Y" | "Sentinel" => Polarity::Penjaga,
        "Umbra" | "U" => Polarity::Umbra,
        "Aura" | "Any" | "Universal" => Polarity::Any,
        _ => return None,
    })
}

/// A Public Export polarity (`AP_ATTACK` …).
pub fn pe_polarity(name: &str) -> Option<Polarity> {
    Some(match name.trim() {
        "AP_ATTACK" => Polarity::Madurai,
        "AP_DEFENSE" => Polarity::Vazarin,
        "AP_TACTIC" => Polarity::Naramon,
        "AP_POWER" => Polarity::Zenurik,
        "AP_WARD" => Polarity::Unairu,
        "AP_PRECEPT" => Polarity::Penjaga,
        "AP_UMBRA" => Polarity::Umbra,
        "AP_ANY" | "AP_UNIVERSAL" => Polarity::Any,
        _ => return None,
    })
}

/// A rarity name (wiki `Rarity` or PE `LEGENDARY` …).
pub fn rarity(name: &str) -> Rarity {
    match name.trim().to_ascii_uppercase().as_str() {
        "UNCOMMON" => Rarity::Uncommon,
        "RARE" => Rarity::Rare,
        "LEGENDARY" => Rarity::Legendary,
        "RIVEN" => Rarity::Riven,
        "PECULIAR" | "AMALGAM" => Rarity::Peculiar,
        _ => Rarity::Common,
    }
}

/// One component of a wiki trigger string (06 §4.2 table); `None` for `DoT` and unknown strings.
pub fn trigger_component(s: &str) -> Option<Trigger> {
    Some(match s.trim() {
        "Auto" | "Full-Auto" | "Full Auto" => Trigger::Auto,
        "Semi-Auto" | "Semi" => Trigger::Semi,
        "Duplex" => Trigger::Duplex,
        "Burst" => Trigger::Burst,
        "Auto-Burst" => Trigger::AutoBurst,
        "Mag Burst" => Trigger::MagBurst,
        "Held" => Trigger::Held,
        "Charge" | "Auto-Charge" | "Charged Auto" => Trigger::Charge,
        "Auto-Spool" => Trigger::AutoSpool,
        "Active" => Trigger::Active,
        _ => return None,
    })
}

/// The components of a wiki trigger string (`"Auto / Charge"` → [Auto, Charge]).
pub fn trigger_components(s: &str) -> Vec<Trigger> {
    s.split('/').filter_map(trigger_component).collect()
}

/// The model shot type of a wiki attack (06 §4.1): `Hit-Scan` (a `Held` trigger makes it a beam), `Projectile`,
/// `AoE`, `Thrown`, `DoT` (a discharge, 06 §9.4); absent = hit-scan on guns (`M:Weapons.lua` L360-363) and a melee
/// strike on melee weapons.
pub fn shot_type(wire: Option<&crate::wiki::ShotType>, held: bool, melee: bool) -> ShotType {
    use crate::wiki::ShotType as W;
    match wire {
        Some(W::HitScan) if held => ShotType::Beam,
        Some(W::HitScan) => ShotType::HitScan,
        Some(W::Projectile) => ShotType::Projectile,
        Some(W::AoE) => ShotType::Aoe,
        Some(W::Thrown) => ShotType::Thrown,
        Some(W::DoT) => ShotType::Discharge,
        Some(W::Other(_)) | None if melee => ShotType::Melee,
        Some(W::Other(_)) | None if held => ShotType::Beam,
        Some(W::Other(_)) | None => ShotType::HitScan,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs() {
        assert_eq!(slugify("Heavy Slam Attack"), "heavy_slam_attack");
        assert_eq!(
            slugify("3.5x Zoom Radial Attack"),
            "3_5x_zoom_radial_attack"
        );
        assert_eq!(slugify("  Kuva Trokarian "), "kuva_trokarian");
        assert_eq!(slugify("Executioner/Garesh"), "executioner_garesh");
        assert_eq!(slugify("Cube (direct hit)"), "cube_direct_hit");
        assert_eq!(slugify("Égide"), "egide");
        assert_eq!(slugify("???"), "_");
    }

    #[test]
    fn procs_and_triggers() {
        assert_eq!(
            proc_name("Tesla Chain"),
            Some(ProcName::Status(StatusType::ELE))
        );
        assert_eq!(
            proc_name("Big Stagger"),
            Some(ProcName::Cc(Some(CrowdControl::BigStagger)))
        );
        assert_eq!(
            proc_name("Knockback"),
            Some(ProcName::Status(StatusType::IMP))
        );
        assert_eq!(proc_name("Frobnicate"), None);
        assert_eq!(
            trigger_components("Burst / Semi / Auto"),
            [Trigger::Burst, Trigger::Semi, Trigger::Auto]
        );
        assert_eq!(
            trigger_components("Semi-Auto / Mag Burst"),
            [Trigger::Semi, Trigger::MagBurst]
        );
    }
}
