#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/text-tables/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" CLANG_MODULE_CACHE_PATH="$LANE_ROOT/scratch/clang"
src="$LANE_ROOT/laser/examples/exact3/text/tables/oracle"
cd "$TMPDIR"
"$LASER" build ucd.lsrk --release --lean --target=native64 --emit-abi reader > reader.log
"$LASER" build ucd.lsrk --release --lean --target=wasm32 -o ucd.wasm
clang -std=c11 -O3 -ffp-contract=off -c reader/ucd.c -o reader.o
rustc -O --edition=2021 -C link-arg=reader.o "$src/ucd.rs" -o read-ucd
rustc -O --edition=2021 -C panic=abort -C lto=thin -C codegen-units=1 \
    --extern exact_text_tables="$CARGO_TARGET_DIR/release/libexact_text_tables.rlib" \
    "$src/fixture.rs" -o fixture
mkdir -p reconstructed
(cd reconstructed && ../fixture)
check_ucd() {
    export EXACT_UCD_DIR="$1"
    echo "Checking $EXACT_UCD_DIR"
    cargo test --manifest-path reference/Cargo.toml --offline --locked --release \
        -p exact-text-tables --test ucd_roundtrip unicode_full -- --ignored --nocapture
    ./read-ucd
    node "$src/ucd.mjs"
}
official="$(printenv EXACT_UCD_DIR || true)"
check_ucd "$TMPDIR/reconstructed"
if [[ -n "$official" ]]; then
    check_ucd "$official"
else
    echo "Official UCD unavailable (EXACT_UCD_DIR unset)"
fi
python3 "$src/variants.py"
