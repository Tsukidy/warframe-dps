//! Primary Compression's per-attack table (04 §3.1, 01 EC-01-45, 04 EC-04-32; pipeline.md §5.3 row "Primary
//! Compression"; DC-8): the rows of `overrides/attacks/compression/primary_compression.toml` (a transcription of
//! `W:Primary_Compression` "Primary Compression Effectiveness") set `Attack.compression_eff` and
//! `Attack.compression_mode`. Owner: T18.

use super::overrides::CompressionFile;
use crate::Report;
use std::collections::BTreeMap;
use wfd_model::Weapon;
use wfd_model::message::DataKey;

const FILE: &str = "overrides/attacks/compression/primary_compression.toml";

/// Applies `table` to `weapons`. `attack_names[k]` are the data `AttackName`s of weapon k in bundle order; `english`
/// maps an English weapon name to its weapon indices. A weapon or data attack a row names that the bundle does not
/// have is a build error (the table names data, like the CO catalogue's resolution rule, 04 §2.14); two rows that set
/// one attack are an error too. Returns the number of attacks set.
pub fn assign_compression(
    weapons: &mut [Weapon],
    attack_names: &[Vec<Box<str>>],
    english: &BTreeMap<String, Vec<usize>>,
    table: &CompressionFile,
    report: &mut Report,
) -> usize {
    let mut set: BTreeMap<(usize, usize), &str> = BTreeMap::new();
    let unresolved = |report: &mut Report, id: String| {
        report.error(
            DataKey::CheckReferences
                .message()
                .arg("file", FILE)
                .arg("id", id),
        );
    };
    for row in &table.row {
        if !(row.effectiveness.is_finite() && row.effectiveness > 0.0) {
            unresolved(
                report,
                format!(
                    "{:?} `{}`: effectiveness {} (a \"Doesn't Work\" row is left out)",
                    row.weapons, row.attack, row.effectiveness
                ),
            );
            continue;
        }
        for wname in &row.weapons {
            let Some(ws) = english.get(&**wname) else {
                unresolved(report, format!("weapon `{wname}`"));
                continue;
            };
            for &wi in ws {
                for dn in &row.data_attacks {
                    let Some(ai) = attack_names[wi].iter().position(|x| x == dn) else {
                        unresolved(report, format!("{wname}: attack `{dn}`"));
                        continue;
                    };
                    if let Some(prev) = set.insert((wi, ai), &row.source) {
                        report.error(DataKey::CheckRuleInvariants.message().arg(
                            "what",
                            format!(
                                "{FILE}: {wname} `{dn}` is set by two rows ({prev}; {})",
                                row.source
                            ),
                        ));
                    }
                    let a = &mut weapons[wi].attacks[ai];
                    a.compression_eff = Some(row.effectiveness);
                    a.compression_mode = row.mode;
                }
            }
        }
    }
    set.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::derive::overrides::CompressionRow;
    use wfd_model::CompressionMode;

    /// A weapon of the committed bundle with `attacks` copies of its first attack.
    fn weapon(attacks: usize) -> Weapon {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/generated/weapons/secondary.json");
        let list: Vec<Weapon> =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut w = list.into_iter().next().unwrap();
        let mut a = w.attacks[0].clone();
        a.compression_eff = None;
        w.attacks = vec![a; attacks].into();
        w
    }

    /// 04 EC-04-32: Ambassador's alt-fire (hitscan AoE) adds, Acceltra's rocket multiplies; a name the bundle lacks
    /// is an error.
    #[test]
    fn rows_set_effectiveness_and_mode() {
        let mut ws = vec![weapon(3), weapon(2)];
        let names = vec![
            vec!["Auto".into(), "Charge".into(), "Charged AoE".into()],
            vec!["Rocket Explosion".into(), "Rocket Impact".into()],
        ];
        let english: BTreeMap<String, Vec<usize>> = [
            ("Ambassador".to_owned(), vec![0]),
            ("Acceltra".to_owned(), vec![1]),
        ]
        .into_iter()
        .collect();
        let row = |w: &str, a: &[&str], eff: f64, mode| CompressionRow {
            weapons: vec![w.into()],
            attack: "x".into(),
            data_attacks: a.iter().map(|s| (*s).into()).collect(),
            effectiveness: eff,
            mode,
            source: "test".into(),
        };
        let table = CompressionFile {
            row: vec![
                row(
                    "Ambassador",
                    &["Charge", "Charged AoE"],
                    1.0,
                    CompressionMode::Adds,
                ),
                row(
                    "Acceltra",
                    &["Rocket Impact", "Rocket Explosion"],
                    1.0,
                    CompressionMode::Multiplies,
                ),
            ],
            ..CompressionFile::default()
        };
        let mut r = Report::default();
        assert_eq!(
            assign_compression(&mut ws, &names, &english, &table, &mut r),
            4
        );
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert_eq!(ws[0].attacks[0].compression_eff, None, "Auto: not listed");
        assert_eq!(ws[0].attacks[2].compression_eff, Some(1.0));
        assert_eq!(ws[0].attacks[2].compression_mode, CompressionMode::Adds);
        assert_eq!(
            ws[1].attacks[1].compression_mode,
            CompressionMode::Multiplies
        );

        let bad = CompressionFile {
            row: vec![row("Acceltra", &["Missing"], 1.0, CompressionMode::Adds)],
            ..CompressionFile::default()
        };
        let mut r = Report::default();
        assign_compression(&mut ws, &names, &english, &bad, &mut r);
        assert_eq!(r.errors.len(), 1);
    }
}
