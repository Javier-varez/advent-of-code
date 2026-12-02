#!/usr/bin/env python

import sys

class Waypoint:
    WAYPOINTS_DICT = {
        'r': 0,
        'o': 1,
        'y': 2,
        'g': 3,
        'b': 4,
        'v': 5,
    }

    WAYPOINTS_LIST = ['r', 'o', 'y', 'g', 'b', 'v']

    def __init__(self, w):
        self.w = w

    def previous(self):
        pos = self.WAYPOINTS_DICT[self.w]
        previous_pos = (pos + len(self.WAYPOINTS_LIST) - 1) % len(self.WAYPOINTS_LIST)
        return Waypoint(self.WAYPOINTS_LIST[previous_pos])

    def distance_from(self, other):
        a = self.WAYPOINTS_DICT[self.w]
        b = self.WAYPOINTS_DICT[other.w]
        if a <= b:
            a += len(self.WAYPOINTS_LIST)

        return a - b


def build_freq_table(program):
    freqs = {
        'r': 0,
        'o': 0,
        'y': 0,
        'g': 0,
        'b': 0,
        'v': 0,
    }

    for pos in program:
        freqs[pos] += 1
    return freqs

def find_waypoint(freqs, cur_waypoint):
    waypoint = cur_waypoint
    for i in range(len(Waypoint.WAYPOINTS_LIST)):
        if freqs[waypoint.w] > 0:
            freqs[waypoint.w] -= 1
            return waypoint
        waypoint = waypoint.previous()

    return None

def main():
    if len(sys.argv) <= 1:
        print('Using default input file')
        fileName = 'input.txt'
    else:
        fileName = sys.argv[1]

    with open(fileName) as f:
        program = f.read().strip()

    freqs = build_freq_table(program)

    cur_waypoint = Waypoint('r')
    distance = 0

    while True:
        next_waypoint = find_waypoint(freqs, cur_waypoint)
        if next_waypoint is None:
            break

        distance += next_waypoint.distance_from(cur_waypoint)
        cur_waypoint = next_waypoint

    print(distance)

if __name__ == '__main__':
    main()
