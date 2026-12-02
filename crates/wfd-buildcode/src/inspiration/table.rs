//! The fixed vocabulary of the inspiration's link format (a format description, not game data): the `o.*` buff
//! options, the `p.*` custom-stat keys, the riven catalogue labels, and the decimal conversions of typed values.

use wfd_model::{RivenTraitDef, RivenUnit};

/// The buff options of `o.*` (00 §6.1 T-13 … T-19) and whether they carry a `val` percentage (`o.g` Madurai is a bare
/// `{is_set}`); serialised in this order by `reCalc` (min.pretty.js@7bb6 L9715-9727).
pub const BUFF_KEYS: [(&str, bool); 7] = [
    ("r", true),
    ("z", true),
    ("x", true),
    ("l", true),
    ("n", true),
    ("j", true),
    ("g", false),
];

/// `p.<key>` → custom stat id (`ScenarioDoc.custom` key, the item's `ItemKind::CustomStat.inspiration_key`), in the
/// order `reCalc` writes them (min.pretty.js@7bb6 L9734-9759; 00 §6.3; `I:feat` §9). There is no `p.n`.
pub const CUSTOM_KEYS: [(&str, &str); 26] = [
    ("a", "base"),
    ("b", "base_per_status"),
    ("c", "crit_chance"),
    ("d", "mult_crit_chance"),
    ("e", "flat_crit_chance"),
    ("f", "crit_chance_weakp"),
    ("g", "crit_mult"),
    ("h", "crit_mult_add"),
    ("i", "crit_mult_mult"),
    ("j", "status_chance"),
    ("k", "status_chance_mult"),
    ("l", "absolute_status_chance"),
    ("m", "status_damage"),
    ("o", "vuln_status_damage"),
    ("p", "speed"),
    ("q", "multishot"),
    ("r", "magazineSize"),
    ("s", "reloadTime"),
    ("t", "mult_for_head"),
    ("v", "headshot_mult"),
    ("w", "initialCombo"),
    ("u", "abilityCombo"),
    ("x", "dmgVulnerability"),
    ("y", "heatInherit"),
    ("z", "flat_change_dmg"),
    ("aa", "heatAdd"),
];

/// The custom stat that is the T-11 value, not an effect (00 §6.3; contract review M-18).
pub const ABILITY_COMBO_STAT: &str = "abilityCombo";

/// The one custom stat the link stores in percent points, not in model units (T25-R11, CONTRACTS.md "2026-12-02 · T18c
/// · Derive and import follow-up"): its form field has `data-d="0"` (index.html L1175), so the form handler keeps the
/// typed number (`setCustomStat(y, 1 == z ? K / 100 : K)`, min.pretty.js@7bb6 L15237-15250), `reCalc` writes it to
/// `p.l` (L9739), and `getStatusChance` adds it next to the status-chance mod sums inside a status chance kept in
/// percent (L9918-9945): `p.l = 50` is +50 status-chance points, +0.50 in model units (`custom/absolute_status_chance`,
/// a fraction feeding `sc_abs`, 00 §6.3). Import divides by 100, export multiplies by 100.
pub const PERCENT_POINT_STAT: &str = "absolute_status_chance";

/// The riven catalogue of the site's riven popup: link key `p` → (label `t`, tag `a`) (min.pretty.js@7bb6
/// L14709-14752). The tag decides how the site applies the value (`showRiven`, L7281-7349: `element`, `phys` and
/// `SMITE` rows go into that action group), so an exported row must carry it.
pub const RIVEN_LINK: [(&str, &str, &str); 40] = [
    ("crit_chance", "Critical Chance", ""),
    ("crit_mult", "Critical Multiplier", ""),
    ("multishot", "Multishot", ""),
    ("status_chance", "Status Chance", ""),
    ("base", "Damage", ""),
    ("speed", "Fire Rate / Attack Speed", ""),
    ("Cold", "Cold", "element"),
    ("Heat", "Heat", "element"),
    ("Electricity", "Electricity", "element"),
    ("Toxin", "Toxin", "element"),
    ("Impact", "Impact", "phys"),
    ("Puncture", "Puncture", "phys"),
    ("Slash", "Slash", "phys"),
    ("addViral", "Viral", ""),
    ("addBlast", "Blast", ""),
    ("addGas", "Gas", ""),
    ("addMagnetic", "Magnetic", ""),
    ("addRadiation", "Radiation", ""),
    ("addCorrosive", "Corrosive", ""),
    ("status_damage", "Status Damage", ""),
    ("Corpus", "Damage to Corpus", "SMITE"),
    ("Grineer", "Damage to Grineer", "SMITE"),
    ("Infested", "Damage to Infested", "SMITE"),
    ("Scaldra", "Damage to Scaldra", "SMITE"),
    ("Techrot", "Damage to Techrot", "SMITE"),
    ("crit_chance_weakp", "Weak Point Critical Chance", "SMITE"),
    ("ammoCapacity", "Ammo Maximum", ""),
    ("ammoEff", "Ammo Efficiency", ""),
    ("mult_for_head", "Weak Point Damage", ""),
    ("magazineSize", "Magazine Capacity", ""),
    ("reloadTime", "Reload Speed", ""),
    ("shot_speed", "Shot Speed", ""),
    ("comboDuration", "Combo Duration", ""),
    ("initialCombo", "Initial Combo", ""),
    ("melee_combo_eff", "Heavy Attack Efficiency", ""),
    ("range", "Range", ""),
    ("punch_through", "Punch Through", ""),
    ("zoom", "Zoom", ""),
    ("recoil", "Weapon Recoil", ""),
    ("status_duration", "Status Duration", ""),
];

/// `x · 10^places`, computed on the decimal text of `x` (the shortest text that reads back as `x`), so that a value
/// typed as `111.4` becomes exactly the number written `1.114` (`111.4 / 100` in binary is one ulp off).
pub fn shift_decimal(x: f64, places: i32) -> f64 {
    let s = format!("{x}");
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s.as_str()),
    };
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let digits: String = format!("{int}{frac}");
    // Position of the decimal point inside `digits`, moved by `places`.
    let point = i64::try_from(int.len()).unwrap_or(0) + i64::from(places);
    let text = if point <= 0 {
        format!(
            "0.{}{}",
            "0".repeat(usize::try_from(-point).unwrap_or(0)),
            digits
        )
    } else if point >= i64::try_from(digits.len()).unwrap_or(0) {
        let zeros = usize::try_from(point).unwrap_or(0) - digits.len();
        format!("{digits}{}", "0".repeat(zeros))
    } else {
        let p = usize::try_from(point).unwrap_or(0);
        format!("{}.{}", &digits[..p], &digits[p..])
    };
    let v: f64 = text.parse().unwrap_or(x * 10f64.powi(places));
    if neg { -v } else { v }
}

/// Number of decimal places in the shortest text of `x`.
pub fn decimals(x: f64) -> i32 {
    let s = format!("{x}");
    s.split_once('.')
        .map_or(0, |(_, f)| i32::try_from(f.len()).unwrap_or(15))
}

/// `a + b` rounded to the decimal places of the operands, so `1.45 − 1` is the number written `0.45`.
pub fn dec_add(a: f64, b: f64) -> f64 {
    let places = decimals(a).max(decimals(b)).min(15);
    let m = 10f64.powi(places);
    ((a + b) * m).round() / m
}

/// The traits whose card shows the bonus `+x %` of a negative formula value, so `v = −x/100`: exactly Ammo Efficiency
/// and Chance to Gain Combo Count (04 §8.2 conversion table). Keyed by trait id, not by the sign of the coefficients:
/// Weapon Recoil also has b < 0 (04 §8.3, `riven_traits.toml`) but is typed `±x %` → `±x/100` (04 §8.2), as every
/// percent row of the site is (`showRiven` applies `v/100` to everything but the raw and faction rows, 04 §8.2).
pub const DISPLAY_NEGATED: [&str; 2] = ["ammo_efficiency", "chance_to_gain_combo_count"];

fn display_negated(def: &RivenTraitDef) -> bool {
    DISPLAY_NEGATED.contains(&&*def.id)
}

/// The model value of a typed riven value `x` (04 §8.2; the site's units, `showRiven` L7296-7308, are the same):
/// percent `x/100` (`−x/100` for the traits of [`DISPLAY_NEGATED`]), faction multiplier `x − 1`, absolute `x`.
pub fn riven_value_from_link(def: &RivenTraitDef, _typed: &str, x: f64) -> f64 {
    match def.input {
        RivenUnit::Percent if display_negated(def) => -shift_decimal(x, -2),
        RivenUnit::Percent => shift_decimal(x, -2),
        RivenUnit::FactionMultiplier => dec_add(x, -1.0),
        RivenUnit::Absolute => x,
    }
}

/// The typed value of a model riven value (inverse of [`riven_value_from_link`]), as the site's input text.
pub fn riven_value_to_link(def: &RivenTraitDef, v: f64) -> String {
    let x = match def.input {
        RivenUnit::Percent if display_negated(def) => -shift_decimal(v, 2),
        RivenUnit::Percent => shift_decimal(v, 2),
        RivenUnit::FactionMultiplier => dec_add(v, 1.0),
        RivenUnit::Absolute => v,
    };
    format!("{x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_shifts_are_exact() {
        assert_eq!(shift_decimal(111.4, -2), 1.114);
        assert_eq!(shift_decimal(-79.3, -2), -0.793);
        assert_eq!(shift_decimal(148.1, -2), 1.481);
        assert_eq!(shift_decimal(0.5, -2), 0.005);
        assert_eq!(shift_decimal(30.0, -2), 0.3);
        assert_eq!(shift_decimal(1.114, 2), 111.4);
        assert_eq!(shift_decimal(0.005, 2), 0.5);
        assert_eq!(shift_decimal(12.0, 2), 1200.0);
        assert_eq!(dec_add(1.45, -1.0), 0.45);
        assert_eq!(dec_add(0.85, -1.0), -0.15);
        assert_eq!(dec_add(0.535, 1.0), 1.535);
        assert_eq!(decimals(1.535), 3);
        assert_eq!(decimals(2.0), 0);
    }

    #[test]
    fn link_tables_have_unique_keys() {
        let mut seen = std::collections::BTreeSet::new();
        for (k, _) in CUSTOM_KEYS {
            assert!(seen.insert(k), "p.{k} twice");
        }
        assert!(!seen.contains("n"), "the site has no p.n");
        let mut seen = std::collections::BTreeSet::new();
        for (k, _, _) in RIVEN_LINK {
            assert!(seen.insert(k), "{k} twice");
        }
    }
}
