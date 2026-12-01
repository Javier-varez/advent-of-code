#!/usr/bin/env bash

cd $(dirname "$0")

histogram=$(cat input.txt | sort | uniq -c | sort -n)

echo "Part 1: "
tail -n 3 <<<"$histogram" | sed 's/^[[:space:]]*[0-9]*[[:space:]]*//' | paste -sd '*' - | bc

echo "Part 2: "
head -n 3 <<<"$histogram" | sed 's/^[[:space:]]*[0-9]*[[:space:]]*//' | paste -sd '*' - | bc
