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

Measured 2026-12-01 on AMD Ryzen 7 PRO 7840U (AC power, `performance` profile), ewts-rs 1.0.0, rustc 1.100.1,
Node 24.22.1 (jsewts 1.0.4, ewts-js as npm `tibetan-ewts-converter` 1.0.1), Java 17.0.21.1 (ewts-converter
c1a6d3f), Python 3.14.8 (pyewts 065f499).

## How it is measured

- The EWTS text is [sample_ewts_text.txt](https://github.com/emgyrz/ewts-rs/blob/master/bench/sample_ewts_text.txt)
  (64 KB); the Unicode text is its conversion by ewts-rs (152 KB). Speed is in MB of the source text (UTF-8).
- Every benchmark does the same: untimed warm-up runs for at least 3 s (the JIT compilers of Java and JS need it),
  then 30 timed runs, each one timed on its own; it prints the median and the best speed. The table shows the
  median.
- The results are not used in the timed code, except to keep them from being optimized away.
- The benchmarks are pinned to one core with `taskset` where it is available (`BENCH_CPU`, default 2).
- The other converters are pinned to the versions above: npm versions in `package.json`, git commits in
  `run_bench.sh`. ewts-rs is built from this repo, the wasm module too.

Battery power and power-saving profiles make the numbers lower and jumpy: `run_bench.sh` warns when it runs on
battery.

## How to run it yourself

The following programs should be available from your terminal:
- cargo, wasm-pack
- git, curl
- node, npm
- python3
- a JDK (`java`, `javac`, `jar`)
- g++

Then:
```sh
git clone https://github.com/emgyrz/ewts-rs.git
cd ./ewts-rs/bench
./run_bench.sh
```

It downloads the other converters into `deps/`, builds everything, runs the benchmarks (about a minute) and
prints the versions and the table above.
