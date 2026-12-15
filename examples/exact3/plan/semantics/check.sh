#!/usr/bin/env bash
set -eo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -u
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
cd "$(dirname "$0")"
exec python3 oracle/check.py "$@"
