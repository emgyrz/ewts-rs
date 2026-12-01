#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * What a warning is about. The first five come from `ewts_to_unicode`, the rest from `unicode_to_ewts`.
 */
typedef enum EwtsWarningKind {
  /**
   * A char that means nothing in EWTS (`q`, `ж`), copied as is.
   */
  EwtsWarningKind_NotEwts,
  /**
   * A backslash with nothing after it, or a bad `\u` / `\U` escape; copied as is.
   */
  EwtsWarningKind_BadEscape,
  /**
   * A `[` with no `]`: the rest of the input is non-Tibetan text.
   */
  EwtsWarningKind_UnclosedBracket,
  /**
   * A `.` that is neither between two letters nor before a vowel; it does nothing.
   */
  EwtsWarningKind_StrayDot,
  /**
   * The same final sign twice in a row.
   */
  EwtsWarningKind_RepeatedFinal,
  /**
   * Signs of a stack are not in canonical order: the EWTS converts back to them in canonical order.
   */
  EwtsWarningKind_SignOrder,
  /**
   * A char is written as chars that are not canonically equivalent to it.
   */
  EwtsWarningKind_NotEquivalent,
  /**
   * A vowel sign, subjoined letter or final with no letter to attach to; written as an escape.
   */
  EwtsWarningKind_NoLetter,
  /**
   * A Tibetan char with no EWTS; written as an escape.
   */
  EwtsWarningKind_NoEwts,
  /**
   * A kind added in a newer version of the `ewts` library.
   */
  EwtsWarningKind_Other,
} EwtsWarningKind;

/**
 * A problem in the input.
 */
typedef struct EwtsWarning {
  enum EwtsWarningKind kind;
  /**
   * Byte offset in the source string. If the source is not valid UTF-8, offsets are in the source with each
   * invalid sequence replaced by U+FFFD (3 bytes).
   */
  size_t pos;
  /**
   * Byte length of the fragment the warning is about.
   */
  size_t len;
  /**
   * The Unicode code point at `pos`.
   */
  uint32_t ch;
} EwtsWarning;

/**
 * The result of a conversion. Free it with `free_ewts_result`.
 */
typedef struct EwtsResult {
  /**
   * The converted text, NUL-terminated. It has a NUL inside only if the source has a `\u0000` escape:
   * use `text_len` for such input.
   */
  char *text;
  /**
   * Byte length of `text` without the terminating NUL.
   */
  size_t text_len;
  struct EwtsWarning *warnings;
  size_t warnings_len;
} EwtsResult;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 *
 * Converts EWTS-string to Tibetan unicode string.
 * Invalid UTF-8 in the source is read as U+FFFD. Returns NULL if `ewts_src` is NULL.
 *
 * # Example
 * ```cpp
 * EwtsResult *result = ewts_to_unicode("rgyu ");
 * // result->text: "རྒྱུ་"
 * free_ewts_result(result);
 * ```
 *
 * # Safety
 * `ewts_src` should be NULL or a valid pointer to a NUL-terminated string.
 *
 */
struct EwtsResult *ewts_to_unicode(const char *ewts_src);

/**
 *
 * Converts Tibetan unicode string to EWTS-string.
 * Invalid UTF-8 in the source is read as U+FFFD. Returns NULL if `unicode_src` is NULL.
 *
 * # Example
 * ```cpp
 * EwtsResult *result = unicode_to_ewts("རྒྱུ་");
 * // result->text: "rgyu "
 * free_ewts_result(result);
 * ```
 *
 * # Safety
 * `unicode_src` should be NULL or a valid pointer to a NUL-terminated string.
 *
 */
struct EwtsResult *unicode_to_ewts(const char *unicode_src);

/**
 * Frees a result of `ewts_to_unicode` or `unicode_to_ewts`. Does nothing for NULL.
 *
 * # Safety
 * `result` should be NULL or a pointer returned from a conversion function, not freed yet.
 */
void free_ewts_result(struct EwtsResult *result);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus
