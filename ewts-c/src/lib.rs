//!
//! A little wrapper around core rust ewts conversion library, usable in C/C++/Cython code.
//! Or anywhere a C-code can be called.
//! See [example](https://github.com/emgyrz/ewts-rs/tree/master/ewts-c/examples)
//! and [test code](https://github.com/emgyrz/ewts-rs/blob/master/bench/cpp_bench.cpp).
//! Also see for details [here](https://github.com/emgyrz/ewts-rs/tree/master/ewts-c).
//!
//! It is part of set of apps/libs called **ewts-rs**.
//!
//! See more [here](https://github.com/emgyrz/ewts-rs)
//!
//! # Example
//! ```cpp
//! EwtsResult *result = ewts_to_unicode("rgyu ");
//! // result->text: "རྒྱུ་", result->warnings_len: 0
//! free_ewts_result(result);
//! ```
//!
use std::ffi::{CStr, c_char};
use std::ptr;

/// What a warning is about. The first five come from `ewts_to_unicode`, the rest from `unicode_to_ewts`.
#[repr(C)]
#[derive(Clone, Copy)]
pub enum EwtsWarningKind {
    /// A char that means nothing in EWTS (`q`, `ж`), copied as is.
    NotEwts,
    /// A backslash with nothing after it, or a bad `\u` / `\U` escape; copied as is.
    BadEscape,
    /// A `[` with no `]`: the rest of the input is non-Tibetan text.
    UnclosedBracket,
    /// A `.` that is neither between two letters nor before a vowel; it does nothing.
    StrayDot,
    /// The same final sign twice in a row.
    RepeatedFinal,
    /// Signs of a stack are not in canonical order: the EWTS converts back to them in canonical order.
    SignOrder,
    /// A char is written as chars that are not canonically equivalent to it.
    NotEquivalent,
    /// A vowel sign, subjoined letter or final with no letter to attach to; written as an escape.
    NoLetter,
    /// A Tibetan char with no EWTS; written as an escape.
    NoEwts,
    /// A kind added in a newer version of the `ewts` library.
    Other,
}

/// A problem in the input.
#[repr(C)]
pub struct EwtsWarning {
    pub kind: EwtsWarningKind,
    /// Byte offset in the source string. If the source is not valid UTF-8, offsets are in the source with each
    /// invalid sequence replaced by U+FFFD (3 bytes).
    pub pos: usize,
    /// Byte length of the fragment the warning is about.
    pub len: usize,
    /// The Unicode code point at `pos`.
    pub ch: u32,
}

/// The result of a conversion. Free it with `free_ewts_result`.
#[repr(C)]
pub struct EwtsResult {
    /// The converted text, NUL-terminated. It has a NUL inside only if the source has a `\u0000` escape:
    /// use `text_len` for such input.
    pub text: *mut c_char,
    /// Byte length of `text` without the terminating NUL.
    pub text_len: usize,
    pub warnings: *mut EwtsWarning,
    pub warnings_len: usize,
}

///
/// Converts EWTS-string to Tibetan unicode string.
/// Invalid UTF-8 in the source is read as U+FFFD. Returns NULL if `ewts_src` is NULL.
///
/// # Example
/// ```cpp
/// EwtsResult *result = ewts_to_unicode("rgyu ");
/// // result->text: "རྒྱུ་"
/// free_ewts_result(result);
/// ```
///
/// # Safety
/// `ewts_src` should be NULL or a valid pointer to a NUL-terminated string.
///
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ewts_to_unicode(ewts_src: *const c_char) -> *mut EwtsResult {
    if ewts_src.is_null() {
        return ptr::null_mut();
    }
    let src = unsafe { CStr::from_ptr(ewts_src) }.to_string_lossy();
    let result = ewts::ewts_to_unicode(&src);
    let warnings = (result.warnings.iter())
        .map(|w| EwtsWarning {
            kind: match w.kind {
                ewts::EwtsWarningKind::NotEwts => EwtsWarningKind::NotEwts,
                ewts::EwtsWarningKind::BadEscape => EwtsWarningKind::BadEscape,
                ewts::EwtsWarningKind::UnclosedBracket => EwtsWarningKind::UnclosedBracket,
                ewts::EwtsWarningKind::StrayDot => EwtsWarningKind::StrayDot,
                ewts::EwtsWarningKind::RepeatedFinal => EwtsWarningKind::RepeatedFinal,
                _ => EwtsWarningKind::Other,
            },
            pos: w.pos,
            len: w.len,
            ch: u32::from(w.ch),
        })
        .collect();
    new_result(result.unicode, warnings)
}

///
/// Converts Tibetan unicode string to EWTS-string.
/// Invalid UTF-8 in the source is read as U+FFFD. Returns NULL if `unicode_src` is NULL.
///
/// # Example
/// ```cpp
/// EwtsResult *result = unicode_to_ewts("རྒྱུ་");
/// // result->text: "rgyu "
/// free_ewts_result(result);
/// ```
///
/// # Safety
/// `unicode_src` should be NULL or a valid pointer to a NUL-terminated string.
///
#[unsafe(no_mangle)]
pub unsafe extern "C" fn unicode_to_ewts(unicode_src: *const c_char) -> *mut EwtsResult {
    if unicode_src.is_null() {
        return ptr::null_mut();
    }
    let src = unsafe { CStr::from_ptr(unicode_src) }.to_string_lossy();
    let result = ewts::unicode_to_ewts(&src);
    let warnings = (result.warnings.iter())
        .map(|w| EwtsWarning {
            kind: match w.kind {
                ewts::UnicodeWarningKind::SignOrder => EwtsWarningKind::SignOrder,
                ewts::UnicodeWarningKind::NotEquivalent => EwtsWarningKind::NotEquivalent,
                ewts::UnicodeWarningKind::NoLetter => EwtsWarningKind::NoLetter,
                ewts::UnicodeWarningKind::NoEwts => EwtsWarningKind::NoEwts,
                _ => EwtsWarningKind::Other,
            },
            pos: w.pos,
            len: w.ch.len_utf8(),
            ch: u32::from(w.ch),
        })
        .collect();
    new_result(result.ewts, warnings)
}

/// Frees a result of `ewts_to_unicode` or `unicode_to_ewts`. Does nothing for NULL.
///
/// # Safety
/// `result` should be NULL or a pointer returned from a conversion function, not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_ewts_result(result: *mut EwtsResult) {
    if result.is_null() {
        return;
    }
    // The pointers and lengths come from `new_result`.
    unsafe {
        let result = Box::from_raw(result);
        drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
            result.text.cast::<u8>(),
            result.text_len + 1,
        )));
        drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
            result.warnings,
            result.warnings_len,
        )));
    }
}

fn new_result(text: String, warnings: Vec<EwtsWarning>) -> *mut EwtsResult {
    let text_len = text.len();
    let mut bytes = text.into_bytes();
    bytes.push(0);
    let warnings = warnings.into_boxed_slice();
    Box::into_raw(Box::new(EwtsResult {
        text: Box::into_raw(bytes.into_boxed_slice()).cast::<c_char>(),
        text_len,
        warnings_len: warnings.len(),
        warnings: Box::into_raw(warnings).cast::<EwtsWarning>(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;
    use std::slice;

    unsafe fn text(result: *mut EwtsResult) -> String {
        let bytes = unsafe { slice::from_raw_parts((*result).text.cast::<u8>(), (*result).text_len) };
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[test]
    fn converts_both_ways() {
        unsafe {
            let src = CString::new("rgyu kqa").unwrap();
            let result = ewts_to_unicode(src.as_ptr());
            assert_eq!(text(result), "རྒྱུ་ཀqཨ");
            assert_eq!(CStr::from_ptr((*result).text).to_str().unwrap(), "རྒྱུ་ཀqཨ");
            let warnings = slice::from_raw_parts((*result).warnings, (*result).warnings_len);
            assert_eq!(warnings.len(), 1);
            assert!(matches!(warnings[0].kind, EwtsWarningKind::NotEwts));
            assert_eq!(
                (warnings[0].pos, warnings[0].len, warnings[0].ch),
                (6, 1, u32::from('q'))
            );
            free_ewts_result(result);

            let src = CString::new("རྒྱུ་").unwrap();
            let result = unicode_to_ewts(src.as_ptr());
            assert_eq!(text(result), "rgyu ");
            assert_eq!((*result).warnings_len, 0);
            free_ewts_result(result);
        }
    }

    // These used to panic across `extern "C"`.
    #[test]
    fn no_panics() {
        unsafe {
            assert!(ewts_to_unicode(ptr::null()).is_null());
            assert!(unicode_to_ewts(ptr::null()).is_null());
            free_ewts_result(ptr::null_mut());

            let nul_escape = CString::new(format!("ka{}u0000ka", char::from(92))).unwrap();
            let result = ewts_to_unicode(nul_escape.as_ptr());
            assert_eq!(text(result), "ཀ\0ཀ");
            free_ewts_result(result);

            let invalid_utf8 = CString::new(b"ka\xffka".to_vec()).unwrap();
            let result = ewts_to_unicode(invalid_utf8.as_ptr());
            assert_eq!(text(result), "ཀ\u{fffd}ཀ");
            free_ewts_result(result);
        }
    }
}
