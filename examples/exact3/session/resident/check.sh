#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export TMPDIR="${CARGO_TARGET_DIR:?}/resident-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ "${1:-}" == joined ]]; then shift; exec python3 oracle/join.py "$@"; fi
exec python3 oracle/run.py "$@"
