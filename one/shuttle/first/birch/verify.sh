#!/bin/sh
# Builds shuttle.dylib, and ends with 0 only if it is shown for every input of every length and every state of a printer
# that each access stays in what was handed over, that no call stops the process, and that every call ends.
set -eu
cd "$(dirname "$0")"
rm -f shuttle.dylib
laser=${LASER:-r/laser.py}
fail() { echo "not shown: $1"; exit 1; }
for tool in python3 clang nm objdump otool; do command -v "$tool" > /dev/null || fail "$tool is missing"; done
[ -f "$laser" ] || fail "$laser is missing"
work=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$work"' EXIT
LASER_CACHE=$work/cache                                     # nothing is known from before
export LASER_CACHE

# 1. The prover: each check, loop and call in each function. It ends with 0 only if none is open and all were asked.
python3 -B "$laser" stops shuttle.lsr --seconds 120 > "$work/said" 2>&1 || { cat "$work/said"; fail 'the prover leaves something open'; }
cat "$work/said"

# 2. The release build of the same file. It refuses whatever nobody has looked into: C, instructions by hand, devices.
MADE=$work sh build.sh "$work/out.dylib"
python3 -B "$laser" build shuttle.lsr -o "$work/shuttle.c"  # the C that it is made of, only to look at

# 3. What the prover said, the door in C, and what the finished library has and takes.
python3 -B look.py "$work"
mv "$work/out.dylib" shuttle.dylib
echo 'Shown: accesses in bounds, no stop, and an end, for every input and every state.'
