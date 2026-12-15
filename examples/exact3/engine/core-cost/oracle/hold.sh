#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
w=$CC_WORK
export RUSTC_WRAPPER="$PWD/oracle/link.sh"
cd "$w/$1"
test_name=deciding
if [[ $(uname -s) != Darwin ]]; then test_name=cc_deciding; fi
: > "$w/$1.held"
for op in press reply-one insert-tail move notes-type; do
    log="$w/$1.$op.hold"
    EXACT_CORE_COST_PROFILE="$op" cargo test --offline --locked --no-fail-fast -p exact-core-cost --test "$test_name" -- --exact --ignored hold_for_profile --show-output --test-threads=1 > "$log" 2>&1 || { tail -25 "$log"; exit 1; }
    grep -E '^HELD .* [1-9][0-9]* times$' "$log" | tee -a "$w/$1.held"
done
