#!/usr/bin/env python3

# Turns the benchmark lines ("name, direction, median MB/s, best MB/s", tab-separated) into a Markdown table:
# report.py <results file>

import sys

DIRECTIONS = {'etu': 'EWTS → Unicode', 'ute': 'Unicode → EWTS'}
BASE = 'ewts-rs (Rust)'

medians = {}
for line in open(sys.argv[1], encoding='utf8'):
    name, direction, median, _best = line.rstrip('\n').split('\t')
    medians.setdefault(name, {})[direction] = float(median)


def cell(name, direction):
    median = medians[name].get(direction)
    base = medians.get(BASE, {}).get(direction)
    if median is None:
        return '-'
    if base is None or name == BASE:
        return f'{median:.2f}'
    return f'{median:.2f} ({base / median:.1f}x slower)'


print('| Converter | ' + ' | '.join(f'{d}, MB/s' for d in DIRECTIONS.values()) + ' |')
print('|---|' + '---|' * len(DIRECTIONS))
for name in medians:
    print(f'| {name} | ' + ' | '.join(cell(name, d) for d in DIRECTIONS) + ' |')
