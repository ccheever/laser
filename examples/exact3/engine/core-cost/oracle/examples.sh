#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
w=$CC_WORK
export RUSTC_WRAPPER="$PWD/oracle/link.sh"
cd "$w/$1"
for case in hello_core hello_core_all hello_core_flex hello_core_flex_buttons hello_core_inline notes_core rows_core launch_core; do
    args=()
    if [[ $case == launch_core ]]; then args=(baseline); fi
    cargo run --offline --locked -p exact-core-cost --example "$case" -- "${args[@]}" > "$w/$1.$case.log" 2>&1 || { tail -30 "$w/$1.$case.log"; exit 1; }
    echo "$case passed"
done
