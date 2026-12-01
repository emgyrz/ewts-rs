# ewts-rs

Converter between EWTS (Extended Wylie Transliteration Scheme) and Tibetan Unicode, in both directions:
a Rust library, a JS module (wasm), a C library and a command line tool.

EWTS writes Tibetan in Latin letters: `bkra shis bde legs/` is `བཀྲ་ཤིས་བདེ་ལེགས།`.

![emaho](https://github.com/user-attachments/assets/a1d52bcf-70ea-42b9-87d0-0dee860988d9)
#### [Try it online](https://tibetan.academy/en/instruments/wylie-converter/)
<br />


Follows the EWTS rules of
[The Tibetan and Himalayan Library](https://www.thlib.org/reference/transliteration/#!essay=/thl/ewts/rules/);
each rule is tested in [rules_test.rs](https://github.com/emgyrz/ewts-rs/blob/master/ewts/src/rules_test.rs).

Fast: 18-120x faster than the other open-source EWTS converters
[we compared](#speed-comparison-with-other-converters) for EWTS → Unicode, 3-50x for Unicode → EWTS.

<br />


Can be used:
- as a Rust library - [ewts](#ewts)
- as a command line tool - [ewts-cli](#ewts-cli)
- in JS (via wasm) - [ewts-wasm](#ewts-wasm)
- as a C dynamic library in C/C++/Cython - [ewts-c](#ewts-c)


## Round trip and warnings
- `unicode_to_ewts` gives EWTS that `ewts_to_unicode` converts back to the source text, unless there is a lossy
  warning (`UnicodeWarningKind::is_lossy`): with `SignOrder` the signs of a stack come back in canonical order
  (`ཀིྱ` gives `kyi`, which gives `ཀྱི`), with `NotEquivalent` a char comes back as chars that are not canonically
  equivalent to it (`ༀ` gives `oM`, which gives `ཨོཾ`).
  Precomposed chars come back as their canonically equivalent parts: `གྷ` (U+0F43) gives `g+ha`, which gives
  `ག` + `ྷ`. Non-Tibetan text is kept and put in `[...]`, except line breaks, tabs and non-ASCII spaces.
- The converter does not fix the input: if it is written incorrectly, the result has incorrect characters.
  Both directions report what looks wrong in `warnings` (see below), with the position in the source.
- The one exception: typographic apostrophes `ʼ` `ʹ` `‘` `’` `ʾ` `´`, which word processors often put instead of `'`,
  are read as `'`: `ba’i` gives `བའི`. Inside `[...]` they are kept as is. `unicode_to_ewts` puts
  them in brackets (`ka[’]`), so its result converts back exactly.

The kinds of warnings are the same in Rust, C and JS; the CLI prints them as text (`not EWTS`):

| Kind | Source | Meaning | Lossy |
|---|---|---|---|
| `NotEwts` | EWTS | A char that means nothing in EWTS (`q`, `,`, `ж`); copied as is | |
| `BadEscape` | EWTS | A backslash with nothing after it, or a bad `\u` / `\U` escape; copied as is | |
| `UnclosedBracket` | EWTS | A `[` with no `]`: the rest of the input is non-Tibetan text | |
| `StrayDot` | EWTS | A `.` that is neither between two letters nor before a vowel; it does nothing | |
| `RepeatedFinal` | EWTS | The same final sign twice in a row (`ka^^`, `kaMM`) | |
| `SignOrder` | Unicode | Signs of a stack not in canonical order: they come back in canonical order | yes |
| `NotEquivalent` | Unicode | A char written as chars that are not canonically equivalent to it (`ༀ` gives `oM`) | yes |
| `NoLetter` | Unicode | A vowel sign, subjoined letter or final with no letter to attach to; written as an escape | |
| `NoEwts` | Unicode | A Tibetan char with no EWTS; written as an escape | |

"Lossy" means the EWTS converts back to a different text.


## ewts [![Crates.io Version](https://img.shields.io/crates/v/ewts)](https://crates.io/crates/ewts) [![docs.rs](https://img.shields.io/docsrs/ewts)](https://docs.rs/ewts/latest/ewts/)
Core conversion library. Requires Rust 1.88 or newer.

#### Example:
```rust
let ewts_str = "oM aHhU~M` badz+ra gu ru pad+ma sid+d+hi hU~M`:";

let tib_unicode_str = ewts::ewts_to_unicode(ewts_str).unicode;

assert_eq!(tib_unicode_str, "ཨོཾ་ཨཿཧཱུྂ་བཛྲ་གུ་རུ་པདྨ་སིདྡྷི་ཧཱུྂ༔");

// And back.
assert_eq!(ewts::unicode_to_ewts("བཀྲ་ཤིས་བདེ་ལེགས།").ewts, "bkra shis bde legs/");

// Both directions also return warnings about suspicious input, with byte positions.
let result = ewts::ewts_to_unicode("kqa");
assert_eq!(result.warnings[0].kind, ewts::EwtsWarningKind::NotEwts);
assert_eq!(result.warnings[0].pos, 1);
```

## ewts-cli [![Crates.io Version](https://img.shields.io/crates/v/ewts-cli)](https://crates.io/crates/ewts-cli)
Command line tool for conversion.

#### Example:
```sh
$ ewts "bkra shis bde legs/"
# བཀྲ་ཤིས་བདེ་ལེགས།

$ ewts --source-type unicode "བཀྲ་ཤིས་བདེ་ལེགས།"
# bkra shis bde legs/

# without the text argument, the text is read from stdin and written back as is
$ ewts < text_ewts.txt > text_unicode.txt
$ echo "bkra shis" | ewts
# བཀྲ་ཤིས

# warnings go to stderr
$ ewts "kqa"
# ཀqཨ
# warning at byte 1: not EWTS "q"

# text that starts with "-" goes after "--"
$ ewts -- "-i"
# ཨྀ

$ ewts --help
# ...
# Usage: ewts [OPTIONS] [TEXT]
#
# Arguments:
#   [TEXT]  Text to convert; without it, the text is read from stdin
#
# Options:
#   -s, --source-type <SOURCE_TYPE>  Type of input symbols [default: ewts] [possible values: ewts, unicode]
#   -h, --help                       Print help
#   -V, --version                    Print version
```


#### Demo
https://github.com/user-attachments/assets/165687ad-8417-4f4f-a6a3-4429b2063944


#### Installation
```sh
cargo install ewts-cli
```


## ewts-wasm [![Npm Version](https://img.shields.io/npm/v/ewts)](https://www.npmjs.com/package/ewts)
WASM module for the browser, Node.js or other JS environments.

See details in [ewts-wasm/README.md](https://github.com/emgyrz/ewts-rs/tree/master/ewts-wasm).

#### Installation
```sh
npm install ewts
```

#### Usage
```javascript
import init, {ewtsToUnicode, unicodeToEwts} from 'ewts'

await init() // loads the wasm in the browser; does nothing in Node.js

const {unicode, warnings} = ewtsToUnicode("oM ma Ni pad+me hU~M/")
console.log(unicode)
// "ཨོཾ་མ་ཎི་པདྨེ་ཧཱུྃ།"

console.log(unicodeToEwts(unicode).ewts)
// "oM ma Ni pad+me hU~M/"

console.log(ewtsToUnicode("kqa").warnings)
// [{ kind: "NotEwts", pos: 1, len: 1, ch: "q" }]
```

## ewts-c

A small wrapper around the core library for C, C++, Cython or anything that can call C code.
See [ewts-c/README.md](https://github.com/emgyrz/ewts-rs/tree/master/ewts-c) for building and details,
the [example](https://github.com/emgyrz/ewts-rs/tree/master/ewts-c/examples)
and [benchmark code](https://github.com/emgyrz/ewts-rs/blob/master/bench/cpp_bench.cpp).

```c
EwtsResult *result = ewts_to_unicode("bkra shis kqa");
printf("%s\n", result->text);  // བཀྲ་ཤིས་ཀqཨ
for (size_t i = 0; i < result->warnings_len; i++) {
  EwtsWarning w = result->warnings[i];  // kind: EwtsWarningKind_NotEwts, pos: 11, len: 1, ch: 'q'
}
free_ewts_result(result);

result = unicode_to_ewts("བཀྲ་ཤིས་");  // result->text: "bkra shis "
free_ewts_result(result);
```



## Speed comparison with other converters

I do not know who will need to transliterate large amounts of text,
but still I want to mention the difference in the speed of some implementations.

Median speed in MB/s of the source text, both directions:

| Converter | EWTS → Unicode, MB/s | Unicode → EWTS, MB/s | Code |
|---|---|---|---|
| ewts-rs (Rust) | 96.67 | 112.80 | [src/main.rs](https://github.com/emgyrz/ewts-rs/blob/master/bench/src/main.rs) |
| ewts-rs (C++ bindings) | 90.01 (1.1x slower) | 111.08 (1.0x slower) | [cpp_bench.cpp](https://github.com/emgyrz/ewts-rs/blob/master/bench/cpp_bench.cpp) |
| ewts-rs (wasm, Node.js) | 58.25 (1.7x slower) | 79.20 (1.4x slower) | [js_tools_bench.js](https://github.com/emgyrz/ewts-rs/blob/master/bench/js_tools_bench.js) |
| [jsewts](https://github.com/buda-base/jsewts) | 5.24 (18.4x slower) | 6.22 (18.1x slower) | [js_tools_bench.js](https://github.com/emgyrz/ewts-rs/blob/master/bench/js_tools_bench.js) |
| [ewts-js](https://github.com/rogerespel/ewts-js) | 3.53 (27.4x slower) | 8.48 (13.3x slower) | [js_tools_bench.js](https://github.com/emgyrz/ewts-rs/blob/master/bench/js_tools_bench.js) |
| [ewts-converter (Java)](https://github.com/buda-base/ewts-converter) | 4.54 (21.3x slower) | 37.74 (3.0x slower) | [java_bench.java](https://github.com/emgyrz/ewts-rs/blob/master/bench/java_bench.java) |
| [pyewts](https://github.com/OpenPecha/pyewts) | 0.80 (120.8x slower) | 2.29 (49.3x slower) | [python_tools_bench.py](https://github.com/emgyrz/ewts-rs/blob/master/bench/python_tools_bench.py) |

Measured 2026-12-01 on AMD Ryzen 7 PRO 7840U (AC power). How it is measured, the versions of the other converters
and how to run it yourself: [bench/README](https://github.com/emgyrz/ewts-rs/tree/master/bench).



## References
- EWTS symbols [table](https://www.thlib.org/reference/transliteration/#!essay=/thl/ewts/tables/).



## License
Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
