//! `data/sources.lock.toml` (pipeline.md §3.3): the exact inputs of the committed `data/generated/`. Read with
//! `toml`, written by hand so the file keeps the layout of §3.3 (one line per wiki module).
//!
//! Additions to the §3.3 example (CONTRACTS.md T05): each wiki module also pins the SHA-256 of its text
//! (`sha256 = "…"`), and `[pe.sha256]` pins the SHA-256 of each manifest next to its content hash, so
//! `fetch --from-lock` checks every input by content (§3.3 "each checked against the lock (revid, hash, SHA-256)").

use super::cache::{strip_sha, write_atomic};
use crate::{DatagenError, SourceKind};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// The pins of one wiki module.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WikiPin {
    /// The revision id.
    pub revid: u32,
    /// The revision timestamp (RFC 3339).
    #[serde(default)]
    pub timestamp: Option<String>,
    /// SHA-256 of the module text (lowercase hex).
    #[serde(default)]
    pub sha256: Option<String>,
}

/// The Public Export pins.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PePin {
    /// The build label of the index (see [`crate::pe::build_label_of`]).
    #[serde(default)]
    pub build_label: Option<String>,
    /// The index `ETag`.
    #[serde(default)]
    pub index_etag: Option<String>,
    /// Manifest name → content hash (the part after `!` of the index line).
    #[serde(default)]
    pub manifests: BTreeMap<String, String>,
    /// Manifest name → `sha256:<hex>` of its bytes.
    #[serde(default)]
    pub sha256: BTreeMap<String, String>,
}

/// The WFCD pins.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WfcdPin {
    /// The git tag (`v1.1276.51`).
    pub tag: String,
    /// File name → `sha256:<hex>`.
    #[serde(default)]
    pub files: BTreeMap<String, String>,
}

/// The whole lock file; a source without a section is not pinned.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcesLock {
    /// Module title → pins.
    #[serde(default)]
    pub wiki: BTreeMap<String, WikiPin>,
    /// `[pe]`.
    #[serde(default)]
    pub pe: Option<PePin>,
    /// `[wfcd]`.
    #[serde(default)]
    pub wfcd: Option<WfcdPin>,
}

impl SourcesLock {
    /// Reads a lock file ([`DatagenError::Lock`] when missing or malformed).
    pub fn read(path: &Path) -> Result<SourcesLock, DatagenError> {
        let text = std::fs::read_to_string(path).map_err(|e| DatagenError::Lock {
            path: path.to_owned(),
            detail: e.to_string(),
        })?;
        Self::parse(path, &text)
    }

    /// Parses lock-file text (`path` names it in errors).
    pub fn parse(path: &Path, text: &str) -> Result<SourcesLock, DatagenError> {
        toml::from_str(text).map_err(|e| DatagenError::Lock {
            path: path.to_owned(),
            detail: e.to_string(),
        })
    }

    /// Whether the lock pins `kind`.
    pub fn has(&self, kind: SourceKind) -> bool {
        match kind {
            SourceKind::Wiki => !self.wiki.is_empty(),
            SourceKind::Pe => self.pe.is_some(),
            SourceKind::Wfcd => self.wfcd.is_some(),
        }
    }

    /// `self` with the sections of `newer` for the sources in `kinds` (the others stay).
    pub fn merged(&self, newer: &SourcesLock, kinds: &[SourceKind]) -> SourcesLock {
        let mut out = self.clone();
        for k in kinds {
            match k {
                SourceKind::Wiki => out.wiki = newer.wiki.clone(),
                SourceKind::Pe => out.pe = newer.pe.clone(),
                SourceKind::Wfcd => out.wfcd = newer.wfcd.clone(),
            }
        }
        out
    }

    /// The TOML text (the layout of pipeline.md §3.3).
    pub fn to_toml(&self) -> String {
        let mut s = String::from(
            "# data/sources.lock.toml — pins the exact inputs of the committed data/generated/ (docs/data/pipeline.md §3.3).\n\
             # Written by `wfd-datagen fetch --update-lock`; `wfd-datagen fetch --from-lock` restores exactly these inputs.\n",
        );
        s.push_str("\n[wiki]\n");
        for (title, pin) in &self.wiki {
            let mut fields = vec![format!("revid = {}", pin.revid)];
            if let Some(t) = &pin.timestamp {
                fields.push(format!("timestamp = {}", quote(t)));
            }
            if let Some(h) = &pin.sha256 {
                fields.push(format!("sha256 = {}", quote(strip_sha(h))));
            }
            s.push_str(&format!("{} = {{ {} }}\n", quote(title), fields.join(", ")));
        }
        if let Some(pe) = &self.pe {
            s.push_str("\n[pe]\n");
            if let Some(l) = &pe.build_label {
                s.push_str(&format!("build_label = {}\n", quote(l)));
            }
            if let Some(e) = &pe.index_etag {
                s.push_str(&format!("index_etag = {}\n", quote(e)));
            }
            s.push_str("\n[pe.manifests]\n");
            for (k, v) in &pe.manifests {
                s.push_str(&format!("{} = {}\n", quote(k), quote(v)));
            }
            s.push_str("\n[pe.sha256]\n");
            for (k, v) in &pe.sha256 {
                s.push_str(&format!("{} = {}\n", quote(k), quote(v)));
            }
        }
        if let Some(w) = &self.wfcd {
            s.push_str(&format!(
                "\n[wfcd]\ntag = {}\n\n[wfcd.files]\n",
                quote(&w.tag)
            ));
            for (k, v) in &w.files {
                s.push_str(&format!("{} = {}\n", quote(k), quote(v)));
            }
        }
        s
    }

    /// Writes the lock file atomically.
    pub fn write(&self, path: &Path) -> Result<(), DatagenError> {
        write_atomic(path, self.to_toml().as_bytes())
    }
}

/// A TOML basic string.
fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\u{:04X}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SourcesLock {
        let mut l = SourcesLock::default();
        l.wiki.insert(
            "Module:Weapons/data/primary".into(),
            WikiPin {
                revid: 2824271,
                timestamp: Some("2026-11-14T12:42:25Z".into()),
                sha256: Some("ab".into()),
            },
        );
        l.pe = Some(PePin {
            build_label: Some("2026.10.28.17.14".into()),
            index_etag: Some("\"1f0-65ee9b1948115\"".into()),
            manifests: [(
                "ExportManifest.json".to_string(),
                "00_y10Y6QId+-io-dCB3GMEmg".to_string(),
            )]
            .into(),
            sha256: [("ExportManifest.json".to_string(), "sha256:cd".to_string())].into(),
        });
        l.wfcd = Some(WfcdPin {
            tag: "v1.1276.51".into(),
            files: [("Primary.json".to_string(), "sha256:ef".to_string())].into(),
        });
        l
    }

    #[test]
    fn toml_round_trips_in_the_layout_of_pipeline_md() {
        let l = sample();
        let text = l.to_toml();
        assert!(text.contains("\"Module:Weapons/data/primary\" = { revid = 2824271, timestamp = \"2026-11-14T12:42:25Z\", sha256 = \"ab\" }"), "{text}");
        assert!(
            text.contains("index_etag = \"\\\"1f0-65ee9b1948115\\\"\""),
            "{text}"
        );
        assert_eq!(SourcesLock::parse(Path::new("x"), &text).unwrap(), l);
        // The §3.3 example parses too (inline tables, `…` placeholders).
        let md = crate::tests::pipeline_md();
        let (_, from) = md.split_once("# data/sources.lock.toml").unwrap();
        let example = format!("#{}", from.split("```").next().unwrap());
        let parsed = SourcesLock::parse(Path::new("example"), &example).unwrap();
        assert_eq!(parsed.wiki["Module:Weapons/data/primary"].revid, 123456);
        assert_eq!(parsed.wfcd.unwrap().tag, "v1.1276.51");
    }

    #[test]
    fn merge_keeps_other_sources() {
        let old = sample();
        let newer = SourcesLock {
            wfcd: Some(WfcdPin {
                tag: "v2".into(),
                files: BTreeMap::new(),
            }),
            ..Default::default()
        };
        let m = old.merged(&newer, &[SourceKind::Wfcd]);
        assert_eq!(m.wfcd.unwrap().tag, "v2");
        assert_eq!(m.wiki, old.wiki);
        assert_eq!(m.pe, old.pe);
        assert!(
            SourcesLock::parse(Path::new("x"), "[wiki]\n\"M\" = { revid = 1, extra = 2 }\n")
                .is_err()
        );
    }
}
