#!/bin/sh
# ./race.sh COMPILER THREADS ROUNDS: builds all three and races them. COMPILER is the folder with laser.py.
set -e
cd "$(dirname "$0")"
D=$(mktemp -d); (cd rust && cargo build --release --offline -q)
python3 -B "$1/laser.py" build --cores once.lsrr -o "$D/once.dylib"
cp rust/target/release/librace.dylib "$D/rust1.dylib"; cp rust/target/release/librace.dylib "$D/rust2.dylib"
clang -O2 race.c -o "$D/race"
cd "$D"; LASER_HANDS=$2 RAYON_NUM_THREADS=$2 ./race "$3" > times.txt; echo "$D/times.txt"; uptime
