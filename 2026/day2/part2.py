#!/usr/bin/env python

import sys
from collections import Counter

if len(sys.argv) <= 1:
    print('Using default input file')
    fileName = 'input.txt'
else:
    fileName = sys.argv[1]

with open(fileName) as f:
    program = f.read().strip()

WAYPOINTS_DICT = {
    'r': 0,
    'o': 1,
    'y': 2,
    'g': 3,
    'b': 4,
    'v': 5,
}

freqs = Counter(program)

cur_color = 'r'
total = 0
for color in ['r', 'v', 'b', 'g', 'y', 'o']:
    if freqs[color] == 0:
        continue

    if cur_color != color:
        a = WAYPOINTS_DICT[color]
        b = WAYPOINTS_DICT[cur_color]
        if a <= b:
            a += len(WAYPOINTS_DICT)

        new_dist = a - b
        total += new_dist
        freqs[color] -= 1

    total += freqs[color] * len(WAYPOINTS_DICT)
    freqs[color] = 0
    cur_color = color

print(total)
