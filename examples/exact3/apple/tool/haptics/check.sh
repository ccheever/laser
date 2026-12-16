#!/bin/sh
if [ -n "${CHECK_SHELL_ENV:-}" ]; then . "$CHECK_SHELL_ENV"; fi
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
case "${1:-}" in
    build) ;;
    storage) exec python3 -B oracle/storage.py ;;
    bench) : "${RUST_TREE:?}" ;;
    *) : "${RUST_TREE:?}"
       python3 -B oracle/storage.py ;;
esac
exec python3 -B oracle/check.py "$@"
