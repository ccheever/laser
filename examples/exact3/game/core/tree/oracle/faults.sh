#!/bin/bash
# Seed kmutate faults into each named implementation file and replay the
# committed Rust vectors against every copy (oracle/replay.py). Results
# go to $OUT as <file>.tsv. Needs LASER and kmutate on PATH.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd -P)
export TREE_CORE="$(dirname "$here")"
out="${OUT:?set OUT to a directory for the results}"
mkdir -p "$out"
# kmutate exits non-zero when a fault survives; every file is still swept
# and the script fails at the end.
status=0
for file in "$@"; do
    kmutate "$here/$file" --root "$here" --run 'python3 oracle/replay.py' --seed "${SEED:-1}" \
        --max "${MAX:-30}" --jobs "${JOBS:-2}" --timeout 900 --out "$out/$(echo "$file" | tr / _).tsv" || status=1
done
exit $status
