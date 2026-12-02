//! Markdown table extraction for spec-table ingestion (pipeline.md §5.2): the tables of one section of a spec file,
//! found by its heading text, cell by cell. A missing heading or table is an error naming the table id, so a
//! reformatted spec is noticed, never misread.

use crate::DatagenError;

/// One Markdown table: the header cells and the body rows (separator row dropped), with the 1-based line number of the
/// header in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MdTable {
    /// Header cells, trimmed.
    pub header: Vec<String>,
    /// Body rows, each cell trimmed.
    pub rows: Vec<Vec<String>>,
    /// Line of the header row (1-based).
    pub line: usize,
}

/// The text of the section headed `heading` (the heading line itself excluded): every line up to the next heading of
/// the same or a higher level.
pub fn section<'a>(
    md: &'a str,
    heading: &str,
    id: &str,
) -> Result<Vec<(usize, &'a str)>, DatagenError> {
    let lines: Vec<&str> = md.lines().collect();
    let level = |l: &str| l.chars().take_while(|c| *c == '#').count();
    let start = lines
        .iter()
        .position(|l| l.starts_with('#') && l.trim_start_matches('#').trim() == heading)
        .ok_or_else(|| err(id, format!("heading `{heading}` not found")))?;
    let lv = level(lines[start]);
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate().skip(start + 1) {
        let h = level(l);
        if h > 0 && h <= lv && l[h..].starts_with(' ') {
            break;
        }
        out.push((i + 1, *l));
    }
    Ok(out)
}

/// Splits one table row into trimmed cells (`\|` is a literal bar).
pub fn cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cur.push('|');
                chars.next();
            }
            '|' => {
                out.push(cur.trim().to_owned());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    out.push(cur.trim().to_owned());
    out
}

/// Every table of a section, in order.
pub fn tables(section: &[(usize, &str)]) -> Vec<MdTable> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < section.len() {
        let (line, l) = section[i];
        if l.trim_start().starts_with('|') {
            let header = cells(l);
            let mut rows = Vec::new();
            i += 1;
            if i < section.len() && is_separator(section[i].1) {
                i += 1;
            }
            while i < section.len() && section[i].1.trim_start().starts_with('|') {
                rows.push(cells(section[i].1));
                i += 1;
            }
            out.push(MdTable { header, rows, line });
        } else {
            i += 1;
        }
    }
    out
}

fn is_separator(l: &str) -> bool {
    let c = cells(l);
    !c.is_empty()
        && c.iter()
            .all(|x| !x.is_empty() && x.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
}

/// The tables of the section `heading` of `md`; at least one.
pub fn section_tables(md: &str, heading: &str, id: &str) -> Result<Vec<MdTable>, DatagenError> {
    let sec = section(md, heading, id)?;
    let t = tables(&sec);
    if t.is_empty() {
        return Err(err(id, format!("no table under `{heading}`")));
    }
    Ok(t)
}

/// The prose (non-table) lines of the section `heading`, joined with spaces.
pub fn section_prose(md: &str, heading: &str, id: &str) -> Result<String, DatagenError> {
    Ok(section(md, heading, id)?
        .iter()
        .filter(|(_, l)| !l.trim_start().starts_with('|'))
        .map(|(_, l)| l.trim())
        .collect::<Vec<_>>()
        .join(" "))
}

/// A spec-table error.
pub fn err(id: &str, detail: impl Into<String>) -> DatagenError {
    DatagenError::SpecTable {
        id: id.into(),
        detail: detail.into(),
    }
}

/// Checks a table's header against the expected cells.
pub fn check_header(t: &MdTable, expected: &[&str], id: &str) -> Result<(), DatagenError> {
    if t.header
        .iter()
        .map(String::as_str)
        .ne(expected.iter().copied())
    {
        return Err(err(
            id,
            format!(
                "column header at line {} is {:?}, expected {:?}",
                t.line, t.header, expected
            ),
        ));
    }
    Ok(())
}

/// The first number of a cell (`"6; Frozen 3"` → 6, `"1.5 (fuse)"` → 1.5); `None` for `–`, `∞` or no number.
pub fn first_number(cell: &str) -> Option<f64> {
    let s = cell.trim();
    let start = s.find(|c: char| c.is_ascii_digit())?;
    // A sign or a digit directly before must not be a letter-number token such as `E1`.
    let prefix = &s[..start];
    if prefix.ends_with(|c: char| c.is_alphabetic() || c == '_') {
        return None;
    }
    let num: String = s[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let neg = prefix.ends_with('-') || prefix.ends_with('−');
    num.trim_end_matches('.')
        .parse::<f64>()
        .ok()
        .map(|v| if neg { -v } else { v })
}

/// `true` when a cell is empty or a dash (`–`, `-`).
pub fn is_blank(cell: &str) -> bool {
    matches!(cell.trim(), "" | "–" | "-" | "—")
}

#[cfg(test)]
mod tests {
    use super::*;

    const MD: &str = "# T\n\n## 1. A\n\ntext\n\n| a | b |\n|---|---|\n| 1 | x \\| y |\n| 2 | |\n\nmore\n\n| c |\n|---|\n| 3 |\n\n### 1.1 Sub\n\n| d |\n|---|\n| 4 |\n\n## 2. B\n\n| e |\n|---|\n| 5 |\n";

    #[test]
    fn tables_of_a_section_stop_at_the_next_heading_of_its_level() {
        let t = section_tables(MD, "1. A", "t").unwrap();
        assert_eq!(t.len(), 3, "sub-sections belong to the section");
        assert_eq!(t[0].header, ["a", "b"]);
        assert_eq!(t[0].rows, [vec!["1", "x | y"], vec!["2", ""]]);
        assert_eq!(t[0].line, 7);
        assert_eq!(t[1].rows, [vec!["3"]]);
        let b = section_tables(MD, "2. B", "t").unwrap();
        assert_eq!(b.len(), 1);
        assert!(section_tables(MD, "9. Z", "t").is_err());
        assert!(section_prose(MD, "1. A", "t").unwrap().contains("more"));
    }

    #[test]
    fn numbers_and_blanks() {
        assert_eq!(first_number("6; Frozen 3"), Some(6.0));
        assert_eq!(first_number("1.5 (fuse)"), Some(1.5));
        assert_eq!(first_number("∞"), None);
        assert_eq!(first_number("–"), None);
        assert_eq!(first_number("10 + β_COR"), Some(10.0));
        assert!(is_blank("–") && is_blank("") && !is_blank("0"));
        assert!(
            check_header(
                &MdTable {
                    header: vec!["a".into()],
                    rows: vec![],
                    line: 1
                },
                &["b"],
                "t"
            )
            .is_err()
        );
    }
}
