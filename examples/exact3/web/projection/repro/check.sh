#!/usr/bin/env bash
if [[ -n "$LANE_ROOT" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/webprojection"
mkdir -p "$TMPDIR"
work=$(mktemp -d "$TMPDIR/repro.XXXXXXXX")
cp ../types.lsrk repro/settlement.lsrk "$work"
{
    echo 'from "types.lsrk" import WebPlan'
    sed -n '/^pub fn web_plan_new(/,/^$/p; /^pub fn web_plan_projection(/,/^$/p' ../facts/plan.lsrk
} > "$work/facts_plan.lsrk"
"$LASER" test "$work/settlement.lsrk" --native-timeout-ms 3600000 --json
# Record a newly supported loan as a reason to remove scratch from the ABI.
if "$LASER" check repro/wide.lsrk > "$work/wide.log" 2>&1; then
    echo "Arena[u64] can now lend its rows. Revisit caller scratch."
else
    grep -F 'LSR0107' "$work/wide.log" | grep -F 'unknown Arena method'
fi
