#!/usr/bin/env bash
# Tools and trees come from the environment (see README "How to run").
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}" "${K_PIN:?}"
case "${1:-check}" in
  build|k) ;;
  *) : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}" ;;
esac
export TMPDIR="${ROUTESPEC_WORK:-$CARGO_TARGET_DIR/routespec}" CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} == bench ]]; then export TMPDIR="$TMPDIR-bench"; fi
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
