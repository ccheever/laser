#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-}" in
    k-only) ;;
    ""|bench) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}" ;;
    *) echo "usage: ./check.sh [k-only|bench]" >&2; exit 2 ;;
esac
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "${CARGO_TARGET_DIR:?}"
export TMPDIR
TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/seam-check.XXXXXXXX")
echo "Working directory $TMPDIR"
# Use the system linker for SDK stubs unsupported by ld64.lld.
if [[ $(uname -s) == Darwin ]]; then export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld; fi
python3 oracle/base.py
python3 -u oracle/run.py "$@"
if [[ $# -eq 0 ]]; then
    python3 oracle/dependents.py
    python3 -u oracle/controls.py
    python3 oracle/shared_check.py
    python3 oracle/slots_check.py
    python3 oracle/state_check.py
    echo "Evidence $TMPDIR/evidence.json"
elif [[ $1 == k-only ]]; then
    python3 oracle/shared_check.py k-only
    python3 oracle/slots_check.py k-only
    python3 oracle/state_check.py k-only
fi
