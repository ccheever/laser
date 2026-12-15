#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/session-web/tmp"
mkdir -p "$TMPDIR"
case "${1:-}" in
    audit) exec python3 -B oracle/audit.py ;;
    ""|bench|k-only|trace|harvest) exec python3 -B oracle/check.py "$@" ;;
    *) echo "usage: ./check.sh [bench|k-only|trace|harvest|audit]" >&2; exit 2 ;;
esac
