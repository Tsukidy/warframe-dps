//! The text layer of inspiration links: `?p=<data>[&n=1]` in a URL or query string, or the bare `p` value. Reading
//! follows `getSettingsFromUrl` (min.pretty.js@7bb6 L9786-9792): `searchParams.get("n")` truthy (present and not
//! empty) → `LZString.decompressFromEncodedURIComponent`, else `atob` (legacy base64), then `JSON.parse`. Writing follows `reCalc` (L9771-9776):
//! `LZString.compressToEncodedURIComponent(JSON.stringify(f))`, set as `p` with `n = 1` through `URLSearchParams`.

use crate::error::{CodeError, DecodeStage};
use crate::wfd1::corrupt;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD_NO_PAD_INDIFFERENT;
use wfd_model::api::CodeSource;

/// The site the exported links point at (the oracle harness opens them, T36).
pub const SITE: &str = "https://warframe-damage.com/";

/// Longest LZString `p` value the reader decompresses (8 KiB; the user's full Furis link is 900 characters). LZString
/// output can grow quadratically with the input (a dictionary entry grows by one unit per code), so without a bound
/// a pasted text of the 1 MB body limit (server-api.md §12.3) could decompress to about 1e11 UTF-16 units; at this bound
/// the worst case stays near 12 M units. The counterpart of `MAX_INFLATED` of the `wfd1-` decoder.
pub const MAX_LZ_CHARS: usize = 8 * 1024;

/// Decodes the text of a link into the link object and the encoding it used. A URL or query string with `p=` uses
/// `n` to choose the decoder, as the site does (`URLSearchParams.get`: the first `p` and the first `n`; an empty `n` is
/// falsy, so `n=` means base64); a bare value (no `p=`, so no `n` to read) is tried as LZString first, then as legacy
/// base64. An LZString value longer than [`MAX_LZ_CHARS`] is not decompressed (`Corrupt { lz }` for a `p=` link; a
/// bare value goes on to base64). Text that is no link at all is [`CodeError::Unrecognized`]; a link whose `p` does not
/// decode is [`CodeError::Corrupt`].
pub fn read_link(text: &str) -> Result<(serde_json::Value, CodeSource), CodeError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(CodeError::Unrecognized);
    }
    match query_params(text) {
        Some(params) => {
            let p = params
                .iter()
                .find(|(k, _)| k == "p")
                .map(|(_, v)| v.as_str())
                .ok_or(CodeError::Unrecognized)?;
            let n = params
                .iter()
                .find(|(k, _)| k == "n")
                .map(|(_, v)| v.as_str());
            if n.is_some_and(|n| !n.is_empty()) {
                if p.len() > MAX_LZ_CHARS {
                    return Err(CodeError::Corrupt {
                        stage: DecodeStage::Lz,
                        detail: format!("the link data is longer than {MAX_LZ_CHARS} characters")
                            .into(),
                    });
                }
                let json = lz_decode(p).ok_or_else(|| CodeError::Corrupt {
                    stage: DecodeStage::Lz,
                    detail: "LZString decompression failed".into(),
                })?;
                Ok((parse_object(&json)?, CodeSource::InspirationLz))
            } else {
                let json = base64_decode(p)?;
                Ok((parse_object(&json)?, CodeSource::InspirationBase64))
            }
        }
        None => {
            // A bare parameter: no `n` to say which encoding; the first that yields a JSON object wins.
            if let Some(v) = lz_decode(text).and_then(|j| parse_object(&j).ok()) {
                return Ok((v, CodeSource::InspirationLz));
            }
            if let Some(v) = base64_decode(text).ok().and_then(|j| parse_object(&j).ok()) {
                return Ok((v, CodeSource::InspirationBase64));
            }
            Err(CodeError::Unrecognized)
        }
    }
}

/// Writes a link object as the site does: `https://warframe-damage.com/?p=<LZString>&n=1`.
pub fn write_link(json: &str) -> String {
    let p = lz_str::compress_to_encoded_uri_component(json);
    format!("{SITE}?p={}&n=1", form_urlencode(&p))
}

/// The query parameters of a URL or query string (`None` when the text has no `p=` parameter syntax at all). Values
/// are percent-decoded and `+` becomes a space, as `URLSearchParams.get` does.
fn query_params(text: &str) -> Option<Vec<(String, String)>> {
    let query = match text.find('?') {
        Some(i) => &text[i + 1..],
        None if text.starts_with("p=") => text,
        None => return None,
    };
    let query = query.split('#').next().unwrap_or("");
    let params: Vec<(String, String)> = query
        .split('&')
        .filter(|kv| !kv.is_empty())
        .map(|kv| match kv.split_once('=') {
            Some((k, v)) => (form_urldecode(k), form_urldecode(v)),
            None => (form_urldecode(kv), String::new()),
        })
        .collect();
    Some(params)
}

/// LZString `decompressFromEncodedURIComponent` (which reads a space as `+`, so a `+` that `URLSearchParams` turned
/// into a space survives). `None` when the data does not decompress to non-empty text or is longer than
/// [`MAX_LZ_CHARS`].
fn lz_decode(p: &str) -> Option<String> {
    if p.len() > MAX_LZ_CHARS {
        return None;
    }
    let wide = lz_str::decompress_from_encoded_uri_component(p)?;
    let s = String::from_utf16(&wide).ok()?;
    (!s.is_empty()).then_some(s)
}

/// `atob`: standard base64, padding optional, ASCII whitespace ignored; the bytes are read as Latin-1 (a binary
/// string). A space from a `+` that the URL decoding turned into one is read back as `+`.
fn base64_decode(p: &str) -> Result<String, CodeError> {
    let cleaned: String = p
        .chars()
        .map(|c| if c == ' ' { '+' } else { c })
        .filter(|c| !matches!(c, '\t' | '\n' | '\x0c' | '\r'))
        .collect();
    let bytes = STANDARD_NO_PAD_INDIFFERENT
        .decode(cleaned.as_bytes())
        .map_err(|e| corrupt(DecodeStage::Base64, e))?;
    Ok(bytes.into_iter().map(char::from).collect())
}

fn parse_object(json: &str) -> Result<serde_json::Value, CodeError> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| corrupt(DecodeStage::Json, e))?;
    if v.is_object() {
        Ok(v)
    } else {
        Err(CodeError::Corrupt {
            stage: DecodeStage::Json,
            detail: "the link data is not a JSON object".into(),
        })
    }
}

/// `application/x-www-form-urlencoded` decoding of one key or value.
fn form_urldecode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' => {
                let hex = s
                    .get(i + 1..i + 3)
                    .and_then(|h| u8::from_str_radix(h, 16).ok());
                match hex {
                    Some(b) => {
                        out.push(b);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `application/x-www-form-urlencoded` encoding as `URLSearchParams` writes it: `*-._` and alphanumerics kept, space
/// as `+`, every other byte `%XX`.
fn form_urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(char::from(b))
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_forms() {
        assert_eq!(form_urldecode("a%2Bb+c%24"), "a+b c$");
        assert_eq!(form_urldecode("%zz%"), "%zz%");
        assert_eq!(form_urlencode("a+b$c-d"), "a%2Bb%24c-d");
        let p = query_params("https://warframe-damage.com/ru/?p=A%2BB&n=1#x").unwrap();
        assert_eq!(
            p,
            vec![("p".into(), "A+B".into()), ("n".into(), "1".into())]
        );
        assert!(query_params("N4IgLgTg").is_none());
    }

    #[test]
    fn both_encodings_round_trip() {
        let json = r#"{"w":"Furis","l":"1000"}"#;
        let url = write_link(json);
        assert!(url.starts_with("https://warframe-damage.com/?p=") && url.ends_with("&n=1"));
        let (v, src) = read_link(&url).unwrap();
        assert_eq!(src, CodeSource::InspirationLz);
        assert_eq!(v["w"], "Furis");
        // The bare value of an LZ link.
        let bare = lz_str::compress_to_encoded_uri_component(json);
        assert_eq!(read_link(&bare).unwrap().1, CodeSource::InspirationLz);
        // Legacy: btoa(JSON.stringify(...)) without `n`.
        let legacy = base64::engine::general_purpose::STANDARD.encode(json);
        let (v, src) = read_link(&format!("https://warframe-damage.com/?p={legacy}")).unwrap();
        assert_eq!(src, CodeSource::InspirationBase64);
        assert_eq!(v["l"], "1000");
        assert_eq!(read_link(&legacy).unwrap().1, CodeSource::InspirationBase64);
        // `n=` with an empty value is falsy for `searchParams.get("n")` (L9789): base64.
        let (_, src) = read_link(&format!("https://warframe-damage.com/?p={legacy}&n=")).unwrap();
        assert_eq!(src, CodeSource::InspirationBase64);
        let (_, src) = read_link(&format!("https://warframe-damage.com/?n&p={legacy}")).unwrap();
        assert_eq!(src, CodeSource::InspirationBase64);
        // `n=0` is the non-empty string "0", truthy: LZString.
        let lz = lz_str::compress_to_encoded_uri_component(json);
        let (_, src) = read_link(&format!("https://warframe-damage.com/?p={lz}&n=0")).unwrap();
        assert_eq!(src, CodeSource::InspirationLz);
    }

    #[test]
    fn what_is_not_a_link() {
        assert!(matches!(read_link("hello"), Err(CodeError::Unrecognized)));
        assert!(matches!(read_link("  "), Err(CodeError::Unrecognized)));
        assert!(matches!(
            read_link("https://warframe-damage.com/?q=1"),
            Err(CodeError::Unrecognized)
        ));
        assert!(matches!(
            read_link("https://warframe-damage.com/?p=!!!&n=1"),
            Err(CodeError::Corrupt { .. })
        ));
        assert!(matches!(
            read_link("https://warframe-damage.com/?p=!!!"),
            Err(CodeError::Corrupt {
                stage: DecodeStage::Base64,
                ..
            })
        ));
        // An LZString value beyond the cap is not decompressed (a crafted text could grow quadratically).
        let long = "A".repeat(MAX_LZ_CHARS + 1);
        assert!(matches!(
            read_link(&format!("https://warframe-damage.com/?p={long}&n=1")),
            Err(CodeError::Corrupt {
                stage: DecodeStage::Lz,
                ..
            })
        ));
        assert!(lz_decode(&long).is_none());
        // Valid base64 of something that is not a JSON object.
        assert!(matches!(
            read_link("https://warframe-damage.com/?p=WzFd"),
            Err(CodeError::Corrupt {
                stage: DecodeStage::Json,
                ..
            })
        ));
    }
}
