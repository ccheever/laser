#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE=${RUST_TREE:-${LANE_ROOT:?}/rust}
export CC_WORK="$CARGO_TARGET_DIR/cc-audit"
mkdir -p "$CC_WORK/abi"
export TMPDIR="$CC_WORK"
w=$CC_WORK
grep -hv '^from ' $(cat modules) > "$w/library.lsrk"
"$LASER" build "$w/library.lsrk" --lean --release --emit-abi "$w/abi" 2>&1 | tee "$w/build"
"$LASER" build "$w/library.lsrk" --lean --release --target=wasm32 -o "$w/library.wasm" 2>&1 | tee "$w/wasm"
rustc --edition 2021 oracle/grid.rs -o "$w/grid"
"$w/grid" > "$w/grid.tsv"
cmp oracle/grid.tsv "$w/grid.tsv"
python3 oracle/replay.py > "$w/tests"
cat "$w/library.lsrk" "$w/tests" > "$w/replay.lsrk"
"$LASER" test "$w/replay.lsrk" 2>&1 | tee "$w/test"
sed 's/whole==units/whole!=units/' "$w/replay.lsrk" > "$w/fault.lsrk"
if "$LASER" test "$w/fault.lsrk" > "$w/fault" 2>&1; then exit 1; fi
grep -m1 'test_cc_grid' "$w/fault"
python3 oracle/evidence.py
