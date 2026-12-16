#!/usr/bin/env bash
set -eu
w=$CC_WORK
export RUSTC_WRAPPER="$PWD/oracle/link.sh"
cd "$w/$1"
for case in hello_core hello_core_all hello_core_flex hello_core_flex_buttons hello_core_inline notes_core rows_core launch_core; do
    args=()
    if [[ $case == launch_core ]]; then args=(baseline); fi
    cargo run --offline --locked -p exact-core-cost --example "$case" -- "${args[@]}" > "$w/$1.$case.log" 2>&1 || { tail -30 "$w/$1.$case.log"; exit 1; }
    echo "$case passed"
done
EXACT_NOTES_ROWS=$(printf "%0257d" 3) cargo run --offline --locked -p exact-core-cost --example notes_core > "$w/$1.notes_long.log" 2>&1 || { tail -30 "$w/$1.notes_long.log"; exit 1; }
