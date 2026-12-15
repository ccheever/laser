#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
out=$1
shift
mkdir -p "$out"
export TMPDIR="$out" PYTHONDONTWRITEBYTECODE=1
for path in "$@"; do
    kind=delivery
    if [[ $path == base/* ]]; then kind=base; fi
    name=$(basename "$path" .lsrk)
    echo "Running $path"
    kmutate "$path" --root . --run "bash delivery/oracle/fault.sh $kind" \
      --timeout 45 --jobs "${MUTATION_JOBS:-2}" --out "$out/$name.tsv" > "$out/$name.log" 2>&1 || {
        if ! grep -q ' seeded, ' "$out/$name.log" || ! test -s "$out/$name.tsv"; then
            tail -10 "$out/$name.log"
            exit 1
        fi
    }
    tail -3 "$out/$name.log"
done
