# ewts-c

A small wrapper around the [ewts](https://crates.io/crates/ewts) library for C, C++, Cython or anything that can
call C code. Converts text between EWTS (Extended Wylie Transliteration Scheme) and Tibetan Unicode, in both
directions.

See the [example](https://github.com/emgyrz/ewts-rs/tree/master/ewts-c/examples)
and [benchmark code](https://github.com/emgyrz/ewts-rs/blob/master/bench/cpp_bench.cpp).

It is part of [ewts-rs](https://github.com/emgyrz/ewts-rs), a set of libs and apps that also has a Rust library,
a CLI tool and a wasm module.

## Building
Requires Rust 1.88 or newer.
```sh
git clone https://github.com/emgyrz/ewts-rs.git
cd ewts-rs
cargo build --release -p ewts-c
```
The library is `target/release/libewts.so` (`libewts.dylib` on macOS, `ewts.dll` on Windows).
The headers for C, C++ and Cython are generated at build time: `ewts-c/ewts-c.h`, `ewts-c/ewts-cpp.h`,
`ewts-c/ewts-cython.h`.

```sh
g++ example.cpp path/to/libewts.so -O2
```

## Usage
```c
EwtsResult *result = ewts_to_unicode("bkra shis kqa");
printf("%s\n", result->text);  // བཀྲ་ཤིས་ཀqཨ

for (size_t i = 0; i < result->warnings_len; i++) {
  EwtsWarning w = result->warnings[i];
  // w.kind: EwtsWarningKind_NotEwts, w.pos: 11, w.len: 1, w.ch: 'q'
  printf("%d at byte %zu: %.*s\n", w.kind, w.pos, (int)w.len, "bkra shis kqa" + w.pos);
}
free_ewts_result(result);

result = unicode_to_ewts("བཀྲ་ཤིས་");  // result->text: "bkra shis "
free_ewts_result(result);
```

- Every result must be freed with `free_ewts_result`.
- `text` is NUL-terminated; it can have a NUL inside only if the source has a `\u0000` escape, so use
  `text_len` for such input.
- Invalid UTF-8 in the source is read as U+FFFD; `pos` then counts each replaced sequence as 3 bytes.
  A NULL source gives a NULL result.

### Warnings
Each `EwtsWarning` has `kind`, `pos` and `len` (byte offset and length of the fragment in the source string)
and `ch` (the Unicode code point at `pos`).

`ewts_to_unicode` gives:
- `NotEwts`: a char that means nothing in EWTS (`q`, `ж`), copied as is.
- `BadEscape`: a backslash with nothing after it, or a bad `\u` / `\U` escape; copied as is.
- `UnclosedBracket`: a `[` with no `]`; the rest of the input is non-Tibetan text.
- `StrayDot`: a `.` that is neither between two letters nor before a vowel; it does nothing.
- `RepeatedFinal`: the same final sign twice in a row.

`unicode_to_ewts` gives:
- `SignOrder`: signs of a stack are not in canonical order; the EWTS converts back to them in canonical order.
- `NotEquivalent`: a char is written as chars that are not canonically equivalent to it.
- `NoLetter`: a vowel sign, subjoined letter or final with no letter to attach to; written as an escape.
- `NoEwts`: a Tibetan char with no EWTS; written as an escape.

`Other` is a kind added in a newer version of the `ewts` library.

In C the kinds are `EwtsWarningKind_NotEwts` etc.; in C++ `EwtsWarningKind::NotEwts` etc.

## License
Licensed under either of [Apache License, Version 2.0](https://github.com/emgyrz/ewts-rs/blob/master/LICENSE-APACHE)
or [MIT license](https://github.com/emgyrz/ewts-rs/blob/master/LICENSE-MIT) at your option.
