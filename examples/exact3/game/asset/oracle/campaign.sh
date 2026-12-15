#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${LASER:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1
dir=$(mktemp -d "$TMPDIR/asset-mutations.XXXXXXXX")
echo "$dir"
if [[ $# == 0 ]]; then set -- *.lsrk; fi
status=0
for file in "$@"; do
    kmutate "$file" --root "$PWD" --jobs "${JOBS:-1}" --out "$dir/${file%.lsrk}.tsv" \
        --run "python3 oracle/fault.py $file" || status=1
done
exit "$status"
