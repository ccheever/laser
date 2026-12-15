#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/websources${KMUTATE_ROOT:+-mutation}"
case "${1:-check}" in
    k) export TMPDIR="$TMPDIR-k" ;;
    replay|mutations) ;;
    bench) : "${RUST_TREE:?}"; export TMPDIR="$TMPDIR-bench" ;;
    *) : "${RUST_TREE:?}" ;;
esac
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true BUN_CONFIG_NO_INSTALL=1
if [[ "${1:-}" == mutations ]]; then
    shift
    exec python3 -B oracle/mutate.py "$@"
fi
exec python3 -B oracle/check.py "$@"
