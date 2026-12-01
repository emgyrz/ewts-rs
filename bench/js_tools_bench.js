#!/usr/bin/env node

// Speed of the JS converters and of ewts-rs as wasm:
// js_tools_bench.js <EWTS file> <Unicode file> <ewts-wasm built with `wasm-pack --target nodejs`>

const fs = require('fs')
const path = require('path')

const jsewts = require('jsewts')
const { EwtsConverter } = require('tibetan-ewts-converter')

// The same in all the benchmarks: untimed warm-up runs for at least 3 s (the JIT compilers need it), then timed runs.
const WARMUP = 5
const WARMUP_SECONDS = 3
const RUNS = 30

const [ewtsFile, unicodeFile, wasmDir] = process.argv.slice(2)
const ewts = fs.readFileSync(ewtsFile, 'utf8')
const unicode = fs.readFileSync(unicodeFile, 'utf8')
const wasm = require(path.resolve(wasmDir))
const ewtsJs = new EwtsConverter()

measure('ewts-rs (wasm)', 'etu', ewts, s => wasm.ewtsToUnicode(s))
measure('ewts-rs (wasm)', 'ute', unicode, s => wasm.unicodeToEwts(s))
measure('jsewts', 'etu', ewts, s => jsewts.fromWylie(s))
measure('jsewts', 'ute', unicode, s => jsewts.toWylie(s))
measure('ewts-js', 'etu', ewts, s => ewtsJs.to_unicode(s))
measure('ewts-js', 'ute', unicode, s => ewtsJs.to_ewts(s))

// Prints "name, direction, median MB/s, best MB/s", tab-separated.
function measure(name, direction, src, convert) {
  const warmup = performance.now()
  for (let i = 0; i < WARMUP || performance.now() - warmup < WARMUP_SECONDS * 1000; i++) {
    convert(src)
  }
  const times = []
  for (let i = 0; i < RUNS; i++) {
    const start = performance.now()
    convert(src)
    times.push((performance.now() - start) / 1000)
  }
  times.sort((a, b) => a - b)
  const mb = Buffer.byteLength(src) / 1e6
  console.log([name, direction, (mb / times[RUNS >> 1]).toFixed(2), (mb / times[0]).toFixed(2)].join('\t'))
}
