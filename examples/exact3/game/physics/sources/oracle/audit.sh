#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
out="$CARGO_TARGET_DIR/ps_audit/sweeps"
mkdir -p "$out"
# Pass only the names of changed modules. Historical samples stay at their pins.
test "$#" -gt 0
for module do
    test -f "$module.lsrk"
    kmutate "$module.lsrk" --root . --max 40 --jobs 2 --timeout 180 \
        --fast "python3 -B oracle/fast.py $module" --run './check.sh replay' \
        --out "$out/$module.tsv" || { test -s "$out/$module.tsv" && grep -q SURVIVED "$out/$module.tsv" || exit 1; }
done
python3 -B oracle/sweep.py "$out"
if grep -Eq 'SURVIVED|timeout' "$out"/*.tsv; then exit 1; fi
