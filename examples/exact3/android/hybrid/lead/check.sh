#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)/fields"
mkdir -p "$CARGO_TARGET_DIR/fields"
TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/fields/run.XXXXXXXX")
export TMPDIR
printf "Field run in %s\n" "$TMPDIR"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
cd "$(dirname "$0")"
exec python3 oracle/run.py "$@"
