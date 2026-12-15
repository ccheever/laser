#!/bin/bash
set -euo pipefail
out=$1
d=$(cd "$(dirname "$0")/../.." && pwd -P)
python3 "$d/oracle/adapter/skip.py" "$out"
export GC_ABI="$out/probed.rs" CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
source "$d/oracle/bun.sh"
bun --version > "$out/bun-version"
python3 "$d/../oracle/adapter/overlay.py" "$out"
python3 "$d/oracle/adapter/overlay.py" "$out"
cd "$out/integrated/game"
rustc --version > "$out/adapter-version"
export CARGO_ENCODED_RUSTFLAGS="-L$out"
export CARGO_ENCODED_RUSTDOCFLAGS="-L$out"
cargo build --offline --locked -p exact-game-data
# Only this separately compiled FFI bridge needs const_eval_select.
RUSTC_BOOTSTRAP=gc_names rustc --edition 2021 --crate-name gc_names --crate-type rlib \
    --extern exact_game_data="$CARGO_TARGET_DIR/debug/libexact_game_data.rlib" \
    "$d/oracle/adapter/names.rs" -o "$out/libgc_names.rlib"
for package in exact-game-core exact-game-drift; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -65 "$out/$package.log"
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
mkdir -p core/examples/probe
cp "$d/oracle/deep.rs" core/examples/probe/
cp "$d/oracle/adapter/probe.rs" core/examples/gc_delivery_probe.rs
cargo run --offline --locked -p exact-game-core --example gc_delivery_probe | tee "$out/probe.log"
python3 "$d/oracle/adapter/skip.py" "$out" "$CARGO_TARGET_DIR/debug/examples/gc_delivery_probe"
bash "$d/oracle/fixtures.sh" "$out" integrated
diff -qr "$out/stock-trace" "$out/integrated-trace"
