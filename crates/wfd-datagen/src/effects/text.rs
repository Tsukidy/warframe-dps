//! Upstream text handling shared by the effect tiers, the validators and the curator tools (pipeline.md §6.2, §7;
//! domain-model.md §15.2): line normalisation, number tokens (`nK`), fingerprints and token structure.

use sha2::{Digest, Sha256};

/// Splits an upstream text into normalised lines: `\r\n`, `\n`, the literal two characters `\n` of WFCD strings and
/// `<LINE_SEPARATOR>` break lines; `<LOWER_IS_BETTER>` is dropped; a sentence break (". " followed by an upper-case
/// letter) splits a line; a trailing "." is dropped; lines are trimmed and empty ones skipped (`rules/stat_lines.toml`
/// header).
pub fn normalise_lines(text: &str) -> Vec<String> {
    let t = text
        .replace("\\n", "\n")
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace("<LINE_SEPARATOR>", "\n")
        .replace("<LOWER_IS_BETTER>", "");
    let mut out = Vec::new();
    for raw in t.split('\n') {
        for s in split_sentences(raw) {
            let s = s.trim();
            let s = s.strip_suffix('.').unwrap_or(s).trim();
            if !s.is_empty() {
                out.push(s.to_owned());
            }
        }
    }
    out
}

/// Splits at ". X" (X an ASCII upper-case letter); "4.0s" and "x1.5" stay whole.
fn split_sentences(line: &str) -> Vec<&str> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i + 2 < b.len() {
        if b[i] == b'.' && b[i + 1] == b' ' && b[i + 2].is_ascii_uppercase() {
            out.push(&line[start..=i]);
            start = i + 2;
            i += 2;
        } else {
            i += 1;
        }
    }
    out.push(&line[start..]);
    out
}

/// A condition header ("On Kill:", "On Equip:", "When Aiming:"): every later line is conditional (04 §5.3).
pub fn is_header(line: &str) -> bool {
    line.ends_with(':')
}

/// One number token of an upstream text (domain-model.md §15.2): its 1-based index K, its value as written (sign not
/// included: the sign belongs to the stat line) and its byte span.
#[derive(Debug, Clone, PartialEq)]
pub struct NumberToken {
    /// 1-based position among the numbers of the text (`nK`).
    pub k: usize,
    /// The number as written ("1,000" reads 1000).
    pub value: f64,
    /// Byte span in the text.
    pub span: (usize, usize),
}

/// The number tokens of a text in order. A digit run with an optional fraction and thousands commas is one token
/// ("1.55", "16.5", "1,000"); digits inside a `<…>` markup token are not numbers.
pub fn number_tokens(text: &str) -> Vec<NumberToken> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut in_tag = false;
    while i < b.len() {
        let c = b[i];
        if c == b'<' {
            in_tag = true;
        } else if c == b'>' {
            in_tag = false;
        }
        if !in_tag && c.is_ascii_digit() {
            let start = i;
            let mut j = i;
            loop {
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                let sep = j < b.len() && (b[j] == b'.' || b[j] == b',');
                if sep && j + 1 < b.len() && b[j + 1].is_ascii_digit() {
                    j += 1;
                    continue;
                }
                break;
            }
            let s: String = text[start..j].chars().filter(|c| *c != ',').collect();
            if let Ok(v) = s.parse::<f64>() {
                out.push(NumberToken {
                    k: out.len() + 1,
                    value: v,
                    span: (start, j),
                });
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// The token structure of a text: the text with every number replaced by `#` (pipeline.md §7 auto-patching: "the
/// new upstream text has the same token structure as the stored one (only numbers differ)").
pub fn token_structure(text: &str) -> String {
    let toks = number_tokens(text);
    let mut out = String::new();
    let mut last = 0;
    for t in &toks {
        out.push_str(&text[last..t.span.0]);
        out.push('#');
        last = t.span.1;
    }
    out.push_str(&text[last..]);
    out
}

/// The SHA-256 of an upstream text as lower-case hex (the `upstream.sha256` of a curated header, pipeline.md §7
/// "Fingerprint").
pub fn fingerprint(text: &str) -> String {
    let d = Sha256::digest(text.as_bytes());
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// A binding token (`"n1%"`, `"n2"`, `"n3x"`; domain-model.md §15.2) parsed into its index and conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindingToken {
    /// 1-based number index.
    pub k: usize,
    /// The conversion of the written number.
    pub conv: BindConv,
}

/// How a bound number converts to the model value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindConv {
    /// `nK`: as written.
    Raw,
    /// `nK%`: divided by 100.
    Percent,
    /// `nKx`: a multiplier "x1.55", stored as the bonus 1.55 − 1.
    Multiplier,
}

impl BindingToken {
    /// Parses `"n1%"`, `"n2"`, `"n3x"`; `None` for anything else.
    pub fn parse(s: &str) -> Option<BindingToken> {
        let rest = s.strip_prefix('n')?;
        let (digits, conv) = if let Some(d) = rest.strip_suffix('%') {
            (d, BindConv::Percent)
        } else if let Some(d) = rest.strip_suffix('x') {
            (d, BindConv::Multiplier)
        } else {
            (rest, BindConv::Raw)
        };
        let k: usize = digits.parse().ok()?;
        (k >= 1 && digits == k.to_string()).then_some(BindingToken { k, conv })
    }

    /// The token as written.
    pub fn render(self) -> String {
        match self.conv {
            BindConv::Raw => format!("n{}", self.k),
            BindConv::Percent => format!("n{}%", self.k),
            BindConv::Multiplier => format!("n{}x", self.k),
        }
    }

    /// The model value of the written number `v` (domain-model.md §15.2).
    pub fn convert(self, v: f64) -> f64 {
        match self.conv {
            BindConv::Raw => v,
            BindConv::Percent => v / 100.0,
            BindConv::Multiplier => v - 1.0,
        }
    }
}

/// `true` when the bound value `model` equals the token value after conversion (the sign of a stat line may make the
/// model value negative: "-55% Accuracy" binds `n1%` to −0.55).
pub fn binding_matches(tok: BindingToken, written: f64, model: f64) -> bool {
    let v = tok.convert(written);
    (v - model).abs() <= 1e-9 * v.abs().max(1.0) || (v + model).abs() <= 1e-9 * v.abs().max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_normalised() {
        let t = "+80% Status Chance\r\nOn Kill:\r\n+40% Direct Damage per Status Type affecting the target for 20s. \
                 Stacks up to 2x.";
        assert_eq!(
            normalise_lines(t),
            [
                "+80% Status Chance",
                "On Kill:",
                "+40% Direct Damage per Status Type affecting the target for 20s",
                "Stacks up to 2x"
            ]
        );
        assert_eq!(
            normalise_lines(
                "On Equip: \\n<LOWER_IS_BETTER>-10% Weapon Recoil and +10% Accuracy for 8s"
            ),
            ["On Equip:", "-10% Weapon Recoil and +10% Accuracy for 8s"]
        );
        assert_eq!(
            normalise_lines("+350% Weak Point Critical Chance. Multishot cannot be modified."),
            [
                "+350% Weak Point Critical Chance",
                "Multishot cannot be modified"
            ]
        );
        assert_eq!(
            normalise_lines("+45% Fire Rate<LINE_SEPARATOR>+1.2 Punch Through"),
            ["+45% Fire Rate", "+1.2 Punch Through"]
        );
        assert_eq!(
            normalise_lines("increase window to 4.0s and x1.5"),
            ["increase window to 4.0s and x1.5"]
        );
    }

    #[test]
    fn number_tokens_follow_domain_model_15_2() {
        let t = "+40% Direct Damage per Status Type affecting the target for 20s. Stacks up to 2x.";
        let v: Vec<f64> = number_tokens(t).iter().map(|n| n.value).collect();
        assert_eq!(v, [40.0, 20.0, 2.0]);
        let v: Vec<f64> = number_tokens("x1.55 Damage to <DT_FIRE_COLOR>Grineer, 1,000 hp")
            .iter()
            .map(|n| n.value)
            .collect();
        assert_eq!(v, [1.55, 1000.0]);
        assert_eq!(token_structure("+165% Damage"), "+#% Damage");
        assert_eq!(
            token_structure("+45% Damage"),
            token_structure("+165% Damage")
        );
    }

    #[test]
    fn binding_tokens() {
        let t = BindingToken::parse("n2%").unwrap();
        assert_eq!((t.k, t.conv), (2, BindConv::Percent));
        assert_eq!(t.render(), "n2%");
        assert!(binding_matches(t, 40.0, 0.40));
        assert!(!binding_matches(t, 40.0, 0.45));
        let x = BindingToken::parse("n1x").unwrap();
        assert!(binding_matches(x, 1.55, 0.55));
        assert_eq!(BindingToken::parse("n0"), None);
        assert_eq!(BindingToken::parse("n01"), None);
        assert_eq!(BindingToken::parse("m1"), None);
        assert_eq!(fingerprint("abc").len(), 64);
    }
}
