#!/usr/bin/env bash
set -euo pipefail
# The native reference driver links Cargo artifacts with rustc.
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
case "${1:-}" in
    replay|k-only) ;;
    *) : "${RUST_TREE:?}" ;;
esac
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
