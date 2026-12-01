use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const TS_TYPES: &str = r#"
/** A problem in the input. `pos` and `len` are UTF-16 indexes, like those of JS strings. */
export interface Warning<Kind extends string> {
  kind: Kind;
  /** Where the problem starts in the source string. */
  pos: number;
  /** Length of the fragment the warning is about: `src.slice(pos, pos + len)`. */
  len: number;
  /** The char at `pos`. */
  ch: string;
}

/** "Other" is a kind added in a newer version of the Rust library. */
export type EwtsWarningKind = "NotEwts" | "BadEscape" | "UnclosedBracket" | "StrayDot" | "RepeatedFinal" | "Other";
export type UnicodeWarningKind = "SignOrder" | "NotEquivalent" | "NoLetter" | "NoEwts" | "Other";

export interface EwtsToUnicode {
  unicode: string;
  warnings: Warning<EwtsWarningKind>[];
}

export interface UnicodeToEwts {
  ewts: string;
  warnings: Warning<UnicodeWarningKind>[];
}
"#;

// Builds the result object on the JS side in one call: creating it from Rust property by property is ~4x
// slower for short strings. `flat` holds 4 numbers per warning: the index in `KINDS`, pos, len and the code point.
#[wasm_bindgen(inline_js = r#"
const KINDS = [
  "NotEwts", "BadEscape", "UnclosedBracket", "StrayDot", "RepeatedFinal",
  "SignOrder", "NotEquivalent", "NoLetter", "NoEwts", "Other",
];
function warnings(flat) {
  const result = [];
  for (let i = 0; i < flat.length; i += 4) {
    result.push({ kind: KINDS[flat[i]], pos: flat[i + 1], len: flat[i + 2], ch: String.fromCodePoint(flat[i + 3]) });
  }
  return result;
}
export function unicodeResult(unicode, flat) {
  return { unicode, warnings: warnings(flat) };
}
export function ewtsResult(ewts, flat) {
  return { ewts, warnings: warnings(flat) };
}
"#)]
extern "C" {
    #[wasm_bindgen(typescript_type = "EwtsToUnicode")]
    pub type EwtsToUnicodeResult;

    #[wasm_bindgen(typescript_type = "UnicodeToEwts")]
    pub type UnicodeToEwtsResult;

    #[wasm_bindgen(js_name = unicodeResult)]
    fn unicode_result(unicode: &str, flat: &[u32]) -> EwtsToUnicodeResult;

    #[wasm_bindgen(js_name = ewtsResult)]
    fn ewts_result(ewts: &str, flat: &[u32]) -> UnicodeToEwtsResult;
}

/// Converts EWTS to Tibetan Unicode, with warnings about input that is not valid EWTS.
#[must_use]
#[wasm_bindgen(js_name = ewtsToUnicode)]
pub fn ewts_to_unicode(src: &str) -> EwtsToUnicodeResult {
    let result = ewts::ewts_to_unicode(src);
    let warnings = result.warnings.iter().map(|w| {
        // Indexes in `KINDS`.
        let kind = match w.kind {
            ewts::EwtsWarningKind::NotEwts => 0,
            ewts::EwtsWarningKind::BadEscape => 1,
            ewts::EwtsWarningKind::UnclosedBracket => 2,
            ewts::EwtsWarningKind::StrayDot => 3,
            ewts::EwtsWarningKind::RepeatedFinal => 4,
            _ => 9,
        };
        (kind, w.pos, w.len, w.ch)
    });
    unicode_result(&result.unicode, &flat_warnings(src, warnings))
}

/// Converts Tibetan Unicode to EWTS, with warnings about input that does not convert back exactly or looks broken.
#[must_use]
#[wasm_bindgen(js_name = unicodeToEwts)]
pub fn unicode_to_ewts(src: &str) -> UnicodeToEwtsResult {
    let result = ewts::unicode_to_ewts(src);
    let warnings = result.warnings.iter().map(|w| {
        // Indexes in `KINDS`.
        let kind = match w.kind {
            ewts::UnicodeWarningKind::SignOrder => 5,
            ewts::UnicodeWarningKind::NotEquivalent => 6,
            ewts::UnicodeWarningKind::NoLetter => 7,
            ewts::UnicodeWarningKind::NoEwts => 8,
            _ => 9,
        };
        (kind, w.pos, w.ch.len_utf8(), w.ch)
    });
    ewts_result(&result.ewts, &flat_warnings(src, warnings))
}

// Kind, pos, len and code point of each warning, with byte positions turned into UTF-16 ones.
fn flat_warnings(src: &str, warnings: impl Iterator<Item = (u32, usize, usize, char)>) -> Vec<u32> {
    let mut flat = Vec::new();
    // Warnings come sorted by position: count the UTF-16 units from the previous one.
    let (mut byte, mut unit) = (0, 0);
    for (kind, pos, len, ch) in warnings {
        if pos < byte {
            (byte, unit) = (0, 0);
        }
        unit += utf16_len(&src[byte..pos]);
        byte = pos;
        flat.extend([kind, unit, utf16_len(&src[pos..pos + len]), u32::from(ch)]);
    }
    flat
}

// Fits u32: wasm32 strings are shorter than 4 GB.
#[allow(clippy::cast_possible_truncation)]
fn utf16_len(s: &str) -> u32 {
    s.chars().map(char::len_utf16).sum::<usize>() as u32
}
