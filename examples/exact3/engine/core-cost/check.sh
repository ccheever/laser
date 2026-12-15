#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
if [[ -z ${RUST_TREE:-} ]]; then
    if [[ -n ${LANE_ROOT:-} ]]; then RUST_TREE="$LANE_ROOT/rust"; else RUST_TREE=${EXACT3_BASE:?}; fi
fi
export RUST_TREE
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$(mktemp -d)}
export LASER_CACHE_DIR=${LASER_CACHE_DIR:-"$CARGO_TARGET_DIR/k-cache"}
export CC_WORK="$CARGO_TARGET_DIR/cc-audit"
if [[ ${1:-} == bench ]]; then export CC_WORK="$CARGO_TARGET_DIR/cc-baseline"; fi
mkdir -p "$CC_WORK/abi"
export TMPDIR="$CC_WORK"
w=$CC_WORK
grep -hv '^from ' $(cat modules) > "$w/library.lsrk"
duplicates=$(awk '/^(pub )?(fn|const|record|sum|owner) /{print}' "$w/library.lsrk" |
    sed -E 's/^(pub )?[[:alpha:]]+ ([[:alnum:]_]+).*/\2/' | sort | uniq -d)
if [[ -n $duplicates ]]; then echo "Duplicate declarations $duplicates"; exit 1; fi
"$LASER" build "$w/library.lsrk" --lean --release --emit-abi "$w/abi" 2>&1 | tee "$w/build"
clang -std=c11 -O3 -ffp-contract=off -c "$w/abi/library.c" -o "$w/library.o"
ar rcs "$w/libccost.a" "$w/library.o"
if [[ ${1:-} == bench ]]; then
    rustc --edition 2021 -O oracle/bench.rs -L "$w" -l static=ccost -o "$w/bench"
    python3 oracle/bench.py
    exit
fi
"$LASER" build "$w/library.lsrk" --lean --release --target=wasm32 -o "$w/library.wasm" 2>&1 | tee "$w/wasm"
rustc --edition 2021 oracle/grid.rs -o "$w/grid"
"$w/grid" > "$w/grid.tsv"
cmp oracle/grid.tsv "$w/grid.tsv"
cp oracle/source.rs "$w"
cp "$RUST_TREE/engine/core-cost/src/sources.rs" "$w/source.inc"
rustc --edition 2021 "$w/source.rs" -o "$w/source"
"$w/source" > "$w/source.tsv"
cmp oracle/source.tsv "$w/source.tsv"
bash oracle/build_trace.sh
cmp oracle/build.trace "$w/build.trace"
cmp oracle/launch.trace "$w/launch.trace"
cmp oracle/products.trace "$w/products.trace"
cmp oracle/turns.trace "$w/turns.trace"
python3 oracle/replay.py > "$w/tests"
cat "$w/library.lsrk" "$w/tests" > "$w/replay.lsrk"
"$LASER" test "$w/replay.lsrk" 2>&1 | tee "$w/test"
sed 's/whole==units/whole!=units/' "$w/replay.lsrk" > "$w/fault.lsrk"
if "$LASER" test "$w/fault.lsrk" > "$w/fault" 2>&1; then exit 1; fi
grep -m1 'test_cc_grid' "$w/fault"
sed 's/^pub fn test_cc_/@export_abi\
pub fn test_cc_/' "$w/replay.lsrk" > "$w/wtests.lsrk"
"$LASER" build "$w/wtests.lsrk" --lean --release --target=wasm32 -o "$w/tests.wasm"
node oracle/wasm.js "$w/tests.wasm" | tee "$w/wasm-tests"
bash oracle/generated.sh | tee "$w/gen"
bash oracle/km.sh $(grep -v vendor modules)
python3 oracle/validate.py
bash oracle/integrate.sh
python3 oracle/evidence.py
