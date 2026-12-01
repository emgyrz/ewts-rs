# ewts

WASM module to convert text between EWTS (Extended Wylie Transliteration Scheme) and Tibetan Unicode symbols, in both
directions. EWTS writes Tibetan in Latin letters: `bkra shis bde legs/` is `བཀྲ་ཤིས་བདེ་ལེགས།`.


![emaho](https://github.com/user-attachments/assets/a1d52bcf-70ea-42b9-87d0-0dee860988d9)
#### [Try it online](https://tibetan.academy/en/instruments/wylie-converter/)
<br />



Follows the EWTS rules of
[The Tibetan and Himalayan Library](https://www.thlib.org/reference/transliteration/#!essay=/thl/ewts/rules/);
each rule is tested in [rules_test.rs](https://github.com/emgyrz/ewts-rs/blob/master/ewts/src/rules_test.rs).

Fast: in Node.js 9-17x faster than the JS EWTS converters (jsewts, ewts-js)
[we compared](https://github.com/emgyrz/ewts-rs/tree/master/bench).

It is part of [ewts-rs](https://github.com/emgyrz/ewts-rs), a set of libs and apps that also has
a Rust library, a CLI tool and a C library.


## Installation
```sh
npm install ewts
```

## Usage
The package is an ES module, built by [wasm-pack](https://rustwasm.github.io/wasm-pack/) with `--target web`.
Call the default export, `init()`, once before the other functions: in the browser it loads the wasm file next to
the module (bundlers that handle `new URL('…', import.meta.url)`, like Vite, copy it themselves). In Node.js the wasm
is loaded at import and `init()` does nothing, so the same code works in both.

Where the wasm file is served from elsewhere (esbuild, a CDN), pass its URL: `init({ module_or_path: url })`;
the file is `ewts/index_bg.wasm`.

```javascript
import init, {ewtsToUnicode, unicodeToEwts} from 'ewts'

await init()

const {unicode, warnings} = ewtsToUnicode("oM ma Ni pad+me hU~M/")
console.log(unicode)
// "ཨོཾ་མ་ཎི་པདྨེ་ཧཱུྃ།"

console.log(unicodeToEwts(unicode).ewts)
// "oM ma Ni pad+me hU~M/"
```

Both functions return a plain object: `{ unicode, warnings }` or `{ ewts, warnings }`.
Each warning is `{ kind, pos, len, ch }`: `pos` and `len` are UTF-16 indexes, like those of JS strings, so
`src.slice(pos, pos + len)` is the fragment the warning is about.

```javascript
const src = "kqa ka^^"
for (const w of ewtsToUnicode(src).warnings) {
  console.log(w.kind, src.slice(w.pos, w.pos + w.len))
}
// NotEwts q
// RepeatedFinal ^
```

Kinds for `ewtsToUnicode`: `NotEwts`, `BadEscape`, `UnclosedBracket`, `StrayDot`, `RepeatedFinal`;
for `unicodeToEwts`: `SignOrder`, `NotEquivalent`, `NoLetter`, `NoEwts`. `Other` is a kind added in a newer version
of the Rust library.
See [the Rust docs](https://docs.rs/ewts/latest/ewts/) for what they mean.

#### Examples

Examples are stored at [./examples](https://github.com/emgyrz/ewts-rs/blob/master/ewts-wasm/examples) dir.

To view it at work do:
```sh
git clone https://github.com/emgyrz/ewts-rs.git
cd ewts-rs/ewts-wasm

# builds the package into ./pkg; the examples use it
./build.sh
cd examples
npm i

# prints to console conversion result
node ./usage_in_node.js

# opens browser with simple page where `ewts` is used
npx http-server . -o "/usage_in_browser_without_bundlers.html"
```

## License
Licensed under either of [Apache License, Version 2.0](https://github.com/emgyrz/ewts-rs/blob/master/LICENSE-APACHE)
or [MIT license](https://github.com/emgyrz/ewts-rs/blob/master/LICENSE-MIT) at your option.
