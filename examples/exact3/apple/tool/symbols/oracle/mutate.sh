#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export SYMBOL_TYPES="$PWD/../types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/symbols/mutations"
mkdir -p "$TMPDIR"
result=0
for file in "$@"; do
    kmutate "$file.lsrk" --root . --jobs "${SYMBOL_MUTATION_JOBS:-1}" --max "${SAMPLES:-12}" --out "$TMPDIR/$file.tsv" --run 'SYMBOL_WORK="$KMUTATE_ROOT/work" bash check.sh mutant' || result=1
done
exit "$result"
