#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${K_SHELL_ENV:-}" ]]; then source "$K_SHELL_ENV"; fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0
case "${1:-full}" in
  full|harvest|core|bench)
    : "${RUST_TREE:?supply the pinned Rust tree}" "${EXACT3_PIN:?}" "${K_PIN:?}"
    ;;
esac
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
