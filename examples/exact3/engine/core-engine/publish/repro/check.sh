#!/bin/bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ce-publish/repro"
mkdir -p "$TMPDIR"
cat vendor/base/007/text.lsrk ../../../scene/{types,bytes,reorder_payload,read,sides,snapshot}.lsrk repro/entry.lsrk > "$TMPDIR/entry.lsrk"
"$LASER" run "$TMPDIR/entry.lsrk" --entry ce_probe_entry
"$LASER" check repro/collector.lsrk
