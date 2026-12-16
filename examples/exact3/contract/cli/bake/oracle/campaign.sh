#!/usr/bin/env bash
# Called from the group root by check.sh audit. Every mutant is built
# in a private copy. Keep the full seeded operator, line and result.
set -euo pipefail
export BAKE_CLI="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/cli-bake/audit"
mkdir -p "$TMPDIR"
result=0
while read -r name; do
    kmutate "$name.lsrk" --root . --seed 2 --max 40 --jobs 2 --fast "python3 -B oracle/fast.py $name" --out "$TMPDIR/$name.tsv" \
      --run './oracle/audit.sh' || result=1
done < <(cat order; echo view_index)
python3 oracle/limits.py > "$TMPDIR/limits.json" || result=1
exit "$result"
