#!/bin/bash
# Keep the prerequisite core sources fixed. Every group source used by a
# mutant comes from the kmutate copy, including the Data dependency.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${CARGO_TARGET_DIR:=$(mktemp -d)}"
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
out=$(mktemp -d "$CARGO_TARGET_DIR/saves-mutations.XXXXXXXX")
echo "Results in $out"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$out"
export SAVES_CORE="$(cd .. && pwd -P)" SAVES_PILOT="$out/pilot"
bash oracle/pilot.sh "$out"
while IFS= read -r file; do
    name=$(basename "$file" .lsrk)
    rc=0
    kmutate "$file" --root . --max 40 --jobs 2 --fast "bash oracle/mutant.sh $name" --run "env -u SAVES_PILOT bash oracle/mutant.sh $name" --out "$out/$name.tsv" || rc=$?
    # kmutate exits 1 for survivors. Check each against the equivalence table.
    if [[ $rc -gt 1 || ! -s "$out/$name.tsv" ]]; then exit 1; fi
done < join
python3 oracle/mutations.py "$out"
