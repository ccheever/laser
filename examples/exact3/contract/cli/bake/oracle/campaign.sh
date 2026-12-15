#!/usr/bin/env bash
# Called from the group root by check.sh audit. Every mutant is built
# in a private copy. Keep the full seeded operator, line and result.
set -euo pipefail
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export TMPDIR="$CARGO_TARGET_DIR/cli-bake/audit"
mkdir -p "$TMPDIR"
result=0
while read -r name; do
    kmutate "$name.lsrk" --root . --out "$TMPDIR/$name.tsv" \
      --run './oracle/audit.sh' || result=1
done <order
exit "$result"
