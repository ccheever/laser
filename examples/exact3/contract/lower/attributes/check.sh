#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${K_PIN:?}"
case "${1:-}" in
  replay|sweep|k-only|audit-edits) ;;
  *) : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 workspace}" ;;
esac
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
