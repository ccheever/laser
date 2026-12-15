#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
w=$CC_WORK
cargo rustc --offline --locked --release --manifest-path oracle/domain/Cargo.toml -- -L "native=$w"
"$CARGO_TARGET_DIR/release/cc-domain" | tee "$w/domain"
for mode in reference adapter; do
    if [[ $mode == reference ]]; then
        python3 oracle/work.py reference
        (export RUSTC_WRAPPER="$PWD/oracle/link.sh"; cd "$w/reference"; cargo test --offline --locked --no-fail-fast -p exact-core-cost --tests -- --test-threads=1) > "$w/$mode.log" 2>&1 || { tail -50 "$w/$mode.log"; exit 1; }
    else
        bash oracle/adapter.sh --tests > "$w/$mode.log" 2>&1 || { tail -50 "$w/$mode.log"; exit 1; }
    fi
    grep '^test result:' "$w/$mode.log"
    awk '/Running tests\/cc_/{keep=1} keep{print} /^test result:/{keep=0}' "$w/$mode.log" > "$w/$mode.portable"
    bash oracle/observe.sh "$mode"
    cmp oracle/vectors.txt "$w/$mode.cc_vectors"
    cmp oracle/judge.jsonl "$w/$mode.cases"
    cmp oracle/trace.txt "$w/$mode.cc_trace"
    bash oracle/examples.sh "$mode" > "$w/$mode.examples" || { tail -30 "$w/$mode.examples"; exit 1; }
    bash oracle/extra.sh "$mode"
    bash oracle/hold.sh "$mode"
done
cmp "$w/reference.events" "$w/adapter.events"
cmp "$w/reference.cc_cells" "$w/adapter.cc_cells"
cmp "$w/reference.cc_edges" "$w/adapter.cc_edges"
cmp "$w/reference.cc_harvest" "$w/adapter.cc_harvest"
python3 oracle/bypass.py > "$w/control"
bash oracle/heap.sh
