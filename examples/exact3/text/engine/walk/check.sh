#!/bin/bash
set -euo pipefail
mode=${1:-full}
case "$mode" in
    k|test|record|link|full|bench) ;;
    *) echo "usage: ./check.sh [k|test|record|link|full|bench]" >&2; exit 2 ;;
esac
: "${LASER:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR/exact-text-walk/$mode"
export TMPDIR="$(cd "$CARGO_TARGET_DIR/exact-text-walk/$mode" && pwd)"
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
export K_PIN="${K_PIN:-${LASER_PIN:-}}"
cd "$(dirname "$0")"
export PYTHONPATH="$(cd ../oracle && pwd)"
if [[ "$mode" == k ]]; then
    unset RUST_TREE
    exec python3 oracle/standalone.py
fi
: "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
# The shared group runner writes evidence beside its input. Give it a
# private copy, including the sibling manifests used by the full join.
export WALK_BASE="$(cd ../../.. && pwd)/base/snapshot"
if [[ "$mode" == full && -f "$TMPDIR/evidence.json" ]]; then
    unlink "$TMPDIR/evidence.json"
fi
original=$PWD
stage=$(mktemp -d "$TMPDIR/source.XXXXXXXX")
cp -R .. "$stage/engine"
cd "$stage/engine/walk"
export PYTHONPATH="$stage/engine/oracle"
if [[ "$mode" == bench ]]; then
    python3 oracle/baseline.py
    cp bench.json "$TMPDIR/"
    exit
fi
if [[ "$mode" == test || "$mode" == link ]]; then
    cp oracle/vectors/{advance,driver,width}.bin "$TMPDIR/"
fi
# A killed capture must never enter the ordinary Cargo suite.
for tree in stock integrated; do
    trace="$TMPDIR/$tree/text/engine/tests/walk_trace.rs"
    if [[ -f "$trace" ]] && grep -q 'trait TraceWalk' "$trace"; then unlink "$trace"; fi
done
python3 ../oracle/section.py walk "$mode"
if [[ "$mode" == full ]]; then
    python3 oracle/audit.py
    cp evidence.json "$TMPDIR/"
    # The lead deletes the evidence snapshot in its disposable group
    # copy and expects the result there. Never overwrite an existing file.
    if [[ -n "${ENGINE_SCRATCH:-}" && ! -e "$original/evidence.json" ]]; then
        cp evidence.json "$original/"
    fi
    echo "Evidence in $TMPDIR/evidence.json"
fi
