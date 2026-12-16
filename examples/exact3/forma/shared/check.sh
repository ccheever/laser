#!/bin/zsh
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "${0:A:h}/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}" PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/forma-shared-tmp"
mkdir -p "$TMPDIR"
if [[ "${1:-}" == audit ]]; then shift; exec python3 oracle/group_audit.py shared "$@"; fi
if [[ "${1:-}" == lower ]]; then exec python3 oracle/lower.py; fi
if [[ "${1:-}" == cli ]]; then exec python3 oracle/cli.py; fi
exec python3 oracle/shared.py "$@"
