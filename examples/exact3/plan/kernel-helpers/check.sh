#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
export TMPDIR="${CARGO_TARGET_DIR:?}/../kernel-helpers"
mkdir -p "$TMPDIR"
python3 oracle/check.py "$@"
if [[ $# -eq 0 ]]; then python3 oracle/audit.py; fi
