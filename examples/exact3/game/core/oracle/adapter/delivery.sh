#!/bin/bash
# Keep the instrumented ABI and declaration helper out of both stock
# Cargo suites. Delivery's probe script restores its private exposures.
set -euo pipefail
out=${1:?joined output}
delivery="$GC_ROOT/delivery/oracle/adapter"
audit="$out/delivery-audit"
mkdir -p "$audit/abi"
ln -s "$out/integrated" "$audit/integrated"
# The example links the whole Core overlay, including its generated
# owner sessions. Keep Cargo's native search path isolated to the audit.
for archive in "$out"/lib*.a; do
    ln -s "$archive" "$audit/${archive##*/}"
done
cp "$out/combined/joined.rs" "$audit/abi/gc.rs"
python3 "$delivery/skip.py" "$audit"
export GC_ABI="$audit/probed.rs" CARGO_TARGET_DIR="$audit/target" CARGO_PROFILE_DEV_DEBUG=0
export CARGO_ENCODED_RUSTFLAGS="-L$audit" CARGO_ENCODED_RUSTDOCFLAGS="-L$audit"
unset GC_SKIP
cd "$out/integrated/game"
cargo build --offline --locked -p exact-game-data
RUSTC_BOOTSTRAP=gc_names rustc --edition 2021 --crate-name gc_names --crate-type rlib \
    --extern exact_game_data="$CARGO_TARGET_DIR/debug/libexact_game_data.rlib" \
    "$delivery/names.rs" -o "$audit/libgc_names.rlib"
python3 "$delivery/probe.py" "$audit"
