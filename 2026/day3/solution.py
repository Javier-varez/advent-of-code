#!/usr/bin/env python

import sys

if len(sys.argv) <= 1:
    print('Using default input file')
    fileName = 'input.txt'
else:
    fileName = sys.argv[1]

tree_map = {
}

with open(fileName) as f:
    for row, line in enumerate(f.readlines()):
        for col, char in enumerate(line):
            if char == '#':
                tree_map[(row,col)] = True

def check(other_row, other_col):
    return (other_row, other_col) in tree_map

part1 = 0
for row, col in tree_map:
    for other_row, other_col in tree_map:
        if other_row != row or other_col <= col:
            continue

        distance = other_col - col
        other_row = row + distance
        if check(other_row, col) and check(other_row, other_col):
            part1 += 1

print(part1)

part2 = 0
for row, col in tree_map:
    for other_row, other_col in tree_map:
        if other_col <= col or other_row < row:
            continue

        if other_col == col and other_row == row:
            continue

        row_dist = other_row - row
        col_dist = other_col - col

        row_x1 = row + col_dist
        col_x1 = col - row_dist

        row_x2 = other_row + col_dist
        col_x2 = other_col - row_dist

        if check(row_x1, col_x1) and check(row_x2, col_x2):
            part2 += 1

print(part2)
