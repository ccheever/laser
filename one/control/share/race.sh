#!/bin/sh
# ./race.sh COMPILER THREADS ROUNDS: builds all and races them. COMPILER is the folder with laser.py. Then ../once/race.py says what came out.
set -e
cd "$(dirname "$0")"
D=$(mktemp -d); trap "rm -rf $D" EXIT; (cd rust && CARGO_TARGET_DIR="$D/target" cargo build --release --offline -q)
python3 -B "$1/laser.py" build --cores share.lsrr -o "$D/share.dylib"
cp "$D/target/release/libshare.dylib" "$D/rust1.dylib"; cp "$D/target/release/libshare.dylib" "$D/rust2.dylib"
clang -O2 race.c -o "$D/race"
cd "$D"; LASER_HANDS=$2 RAYON_NUM_THREADS=$2 ./race "$3" > times.txt; python3 -B "$OLDPWD/../once/race.py" times.txt; uptime
