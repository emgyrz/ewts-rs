#include <cstdarg>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <ostream>
#include <new>

/// What a warning is about. The first five come from `ewts_to_unicode`, the rest from `unicode_to_ewts`.
enum class EwtsWarningKind {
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
};

/// A problem in the input.
struct EwtsWarning {
  EwtsWarningKind kind;
  /// Byte offset in the source string. If the source is not valid UTF-8, offsets are in the source with each
  /// invalid sequence replaced by U+FFFD (3 bytes).
  size_t pos;
  /// Byte length of the fragment the warning is about.
  size_t len;
  /// The Unicode code point at `pos`.
  uint32_t ch;
};

/// The result of a conversion. Free it with `free_ewts_result`.
struct EwtsResult {
  /// The converted text, NUL-terminated. It has a NUL inside only if the source has a `\u0000` escape:
  /// use `text_len` for such input.
  char *text;
  /// Byte length of `text` without the terminating NUL.
  size_t text_len;
  EwtsWarning *warnings;
  size_t warnings_len;
};

extern "C" {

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
EwtsResult *ewts_to_unicode(const char *ewts_src);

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
EwtsResult *unicode_to_ewts(const char *unicode_src);

/// Frees a result of `ewts_to_unicode` or `unicode_to_ewts`. Does nothing for NULL.
///
/// # Safety
/// `result` should be NULL or a pointer returned from a conversion function, not freed yet.
void free_ewts_result(EwtsResult *result);

}  // extern "C"
