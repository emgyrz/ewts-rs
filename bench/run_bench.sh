#!/bin/bash

# Compares the speed of ewts-rs with other EWTS converters, in both directions. See README.md.
# BENCH_CPU sets the core the benchmarks are pinned to (default 2).

set -euo pipefail
cd "$(dirname "$0")"

# Pinned versions of the other converters; the JS ones are in package.json.
PYEWTS_COMMIT=065f499757fc557ac5af3245e2754f908693da68
JAVA_CONVERTER_COMMIT=c1a6d3f6a5f32f32952f85afbe3610e852e96423
COMMONS_LANG=3.17.0

DEPS=./deps
EWTS_SAMPLE=./sample_ewts_text.txt
UNICODE_SAMPLE=$DEPS/sample_unicode.txt
RESULTS=$DEPS/results.tsv

# Fetches one commit of a git repo, unless it is already there.
fetch_commit () {
  local url=$1 commit=$2 dir=$3
  if [ "$(git -C "$dir" rev-parse HEAD 2>/dev/null)" != "$commit" ]; then
    rm -rf "$dir"
    git init -q "$dir"
    git -C "$dir" fetch -q --depth 1 "$url" "$commit"
    git -C "$dir" checkout -q FETCH_HEAD
  fi
}

prepare_rust () {
  cargo build --quiet --release -p bench -p ewts-c
  ../target/release/bench --unicode "$EWTS_SAMPLE" "$UNICODE_SAMPLE"
  local lib=../target/release/libewts.so
  if [[ $OSTYPE == darwin* ]]; then
    lib=../target/release/libewts.dylib
  fi
  g++ -O2 -std=c++20 cpp_bench.cpp "$lib" -o "$DEPS/cpp_bench"
}

prepare_js () {
  wasm-pack --quiet build ../ewts-wasm --target nodejs --release --out-dir "$PWD/$DEPS/ewts-wasm"
  npm install --silent --no-package-lock
}

prepare_python () {
  fetch_commit https://github.com/OpenPecha/pyewts.git "$PYEWTS_COMMIT" "$DEPS/pyewts"
}

prepare_java () {
  local lang=$DEPS/commons-lang3-$COMMONS_LANG
  if [ ! -d "$lang" ]; then
    curl -sSfL "https://archive.apache.org/dist/commons/lang/binaries/commons-lang3-$COMMONS_LANG-bin.tar.gz" \
      | tar -xz -C "$DEPS"
  fi
  if [ "$(git -C "$DEPS/java_converter" rev-parse HEAD 2>/dev/null)" != "$JAVA_CONVERTER_COMMIT" ] \
    || [ ! -f "$DEPS/EwtsConverter.jar" ]; then
    fetch_commit https://github.com/buda-base/ewts-converter.git "$JAVA_CONVERTER_COMMIT" "$DEPS/java_converter"
    rm -rf "$DEPS/java_classes"
    javac -nowarn -d "$DEPS/java_classes" -classpath "$lang/commons-lang3-$COMMONS_LANG.jar" \
      "$DEPS"/java_converter/src/main/java/io/bdrc/ewtsconverter/*.java
    jar cf "$DEPS/EwtsConverter.jar" -C "$DEPS/java_classes" .
  fi
  JAVA_CLASSPATH="$lang/commons-lang3-$COMMONS_LANG.jar:$DEPS/EwtsConverter.jar"
}

# Battery power and frequency scaling make the numbers jump: say so.
check_env () {
  local online=(/sys/class/power_supply/*/online)
  if [ -e "${online[0]}" ] && ! grep -qx 1 "${online[@]}"; then
    echo "WARNING: running on battery, the numbers will be lower and unstable" >&2
  fi
  local profile=/sys/firmware/acpi/platform_profile
  if [ -r "$profile" ]; then
    echo "Power profile: $(cat "$profile")"
  fi
  PIN=()
  if command -v taskset >/dev/null; then
    PIN=(taskset -c "${BENCH_CPU:-2}")
  fi
}

print_versions () {
  echo "Date: $(date -u +%Y-%m-%d)"
  if [ -r /proc/cpuinfo ]; then
    echo "CPU: $(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2 | xargs)"
  fi
  echo "ewts-rs: $(git describe --always --dirty), $(rustc --version)"
  echo "Node $(node --version): jsewts $(node -p "require('jsewts/package.json').version")," \
    "ewts-js (tibetan-ewts-converter) $(node -p "require('tibetan-ewts-converter/package.json').version")"
  echo "$(python3 --version): pyewts ${PYEWTS_COMMIT:0:7}"
  echo "Java $(javac -version 2>&1 | tail -n1 | cut -d' ' -f2): ewts-converter ${JAVA_CONVERTER_COMMIT:0:7}"
}


echo "Preparing..."
mkdir -p "$DEPS"
prepare_rust
prepare_js
prepare_python
prepare_java
check_env

echo "Running..."
: > "$RESULTS"
"${PIN[@]}" ../target/release/bench "$EWTS_SAMPLE" "$UNICODE_SAMPLE" | tee -a "$RESULTS"
"${PIN[@]}" "$DEPS/cpp_bench" "$EWTS_SAMPLE" "$UNICODE_SAMPLE" | tee -a "$RESULTS"
"${PIN[@]}" node ./js_tools_bench.js "$EWTS_SAMPLE" "$UNICODE_SAMPLE" "$DEPS/ewts-wasm" | tee -a "$RESULTS"
"${PIN[@]}" java -classpath "$JAVA_CLASSPATH" java_bench.java "$EWTS_SAMPLE" "$UNICODE_SAMPLE" | tee -a "$RESULTS"
"${PIN[@]}" python3 python_tools_bench.py "$EWTS_SAMPLE" "$UNICODE_SAMPLE" "$DEPS/pyewts" | tee -a "$RESULTS"

echo
print_versions
echo
python3 report.py "$RESULTS"
