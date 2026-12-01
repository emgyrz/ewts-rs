# Changelog

All notable changes to ewts-rs: the `ewts` Rust library, `ewts-cli`, `ewts-c` and the npm package `ewts`
(`ewts-wasm`). All of them are versioned together since 1.0.0.

## [1.0.0] - 2026-12-01

### Added

- **Unicode → EWTS**: `unicode_to_ewts` in Rust and C, `unicodeToEwts` in JS, `--source-type unicode` in the CLI.
  Its result converts back to the source text, except where a warning says it does not (see
  [Round trip and warnings](README.md#round-trip-and-warnings)).
- **Warnings** in both directions, with the position of the problem in the source: an ASCII char that is not EWTS,
  a bad escape, an unclosed `[`, a stray `.`, a repeated final sign; signs in non-canonical order, chars with no EWTS
  and so on.
- Nested `[...]` and escapes inside them (EWTS rule 9); typographic apostrophes `ʼ` `ʹ` `‘` `’` `ʾ` are read as `'`.
- The CLI reads the text from stdin: `ewts < file.txt`.
- TypeScript types in the npm package; docs on docs.rs.

### Speed

EWTS → Unicode is 2.6-2.8 times faster than in 0.1 in Rust and C, 2.3 times in wasm, with no setup cost.
Compared with other converters: 18-120 times faster for EWTS → Unicode, 3-50 times for Unicode → EWTS
(see [the comparison](README.md#speed-comparison-with-other-converters)).

### Changed

The API is simpler and not compatible with 0.1: functions instead of the `EwtsConverter` object, results with
warnings instead of strings; the CLI takes the text as an argument instead of `--input`. Rust 1.88 or newer is
required.

## 2026-10-12: ewts 0.1.4, ewts-cli 0.1.4, ewts-c 0.1.1, npm ewts 0.1.7

### Fixed

- A panic (an index underflow in debug builds) when `w` after a syllable-initial `b` or `y` was checked as a lower
  form (#1).

## 2024-12-11: ewts 0.1.3, ewts-cli 0.1.3, ewts-c 0.1.0, npm ewts 0.1.6

### Added

- `ewts-c`: the C library, with headers for C, C++ and Cython.

## 2024-12-01: npm ewts 0.1.5

Package and README fixes.

## 2024-11-30: ewts 0.1.2, ewts-cli 0.1.2, npm ewts 0.1.3

### Fixed

- A letter or vowel right after non-Tibetan text or an unknown char was attached to the letter before them, as if
  there were nothing in between.

### Added

- Benchmarks against other converters.

## 2024-11-29: npm ewts 0.1.0 - 0.1.1

### Added

- The wasm module on npm, for bundlers, Node.js and browsers.

## 2024-11-28: ewts 0.1.1, ewts-cli 0.1.1

### Added

- Stacks with superscript and subscript letters, prefixes that could be superscripts.
- Non-Tibetan text in `[...]` and single non-Tibetan chars.
- Tests for the EWTS rules.

### Changed

- The CLI binary is called `ewts`.

## 2024-11-21: ewts 0.1.0, ewts-cli 0.1.0

First version: EWTS → Unicode as a Rust library and a CLI.

[1.0.0]: https://github.com/emgyrz/ewts-rs/compare/0.1.4...1.0.0
