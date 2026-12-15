#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
w=$CC_WORK
export RUSTC_WRAPPER="$PWD/oracle/link.sh"
cd "$w/$1"
for case in counted table; do
    code=0
    args=()
    if [[ $case == counted ]]; then args=(--show-output); fi
    cargo test --offline --locked --no-fail-fast -p exact-core-cost --test "$case" -- --ignored --test-threads=1 "${args[@]}" > "$w/$1.$case.log" 2>&1 || code=$?
    echo "$code" > "$w/$1.$case.exit"
    grep '^test result:' "$w/$1.$case.log" || tail -20 "$w/$1.$case.log"
done
