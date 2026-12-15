#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then
  target=${CARGO_TARGET_DIR:-}
  cache=${LASER_CACHE_DIR:-}
  source "$LANE_ROOT/lane-env.sh"
  export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}" LASER_CACHE_DIR="${cache:-$LASER_CACHE_DIR}"
fi
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
  CARGO_TARGET_DIR=$(mktemp -d)
  export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
mkdir -p "$LASER_CACHE_DIR"
if [[ ${1:-} != library ]]; then
  if [[ -n ${LANE_ROOT:-} && -z ${RUST_TREE:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
  export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the pinned Exact3 checkout}}"
fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
