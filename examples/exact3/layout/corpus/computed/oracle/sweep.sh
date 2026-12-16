#!/usr/bin/env bash
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export LC_ORACLE="$(cd ../oracle && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/layout-computed-mutations"
mkdir -p "$TMPDIR"
export LA_WASM_CLANG="${LASER_WASM_CC:-clang}" LASER_WASM_CC="$LC_ORACLE/wasm-cc.sh"
for file in "$@"; do
    kmutate "$file" --root . --max "${MUTATIONS:-4}" --jobs 1 --out "$TMPDIR/$file.tsv" --run 'python3 -B oracle/mutant.py'
done
