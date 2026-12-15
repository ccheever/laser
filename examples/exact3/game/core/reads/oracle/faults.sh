#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export READ_CORE=$(cd .. && pwd -P)
out=${1:-"$CARGO_TARGET_DIR/reads-faults"}
mkdir -p "$out"
status=0
while IFS= read -r name; do
    echo "Testing $name"
    kmutate "$name" --root . --run 'python3 -B oracle/committed.py' \
        --jobs "${READ_JOBS:-1}" --out "$out/$name.tsv" || status=1
done < join
exit "$status"
