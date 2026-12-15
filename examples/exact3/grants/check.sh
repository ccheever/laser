#!/bin/bash
source /Users/ccheever/k-port/lanes/grants/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/grants"
S="$LANE_ROOT/scratch"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$S"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
mkdir -p "$S"
pin=$(cat "$KPORT/compiler-pin")
case ${1:-all} in
    bench) python3 oracle/prepare.py ;;
    all)
        bash oracle/collect.sh 2>&1 | tee "$S/collect.log"
        python3 oracle/record.py ;;
    replay)
        python3 oracle/build.py
        exec "$LASER" test "$S/test.lsrk" --target=native64 ;;
    *) echo 'usage: ./check.sh [bench|replay]' >&2; exit 2 ;;
esac
python3 oracle/build.py
"$LASER" build "$S/grants.lsrk" --target=native64 --release --lean --emit-abi "$S/native" > "$S/build.log" 2>&1 || { head -40 "$S/build.log"; exit 1; }
head -3 "$S/build.log"
clang -std=c11 -ffp-contract=off -O3 -c "$S/native/grants.c" -o "$S/grants.o"
(
    cd "$LANE_ROOT/rust"
    cargo rustc --offline --locked --manifest-path "$S/oracle/Cargo.toml" --bin grants-oracle --release -- -C link-arg="$S/grants.o"
)
if [[ ${1:-all} == bench ]]; then
    /usr/bin/time -l "$CARGO_TARGET_DIR/release/grants-oracle" bench 2>&1 | tee "$S/bench.log"
    exit
fi
"$CARGO_TARGET_DIR/release/grants-oracle" | tee "$S/direct.log"
"$LASER" test "$S/test.lsrk" --target=native64 2>&1 | tee "$S/test.log"
python3 oracle/wasm.py 2>&1 | tee "$S/wasm.log"
"$LASER" verify "$S/grants.lsrk" --lean --target=native64 > "$S/lean.log" 2>&1 || { head -20 "$S/lean.log"; exit 1; }
grep 'LEAN CHECKED' "$S/lean.log"
python3 oracle/mutate.py | tee "$S/mutations.log"
bash oracle/adapter/test.sh 2>&1 | tee "$S/adapter.log"
test "$pin" = "$(cat "$KPORT/compiler-pin")"
python3 oracle/evidence.py
