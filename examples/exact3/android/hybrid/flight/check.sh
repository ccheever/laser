#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
group="$(basename "$PWD")"
cd ..
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/groups/$group"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export K_PIN="$("$LASER" --version | sed -n 's/.*git=\([0-9a-f]*\).*/\1/p')"
test "${#K_PIN}" = 40
case "${1:-check}" in
  audit|check)
    python3 flight/oracle/sweep.py "${1:-check}"
    python3 oracle/group.py "$group" check
    python3 flight/oracle/products.py
    python3 flight/oracle/integrated.py
    python3 flight/oracle/receipt.py "${1:-check}" ;;
  *) exec python3 oracle/group.py "$group" "$@" ;;
esac
