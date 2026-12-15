#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/text-tables/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" CLANG_MODULE_CACHE_PATH="$LANE_ROOT/scratch/clang"
src="$LANE_ROOT/laser/examples/exact3/text/tables/oracle/adapter"
cd "$TMPDIR"
cat tables.lsrk "$src/projection.lsrk" > projection.lsrk
"$LASER" build projection.lsrk --lean --release --target=native64 --emit-abi projection > projection.log
clang -O3 -std=c11 -ffp-contract=off -c projection/projection.c -o projection.o
llvm-ar rcsD libprojection.a projection.o
rustc -O --edition=2021 -C link-arg=projection.o "$src/static.rs" -o project-values
python3 "$src/workspace.py"
./project-values > integrated/text/tables/src/static.rs
cd integrated
export RUSTFLAGS="-L native=$TMPDIR"
cp "$src/Cargo.lock" .
echo "Integrated crate"
cargo test --offline --locked -p exact-text-tables
echo "Integrated engine"
cargo test --offline --locked -p exact-text
echo "Integrated reconstructed"
EXACT_UCD_DIR="$TMPDIR/reconstructed" cargo test --offline --locked \
    -p exact-text-tables --test ucd_roundtrip unicode_full -- --ignored --nocapture
if [[ -n "$(printenv EXACT_UCD_DIR || true)" ]]; then
    echo "Integrated official"
    cargo test --offline --locked -p exact-text-tables --test ucd_roundtrip unicode_full -- --ignored --nocapture
fi
