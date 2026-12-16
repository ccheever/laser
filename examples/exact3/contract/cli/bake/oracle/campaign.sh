#!/usr/bin/env bash
# Called from the group root by check.sh audit. Every mutant is built
# in a private copy. Keep the full seeded operator, line and result.
set -euo pipefail
export BAKE_CLI="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/cli-bake/audit"
mkdir -p "$TMPDIR"
if [[ $# == 0 ]]; then
    python3 -B oracle/records.py
    exit 0
fi
result=0
for name in "$@"; do
    name=${name%.lsrk}
    if [[ $name != view_index ]]; then grep -Fxq "$name" order; fi
    kmutate "$name.lsrk" --root . --seed 2 --max 40 --jobs 2 \
      --fast "python3 -B oracle/fast.py $name" --out "$TMPDIR/$name.tsv" \
      --run './oracle/audit.sh' || result=1
done
exit "$result"
