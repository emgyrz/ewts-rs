# ewts-cli

[![Crates.io Version](https://img.shields.io/crates/v/ewts-cli)](https://crates.io/crates/ewts-cli)

CLI tool to convert text between EWTS (Extended Wylie Transliteration Scheme) and Tibetan Unicode symbols, in both
directions. EWTS writes Tibetan in Latin letters: `bkra shis bde legs/` is `བཀྲ་ཤིས་བདེ་ལེགས།`.

#### [Try it online](https://tibetan.academy/en/instruments/wylie-converter/)

Follows the EWTS rules of
[The Tibetan and Himalayan Library](https://www.thlib.org/reference/transliteration/#!essay=/thl/ewts/rules/);
each rule is tested in [rules_test.rs](https://github.com/emgyrz/ewts-rs/blob/master/ewts/src/rules_test.rs).

It is part of [ewts-rs](https://github.com/emgyrz/ewts-rs), a set of libs and apps that also has
a Rust library, a wasm module and a C library.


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
https://github.com/user-attachments/assets/28f62452-abf4-437f-b973-666a6a36403e


#### Installation
Requires Rust 1.88 or newer.
```sh
cargo install ewts-cli
```

## License
Licensed under either of [Apache License, Version 2.0](https://github.com/emgyrz/ewts-rs/blob/master/LICENSE-APACHE)
or [MIT license](https://github.com/emgyrz/ewts-rs/blob/master/LICENSE-MIT) at your option.
