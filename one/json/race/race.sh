#!/bin/sh
# ./race.sh COMPILER [ROUNDS] [SOURCES] [RUST]: builds all, checks both against Python's reader, races them and measures memory. COMPILER is the folder with laser.py.
set -e
cd "$(dirname "$0")"; D=$(mktemp -d); mkdir $D/t; python3 -B texts.py $D/t
python3 -B "$1/laser.py" build "${3:-../s}/json.lsrr" -o $D/s.dylib
rustc --edition 2024 -C opt-level=3 -C codegen-units=1 -C lto=fat -C panic=abort --crate-type cdylib -A warnings -o $D/r.dylib "${4:-../rust}/lib.rs"; cp $D/r.dylib $D/copy.dylib
cc -O2 -o $D/race race.c
python3 -B ../check.py $D/s.dylib 7 3000 | tail -1; python3 -B ../check.py $D/r.dylib 7 3000 | tail -1
$D/race $D/s.dylib $D/r.dylib $D/copy.dylib $D/t ${2:-41} > $D/times.txt; python3 -B ../../control/once/race.py $D/times.txt
for i in 1 2 3 4 5; do for w in 0 1 2 3; do for l in 0 1; do $D/race $D/s.dylib $D/r.dylib $D/copy.dylib $D/t 0 $w $l; done; done; done > $D/memory.txt
python3 -c "
import statistics as s, sys
r = {}
for l in open('$D/memory.txt'): a, b, c = l.split(); r.setdefault(a, ([], []))[int(b)].append(int(c))
for k, (a, b) in r.items(): print(f'{k:10} {s.median(a) / 1e6:.1f} MB in S, {s.median(b) / 1e6:.1f} in Rust: {s.median(a) / s.median(b):.2f}')"
uptime; echo $D
