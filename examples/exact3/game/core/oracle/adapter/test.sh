#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
export GC_ABI="$out/combined/joined.rs" CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export RUSTFLAGS="-Lnative=$out"
python3 "$GC_ROOT/oracle/adapter/overlay.py" "$out" --joined
cd "$out/integrated/game"

# The combined library includes Delivery. World also invokes this script
# on its narrower standalone manifest, which has no outbox exports.
if [[ -f "$out/checks" ]] && grep -qx delivery "$out/checks"; then
    delivery="$GC_ROOT/delivery/oracle/adapter"
    cmp "$GC_ROOT/oracle/adapter/lz.rs" "$delivery/lz.rs"
    python3 "$delivery/overlay.py" "$out"
    export CARGO_ENCODED_RUSTFLAGS="-L$out" CARGO_ENCODED_RUSTDOCFLAGS="-L$out"
    cargo build --offline --locked -p exact-game-data
    # Match the group's isolated declaration bridge. Only the helper
    # uses const_eval_select. Runtime names are hashed by the joined K.
    RUSTC_BOOTSTRAP=gc_names rustc --edition 2021 --crate-name gc_names --crate-type rlib \
        --extern exact_game_data="$CARGO_TARGET_DIR/debug/libexact_game_data.rlib" \
        "$delivery/names.rs" -o "$out/libgc_names.rlib"
    cp "$delivery/probe.rs" core/examples/gc_delivery_probe.rs
    cargo run --offline --locked -p exact-game-core --example gc_delivery_probe | tee "$out/joined-delivery.log"
fi

for package in exact-game-core exact-game-drift; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -45 "$out/$package.log"
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done

# A second executable uses the same sources and native archive. Each
# control skips exactly one binding before its first native call.
cargo build --offline --locked --lib -p exact-game-core --message-format=json > "$out/bypass-deps.jsonl"
python3 "$GC_ROOT/oracle/adapter/bypass.py" "$out"
