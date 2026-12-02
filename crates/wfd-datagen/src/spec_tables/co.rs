//! The Condition Overload tables of 04: the per-attack catalogue (§2.14, `co_catalogue`) and the default rule D1-D6
//! (§2.5, `co_defaults` → `Rules.co_default`; contract review DC-19).

use super::md::{MdTable, check_header, err, first_number, is_blank};
use crate::DatagenError;
use serde::{Deserialize, Serialize};
use wfd_model::{CoBehaviour, CoDefaults, CoFlags, CoRef, CoSpec, MprojMode};

/// The pinned header of 04 §2.14 (request T02c-R1; `data/spec_tables.toml` pins the same).
pub const CO_CATALOGUE_COLUMNS: [&str; 12] = [
    "#",
    "Class",
    "Weapon(s)",
    "Attack",
    "Data attack",
    "Behaviour",
    "B listed",
    "B_co wiki",
    "ρ_co",
    "co_ref",
    "B_co^abs",
    "Flags",
];

/// The header of the 04 §2.5 default table.
pub const CO_DEFAULTS_COLUMNS: [&str; 4] = [
    "#",
    "Attack kind (data: `ShotType`, parent link `parent(a)` of `06` E-6.23, `07` attack type)",
    "Default",
    "Source",
];

/// One row of the 04 §2.14 catalogue, with the family names expanded and the `Data attack` cell parsed. Mapping the
/// names onto bundle weapons and attacks is derive's (04 §2.14 "Resolution rule"; `overrides/co_names.toml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoCatalogueRow {
    /// `#`: the stable row id.
    pub row: u16,
    pub class: Box<str>,
    /// The `Weapon(s)` cell as written.
    pub weapon_cell: Box<str>,
    /// The cell's weapons: family tokens expanded (`Mk1` → `Mk1-A`, `Prime` → `A Prime`, `Vandal` → `A Vandal`,
    /// `Prisma` → `Prisma A`), the measured grip suffix `(Tremor)`/`(Brash)` dropped.
    pub weapons: Vec<Box<str>>,
    /// The wiki attack name (`Attack`).
    pub attack: Box<str>,
    /// The data attacks of the `Data attack` cell (empty with `no_data_attack`).
    pub data_attacks: Vec<CoDataAttack>,
    pub behaviour: CoBehaviour,
    /// `B listed` as written (traceability; not used by the engine).
    pub b_listed: Box<str>,
    /// `B_co wiki` as written.
    pub b_co_wiki: Box<str>,
    /// ρ_co.
    pub ratio: f64,
    pub co_ref: CoRef,
    /// `B_co^abs` (`fixed` rows).
    pub fixed_abs: Option<f64>,
    /// The flags as written (`direct_target_only`, `ms_proj_factor=0.65`, `off_with=…`, `note_*` …).
    pub flags: Vec<Box<str>>,
}

/// One data attack named by a catalogue row's `Data attack` cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoDataAttack {
    /// `Weapon: name`: the row's variant (or data weapon name) the name is for; `None` = every weapon of the row.
    pub weapon: Option<Box<str>>,
    /// The data `AttackName`.
    pub name: Box<str>,
    /// `(parent X)`: the parent the ratio refers to (06 E-6.23).
    pub parent: Option<Box<str>>,
    /// `parent_variant X`: the row applies to instances spawned by parent X only (rows 27, 28).
    pub parent_variant: Option<Box<str>>,
}

impl CoCatalogueRow {
    /// `true` when the row carries the flag `name` (exactly, or as `name=…`).
    pub fn has_flag(&self, name: &str) -> bool {
        self.flags
            .iter()
            .any(|f| &**f == name || f.split_once('=').is_some_and(|(k, _)| k == name))
    }

    /// The value of a `name=value` flag.
    pub fn flag_value(&self, name: &str) -> Option<&str> {
        self.flags.iter().find_map(|f| {
            f.split_once('=')
                .filter(|(k, _)| *k == name)
                .map(|(_, v)| v)
        })
    }

    /// The row's `CoSpec` (04 §2.4-2.6): behaviour, ρ_co, co_ref, B_co^abs and the engine flags; `off_with` is
    /// resolved to items by derive. `flat_excluded` and `cond_flat_excluded` both set `CoFlags::FLAT_EXCLUDED`: on an
    /// `adding` row it documents E-4.3 (B_co from B_ref), on the `multiplying` row 36 it selects E-4.3's
    /// `cond_flat_excluded` form. The two never meet on one behaviour: [`parse_catalogue`] rejects `flat_excluded` on
    /// a `multiplying` row and `cond_flat_excluded` on any other ([`check_flat_flags`]), so a `multiplying` spec
    /// carries `FLAT_EXCLUDED` only from `cond_flat_excluded`.
    pub fn co_spec(&self) -> CoSpec {
        let mut flags = CoFlags::empty();
        for (name, bit) in [
            ("direct_target_only", CoFlags::DIRECT_TARGET_ONLY),
            ("no_combo", CoFlags::NO_COMBO),
            ("no_dot_co", CoFlags::NO_DOT_CO),
            ("no_embedded_dot_co", CoFlags::NO_DOT_CO),
            ("dot_recalc_per_tick", CoFlags::DOT_RECALC_PER_TICK),
            ("flat_excluded", CoFlags::FLAT_EXCLUDED),
            // 04 E-4.3 row 36 (OQ-442): on a `multiplying` row the engine reads FLAT_EXCLUDED as the
            // `cond_flat_excluded` form (the C_x entries multiply B_ref; `wfd-engine` `resolve::scalar`).
            ("cond_flat_excluded", CoFlags::FLAT_EXCLUDED),
            ("flat_included", CoFlags::FLAT_INCLUDED),
            ("no_data_attack", CoFlags::NO_DATA_ATTACK),
        ] {
            if self.has_flag(name) {
                flags |= bit;
            }
        }
        if self.flag_value("co_tested") == Some("false") {
            flags |= CoFlags::UNTESTED;
        }
        CoSpec {
            behaviour: self.behaviour,
            ratio: self.ratio,
            co_ref: self.co_ref,
            fixed_abs: self.fixed_abs,
            flags,
            ms_proj_factor: self
                .flag_value("ms_proj_factor")
                .and_then(|v| v.parse().ok()),
            off_with: Default::default(),
            row: Some(self.row),
            mproj: match self.flag_value("wdmg_mode") {
                Some("two_bucket") => MprojMode::TwoBucket,
                Some("single_bucket") => MprojMode::SingleBucket,
                Some("universal_only") => MprojMode::UniversalOnly,
                _ => MprojMode::Standard,
            },
        }
    }

    /// The row's radial child is `none` (`child_aoe=none`, `aoe_child=none`).
    pub fn child_none(&self) -> bool {
        self.flag_value("child_aoe") == Some("none") || self.flag_value("aoe_child") == Some("none")
    }
}

/// One row of the 04 §2.5 default table (D1 … D6) as its `CoSpec`; `ratio_formula` names the per-attack ratio rule of
/// D4 (`B_ref(parent)/B_ref(a)`) and D5a (`B_listed(parent)/B_listed(a)`), which derive evaluates per attack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoDefaultRow {
    /// `D1` … `D6`.
    pub id: Box<str>,
    /// The attack-kind cell as written.
    pub kind: Box<str>,
    pub spec: CoSpec,
    /// `parent_over_self`: ρ_co = total base of the parent / total base of the attack.
    pub ratio_formula: Option<Box<str>>,
}

fn behaviour(cell: &str, id: &str, row: &str) -> Result<CoBehaviour, DatagenError> {
    let c = cell.trim().trim_matches('`');
    if c.starts_with("adding") {
        Ok(CoBehaviour::Adding)
    } else if c.starts_with("multiplying") {
        Ok(CoBehaviour::Multiplying)
    } else if c.starts_with("none") {
        Ok(CoBehaviour::None)
    } else {
        Err(err(id, format!("row {row}: unknown behaviour `{cell}`")))
    }
}

fn co_ref(cell: &str, id: &str, row: &str) -> Result<CoRef, DatagenError> {
    match cell.trim() {
        "self" => Ok(CoRef::SelfAttack),
        "uncharged" => Ok(CoRef::Uncharged),
        "parent" => Ok(CoRef::Parent),
        "fixed" => Ok(CoRef::Fixed),
        c => Err(err(id, format!("row {row}: unknown co_ref `{c}`"))),
    }
}

/// 04 E-4.3 and the §2.14 flag list: `flat_excluded` documents the adding form (B_co from B_ref, the flat excluded),
/// while a `multiplying` row includes the Incarnon flat in B' unless it carries `cond_flat_excluded` (row 36,
/// OQ-442), which E-4.3 defines for `multiplying` only. Both map to `CoFlags::FLAT_EXCLUDED`
/// ([`CoCatalogueRow::co_spec`]), and the engine reads that bit on a `multiplying` attack as the `cond_flat_excluded`
/// form, so `flat_excluded` on a `multiplying` row, or `cond_flat_excluded` on another behaviour, contradicts E-4.3
/// and fails the ingestion (Decision: a spec contradiction is an error, like an unresolved row).
pub fn check_flat_flags(
    row: u16,
    behaviour: CoBehaviour,
    flags: &[Box<str>],
) -> Result<(), String> {
    let has = |n: &str| flags.iter().any(|f| &**f == n);
    if behaviour == CoBehaviour::Multiplying && has("flat_excluded") {
        return Err(format!(
            "row {row}: `flat_excluded` on a multiplying row (04 E-4.3: a multiplying row includes the Incarnon \
             flat; its flat-excluded form is `cond_flat_excluded`)"
        ));
    }
    if behaviour != CoBehaviour::Multiplying && has("cond_flat_excluded") {
        return Err(format!(
            "row {row}: `cond_flat_excluded` on a {behaviour:?} row (04 E-4.3 defines it for multiplying rows only)"
        ));
    }
    Ok(())
}

/// The weapons of a `Weapon(s)` cell (04 §2.14 "Family rows").
pub fn expand_weapons(cell: &str) -> Vec<Box<str>> {
    let tokens: Vec<&str> = cell.split('/').map(str::trim).collect();
    let base = strip_grip(tokens[0]);
    let mut out: Vec<Box<str>> = vec![base.into()];
    for t in &tokens[1..] {
        let name = match *t {
            "Mk1" => format!("Mk1-{base}"),
            "Prime" => format!("{base} Prime"),
            "Vandal" => format!("{base} Vandal"),
            "Prisma" => format!("Prisma {base}"),
            other => strip_grip(other).to_owned(),
        };
        out.push(name.into());
    }
    out
}

/// Drops the measured grip suffix of a kitgun name (`"Catchmoon (Primary) (Tremor)"` → `"Catchmoon (Primary)"`).
fn strip_grip(name: &str) -> &str {
    for g in [
        " (Tremor)",
        " (Brash)",
        " (Gibber)",
        " (Haymaker)",
        " (Ramble)",
        " (Lovetap)",
    ] {
        if let Some(s) = name.strip_suffix(g) {
            return s;
        }
    }
    name
}

/// Parses the `Data attack` cell of a row.
pub fn parse_data_attacks(cell: &str, attack: &str, weapons: &[Box<str>]) -> Vec<CoDataAttack> {
    let c = cell.trim();
    if c.starts_with('–') || c.starts_with('-') && !c.starts_with("--") && c.len() <= 3 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for part in c.split(';') {
        let mut p = part.trim().to_owned();
        let mut weapon = None;
        if let Some((w, rest)) = p.split_once(": ")
            && weapons.iter().any(|x| **x == *w.trim())
        {
            weapon = Some(w.trim().into());
            p = rest.trim().to_owned();
        }
        let mut parent_variant = None;
        if let Some((name, pv)) = p.split_once(", parent_variant ") {
            parent_variant = Some(pv.trim().into());
            p = name.trim().to_owned();
        }
        let mut parent = None;
        if let Some(open) = p.rfind(" (")
            && p.ends_with(')')
        {
            let inner = &p[open + 2..p.len() - 1];
            if let Some(rest) = inner.strip_prefix("parent ") {
                let name = rest.split(',').next().unwrap_or(rest).trim();
                parent = Some(name.into());
                p = p[..open].trim().to_owned();
            } else if inner.contains("rows ") || inner.contains("07") || inner.contains("agree") {
                p = p[..open].trim().to_owned();
            }
        }
        let name: Box<str> = if p == "=" { attack.into() } else { p.into() };
        out.push(CoDataAttack {
            weapon,
            name,
            parent,
            parent_variant,
        });
    }
    out
}

/// Parses the 04 §2.14 table.
pub fn parse_catalogue(t: &MdTable, id: &str) -> Result<Vec<CoCatalogueRow>, DatagenError> {
    check_header(t, &CO_CATALOGUE_COLUMNS, id)?;
    let mut out = Vec::new();
    for r in &t.rows {
        if r.len() != CO_CATALOGUE_COLUMNS.len() {
            return Err(err(id, format!("row {:?}: {} cells", r.first(), r.len())));
        }
        let row: u16 = r[0]
            .parse()
            .map_err(|_| err(id, format!("row id `{}` is not a number", r[0])))?;
        let weapons = expand_weapons(&r[2]);
        let flags: Vec<Box<str>> = if is_blank(&r[11]) {
            Vec::new()
        } else {
            r[11]
                .split(',')
                .map(|f| f.trim().trim_matches('`'))
                .filter(|f| !f.is_empty())
                .map(Into::into)
                .collect()
        };
        let behaviour = behaviour(&r[5], id, &r[0])?;
        check_flat_flags(row, behaviour, &flags).map_err(|m| err(id, m))?;
        let data_attacks = parse_data_attacks(&r[4], &r[3], &weapons);
        let co_ref = co_ref(&r[9], id, &r[0])?;
        let fixed_abs = if co_ref == CoRef::Fixed {
            Some(
                first_number(&r[10])
                    .ok_or_else(|| err(id, format!("row {row}: B_co^abs `{}`", r[10])))?,
            )
        } else {
            None
        };
        out.push(CoCatalogueRow {
            row,
            class: r[1].as_str().into(),
            weapon_cell: r[2].as_str().into(),
            weapons,
            attack: r[3].as_str().into(),
            data_attacks,
            behaviour,
            b_listed: r[6].as_str().into(),
            b_co_wiki: r[7].as_str().into(),
            ratio: first_number(&r[8])
                .ok_or_else(|| err(id, format!("row {row}: ρ_co `{}`", r[8])))?,
            co_ref,
            fixed_abs,
            flags,
        });
    }
    if out.is_empty() {
        return Err(err(id, "no rows"));
    }
    Ok(out)
}

/// Parses the 04 §2.5 default table (D1 … D6).
pub fn parse_defaults(t: &MdTable, id: &str) -> Result<Vec<CoDefaultRow>, DatagenError> {
    check_header(t, &CO_DEFAULTS_COLUMNS, id)?;
    let mut out = Vec::new();
    for r in &t.rows {
        let rid = r[0].trim();
        let d = &r[2];
        let spec = if rid == "D1" {
            // The row itself (04 §2.14); no default spec of its own.
            CoSpec::default()
        } else {
            // Every default is untested: "Data attacks that no row names receive the §2.5 defaults, with
            // `co_tested = false`" (04 §2.14 "Resolution rule").
            let mut flags = CoFlags::UNTESTED;
            // D4 "direct_target_only"; D5 "the directly embedded target … other targets `none`"; D4a says
            // "no `direct_target_only`".
            if (d.contains("direct_target_only") && !d.contains("no `direct_target_only`"))
                || d.contains("other targets")
            {
                flags |= CoFlags::DIRECT_TARGET_ONLY;
            }
            CoSpec {
                behaviour: behaviour(d, id, rid)?,
                ratio: 1.0,
                co_ref: if d.contains("co_ref = parent") {
                    CoRef::Parent
                } else {
                    CoRef::SelfAttack
                },
                fixed_abs: None,
                flags,
                ms_proj_factor: None,
                off_with: Default::default(),
                row: None,
                mproj: MprojMode::Standard,
            }
        };
        let ratio_formula = (d.contains("(parent)/B_ref(a)") || d.contains("(parent)/B_listed(a)"))
            .then(|| Box::from("parent_over_self"));
        out.push(CoDefaultRow {
            id: rid.into(),
            kind: r[1].as_str().into(),
            spec,
            ratio_formula,
        });
    }
    let ids: Vec<&str> = out.iter().map(|r| &*r.id).collect();
    for need in ["D1", "D2", "D3", "D4", "D4a", "D5", "D5a", "D5b", "D6"] {
        if !ids.contains(&need) {
            return Err(err(id, format!("row {need} missing (rows {ids:?})")));
        }
    }
    Ok(out)
}

/// `Rules.co_default` from the D rows (04 §2.5): D2 melee radial, D3 projectile radial child, D4 hitscan radial child,
/// D4a beam AoE, D5 embedded cloud, D5a projectile child, D5b standalone AoE and DoT, D6 everything else.
pub fn co_defaults(rows: &[CoDefaultRow]) -> CoDefaults {
    let get = |id: &str| {
        rows.iter()
            .find(|r| &*r.id == id)
            .map(|r| r.spec.clone())
            .unwrap_or_default()
    };
    CoDefaults {
        melee_radial: get("D2"),
        projectile_radial_child: get("D3"),
        hitscan_radial_child: get("D4"),
        beam_aoe: get("D4a"),
        embedded_cloud: get("D5"),
        projectile_child: get("D5a"),
        standalone_aoe: get("D5b"),
        other: get("D6"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_rows_and_data_attack_cells() {
        assert_eq!(
            expand_weapons("Braton/Mk1/Prime/Vandal"),
            ["Braton", "Mk1-Braton", "Braton Prime", "Braton Vandal"].map(Box::<str>::from)
        );
        assert_eq!(
            expand_weapons("Angstrum/Prisma Angstrum"),
            ["Angstrum", "Prisma Angstrum"].map(Box::<str>::from)
        );
        assert_eq!(
            expand_weapons("Catchmoon (Primary) (Tremor)"),
            ["Catchmoon (Primary)"].map(Box::<str>::from)
        );
        let w = expand_weapons("Zakti/Zakti Prime");
        let d = parse_data_attacks("Zakti: Dart Impact; Zakti Prime: =", "Normal Attack", &w);
        assert_eq!(d[0].weapon.as_deref(), Some("Zakti"));
        assert_eq!(&*d[0].name, "Dart Impact");
        assert_eq!(&*d[1].name, "Normal Attack");
        let d = parse_data_attacks("Charged AoE (parent Charge)", "x", &w);
        assert_eq!(
            (&*d[0].name, d[0].parent.as_deref()),
            ("Charged AoE", Some("Charge"))
        );
        let d = parse_data_attacks(
            "Cluster Bomb Contact (parent Charged Shot, `06` E-6.23 override)",
            "x",
            &w,
        );
        assert_eq!(d[0].parent.as_deref(), Some("Charged Shot"));
        let d = parse_data_attacks("Toxin Cloud, parent_variant Charged Shot", "x", &w);
        assert_eq!(d[0].parent_variant.as_deref(), Some("Charged Shot"));
        assert!(parse_data_attacks("– (`07` wave id `Light Waves`)", "x", &w).is_empty());
        let d = parse_data_attacks("Energy Disk (rows 165, 166 agree)", "x", &w);
        assert_eq!(&*d[0].name, "Energy Disk");
        let d = parse_data_attacks("Blob Embed; Blob Explosion", "x", &w);
        assert_eq!(d.len(), 2);
    }

    /// The 04 §2.14 catalogue as ingested from `docs/mechanics` (the build's input, not constructed rows).
    fn ingested_catalogue() -> Vec<CoCatalogueRow> {
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let cfg = crate::spec_tables::SpecTablesConfig::load(&repo.join(crate::SPEC_TABLES_FILE))
            .expect("data/spec_tables.toml");
        crate::spec_tables::ingest_spec_tables(&crate::SpecSource::Docs(repo), &cfg)
            .expect("spec tables ingest")
            .co_catalogue
    }

    /// On the ingested catalogue: row 36 (`cond_flat_excluded`, E-4.3, OQ-442) reaches the engine as
    /// `CoFlags::FLAT_EXCLUDED` on its `multiplying` spec, the flag `resolve::scalar` reads for the C_x term, and no
    /// other `multiplying` spec carries the bit (the plain `flat_excluded` of rows 91, 101, … sits on `adding` rows
    /// only). The Incarnon radial rows 11, 14 and 148 (04 §2.14 "Incarnon radial rows") are `adding`, ρ_co = 1,
    /// `co_ref = self`, `direct_target_only` and `flat_excluded`.
    #[test]
    fn catalogue_flags_reach_the_co_spec() {
        let rows = ingested_catalogue();
        let by_no = |no: u16| {
            rows.iter()
                .find(|r| r.row == no)
                .unwrap_or_else(|| panic!("04 §2.14 row {no}"))
        };
        let dread = by_no(36).co_spec();
        assert_eq!(dread.behaviour, CoBehaviour::Multiplying);
        assert_eq!(dread.flags, CoFlags::FLAT_EXCLUDED);
        assert_eq!((dread.ratio, dread.co_ref), (1.0, CoRef::SelfAttack));
        let multiplying_flat: Vec<u16> = rows
            .iter()
            .filter(|r| {
                let s = r.co_spec();
                s.behaviour == CoBehaviour::Multiplying && s.flags.contains(CoFlags::FLAT_EXCLUDED)
            })
            .map(|r| r.row)
            .collect();
        assert_eq!(multiplying_flat, vec![36]);
        for no in [11, 14, 148] {
            let s = by_no(no).co_spec();
            assert_eq!(s.behaviour, CoBehaviour::Adding, "row {no}");
            assert_eq!((s.ratio, s.co_ref), (1.0, CoRef::SelfAttack), "row {no}");
            assert_eq!(
                s.flags,
                CoFlags::DIRECT_TARGET_ONLY | CoFlags::FLAT_EXCLUDED,
                "row {no}"
            );
            assert_eq!(s.row, Some(no));
        }
        let plain = rows
            .iter()
            .find(|r| r.flags.is_empty() && r.flag_value("co_tested").is_none())
            .expect("a row without flags");
        assert_eq!(plain.co_spec().flags, CoFlags::empty());
    }

    /// [`check_flat_flags`]: `flat_excluded` on a `multiplying` row and `cond_flat_excluded` on an `adding` row fail
    /// the ingestion; the catalogue's own pairs pass.
    #[test]
    fn flat_flags_contradicting_e_4_3_fail() {
        let f = |v: &[&str]| v.iter().map(|s| (*s).into()).collect::<Vec<Box<str>>>();
        assert!(
            check_flat_flags(36, CoBehaviour::Multiplying, &f(&["cond_flat_excluded"])).is_ok()
        );
        assert!(check_flat_flags(91, CoBehaviour::Adding, &f(&["flat_excluded"])).is_ok());
        let e = check_flat_flags(7, CoBehaviour::Multiplying, &f(&["flat_excluded"])).unwrap_err();
        assert!(
            e.contains("row 7") && e.contains("cond_flat_excluded"),
            "{e}"
        );
        assert!(check_flat_flags(8, CoBehaviour::Adding, &f(&["cond_flat_excluded"])).is_err());
        assert!(check_flat_flags(9, CoBehaviour::None, &f(&["cond_flat_excluded"])).is_err());
        let t = MdTable {
            header: CO_CATALOGUE_COLUMNS
                .iter()
                .map(|c| (*c).to_owned())
                .collect(),
            rows: vec![
                [
                    "7",
                    "Primary",
                    "Testgun",
                    "Normal Attack",
                    "=",
                    "multiplying",
                    "100",
                    "100",
                    "1",
                    "self",
                    "–",
                    "flat_excluded",
                ]
                .iter()
                .map(|c| (*c).to_owned())
                .collect(),
            ],
            line: 1,
        };
        assert!(matches!(
            parse_catalogue(&t, "co_catalogue"),
            Err(DatagenError::SpecTable { detail, .. }) if detail.contains("row 7")
        ));
    }
}
