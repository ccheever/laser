#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
w=$CC_WORK
cp oracle/generated.rs "$w/"
rustc -O --edition 2021 "$w/generated.rs" -L "$w" -l static=ccost -o "$w/generated"
"$w/generated"
rustc -O --edition 2021 oracle/limits.rs -L "$w" -l static=ccost -o "$w/limits"
"$w/limits"
