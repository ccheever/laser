#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
w=$CC_WORK
cp oracle/build_trace.rs "$w/build_trace.rs"
echo '#[path="source.inc"] mod sources;' >> "$w/build_trace.rs"
sed -n '/^fn main()/,$p' "$RUST_TREE/engine/core-cost/build.rs" >> "$w/build_trace.rs"
rustc --edition 2021 "$w/build_trace.rs" -o "$w/build_trace"
(cd "$RUST_TREE/engine/core-cost" && "$w/build_trace") > "$w/build.trace"
