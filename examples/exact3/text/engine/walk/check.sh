#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="${ENGINE_SCRATCH:-$LANE_ROOT/scratch}/walk"
else
    export TMPDIR="$CARGO_TARGET_DIR/exact-text-walk"
fi
if [[ -z "${K_PIN:-}" ]]; then
    K_PIN=$("$LASER" --version | sed -n 's/.*git=\([0-9a-f]*\).*/\1/p')
    export K_PIN
fi
mkdir -p "$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
export PYTHONPATH="$(cd ../oracle && pwd)"
if [[ "${1:-}" == bench ]]; then
    export TMPDIR="$TMPDIR/bench"
    mkdir -p "$TMPDIR"
    export CARGO_TARGET_DIR="$TMPDIR/target"
    exec python3 oracle/baseline.py
fi
if [[ "${1:-}" == test ]]; then
    cp oracle/vectors/{advance,driver,width}.bin "$TMPDIR/"
fi
# A killed capture must never enter the ordinary Cargo suite.
for tree in stock integrated; do
    trace="$TMPDIR/$tree/text/engine/tests/walk_trace.rs"
    if [[ -f "$trace" ]] && grep -q 'trait TraceWalk' "$trace"; then unlink "$trace"; fi
done
python3 ../oracle/section.py walk "$@"
if [[ "${1:-full}" == full ]]; then
    python3 oracle/audit.py
fi
