#!/usr/bin/env python

import sys

if len(sys.argv) <= 1:
    print('Using default input file')
    fileName = 'input.txt'
else:
    fileName = sys.argv[1]

waypoints = {
    'r': 0,
    'o': 1,
    'y': 2,
    'g': 3,
    'b': 4,
    'v': 5,
}

with open(fileName) as f:
    program = f.read().strip()

cur_pos_type = 'r'
cus_pos_count = 0
for pos in program:
    prev_idx = waypoints[cur_pos_type]
    new_idx = waypoints[pos]
    if new_idx <= prev_idx:
        new_idx += 6

    cus_pos_count += new_idx - prev_idx
    cur_pos_type = pos

print(cus_pos_count)
