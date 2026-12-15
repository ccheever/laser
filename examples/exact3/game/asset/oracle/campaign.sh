#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${LASER:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1
dir=${CAMPAIGN_DIR:-$(mktemp -d "$TMPDIR/asset-mutations.XXXXXXXX")}
mkdir -p "$dir/faults"
echo "$dir"
if [[ $# == 0 ]]; then set -- *.lsrk; fi
for file in "$@"; do
    name="$dir/faults/${file%.lsrk}"
    rc=0
    kmutate "$file" --root "$PWD" --jobs "${JOBS:-1}" --seed 1 --max 40 --out "$name.tsv" \
        --run "bash -c 'python3 oracle/fault.py $file'" >"$name.log" 2>&1 || rc=$?
    cat "$name.log"
    # kmutate exits 1 when it lists survivors. Validate each one below.
    [[ $rc == 0 || ( $rc == 1 && -s "$name.tsv" ) ]] || exit "$rc"
done
python3 oracle/results.py "$dir" "$@"
