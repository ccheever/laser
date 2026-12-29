#!/bin/sh
# ./race.sh [ROUNDS] [WORD]: the library in r/std against Rust's, with a copy of the Rust as control. WORD picks the kinds of work that have it in their name.
set -e
cd "$(dirname "$0")"; D=$(mktemp -d)
python3 -B ../../../r/laser.py build std.lsrr -o $D/s.dylib
rustc --edition 2021 -C opt-level=3 -C codegen-units=1 -C lto=fat -C panic=abort --crate-type cdylib -A warnings -o $D/r.dylib lib.rs; cp $D/r.dylib $D/copy.dylib
cc -O2 -o $D/race race.c
$D/race $D/s.dylib $D/r.dylib $D/copy.dylib ${1:-41} $2 > $D/times.txt || { tail -1 $D/times.txt; exit 1; }
python3 -B ../../control/once/race.py $D/times.txt; uptime; rm -r $D
