#!/usr/bin/env python3

# Speed of pyewts: python_tools_bench.py <EWTS file> <Unicode file> <pyewts source dir>

import sys
import time
from pathlib import Path

sys.path.insert(0, sys.argv[3])
from pyewts import pyewts  # noqa: E402

# The same in all the benchmarks: untimed warm-up runs for at least 3 s (the JIT compilers need it), then timed runs.
WARMUP = 5
WARMUP_SECONDS = 3.0
RUNS = 30


def measure(direction, src, convert):
    """Prints "name, direction, median MB/s, best MB/s", tab-separated."""
    warmup = time.perf_counter()
    runs = 0
    while runs < WARMUP or time.perf_counter() - warmup < WARMUP_SECONDS:
        convert(src)
        runs += 1
    times = []
    for _ in range(RUNS):
        start = time.perf_counter()
        convert(src)
        times.append(time.perf_counter() - start)
    times.sort()
    mb = len(src.encode()) / 1e6
    print(f'pyewts\t{direction}\t{mb / times[RUNS // 2]:.2f}\t{mb / times[0]:.2f}')


converter = pyewts()
measure('etu', Path(sys.argv[1]).read_text(encoding='utf8'), converter.toUnicode)
measure('ute', Path(sys.argv[2]).read_text(encoding='utf8'), converter.toWylie)
