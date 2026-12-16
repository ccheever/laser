#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
group="$(basename "$PWD")"
cd ..
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/groups/$group"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export K_PIN="$("$LASER" --version | sed -n 's/.*git=\([^ ]*\).*/\1/p')"
[[ -n "$K_PIN" ]]
case "${1:-check}" in
  sweep) exec python3 jni/oracle/sweep.py refresh ;;
  check) python3 jni/oracle/sweep.py ;;
esac
exec python3 oracle/group.py "$group" "$@"
