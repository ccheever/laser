#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export TMPDIR="${TMPDIR:-${CARGO_TARGET_DIR:?}/..}" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
export TMPDIR="$(cd "$TMPDIR" && pwd)"
export PA_RUSTC="$(cd "$RUST_TREE" && rustup which rustc)"
exec python3 oracle/run.py "$@"
