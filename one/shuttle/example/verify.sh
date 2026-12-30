#!/bin/sh
# Builds rises.dylib, and ends with 0 only if it is shown for every input of every length
# that it reads only what it is handed, that it never stops, and that it ends.
set -eu
cd "$(dirname "$0")"
laser=${LASER:-../r/laser.py}
rm -f rises.dylib
LASER_CACHE=$(mktemp -d "$PWD/.verify.XXXXXX")              # nothing is known from before
export LASER_CACHE
trap 'rm -rf "$LASER_CACHE"' EXIT
# Nobody looks into C functions and instructions by hand, so there are none, and no other file.
if grep -nE '^(extern|raw|use) ' rises.lsr; then
    echo 'not shown: this would have to be believed'
    exit 1
fi
# Each check, loop and call in each function: 1 if one is open, or if nobody could ask.
python3 -B "$laser" stops rises.lsr --seconds 60
# The same source. It is refused if its machine code asks for memory or calls C, as rises.lsr says.
python3 -B "$laser" build rises.lsr -o "$LASER_CACHE/rises.dylib"
# What it takes from others: only what a stop needs, and nothing gets there.
nm -u "$LASER_CACHE/rises.dylib" | sort > "$LASER_CACHE/taken"
if grep -vxE '_(__stderrp|abort|fprintf|fputc)' "$LASER_CACHE/taken"; then
    echo 'not shown: the library calls something else'
    exit 1
fi
mv "$LASER_CACHE/rises.dylib" rises.dylib
echo 'Shown: bounded reads, no stop, and an end, for every input.'
