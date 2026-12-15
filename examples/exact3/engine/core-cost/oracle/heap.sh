#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
w=$CC_WORK
export RUSTC_WRAPPER="$PWD/oracle/link.sh"
for mode in reference adapter; do
    code=0
    (cd "$w/$mode" && cargo test --offline --locked --release --target-dir "$CARGO_TARGET_DIR/cc-heap" -p exact-core-cost --test phases -- --ignored --nocapture --test-threads=1) > "$w/$mode.heap.log" 2>&1 || code=$?
    echo "$code" > "$w/$mode.heap.exit"
    (cd "$w/$mode" && cargo run --offline --locked --release --target-dir "$CARGO_TARGET_DIR/cc-heap" -p exact-core-cost --example cc_edges) > "$w/$mode.release_edges" 2> "$w/$mode.release_edges.log" || { tail -20 "$w/$mode.release_edges.log"; exit 1; }
    grep -E '^CORE a note|^test result:' "$w/$mode.heap.log" || tail -20 "$w/$mode.heap.log"
done
cmp "$w/reference.release_edges" "$w/adapter.release_edges"
