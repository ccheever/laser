#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
group="$(basename "$PWD")"
cd ..
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/groups/$group"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
K_PIN="$("$LASER" --version | sed -n 's/.*git=\([^ ]*\).*/\1/p')"
export K_PIN
[[ -n "$K_PIN" ]]
case "${1:-check}" in
  quick)
    export AH_JNI_QUICK=1
    python3 oracle/group.py "$group" capture
    exec python3 oracle/group.py "$group" adapter ;;
  focused) exec python3 jni/oracle/focus.py test "${@:2}" ;;
  joined)
    export TMPDIR="$CARGO_TARGET_DIR/android_hybrid"
    exec python3 jni/oracle/joined.py ;;
  sweep) exec python3 jni/oracle/sweep.py refresh ;;
  audit) python3 jni/oracle/sweep.py refresh ;;
  check) python3 jni/oracle/sweep.py ;;
  *) exec python3 oracle/group.py "$group" "$@" ;;
esac
python3 jni/oracle/vendor.py
python3 jni/oracle/focus.py test
python3 jni/oracle/run.py "$group"
TMPDIR="$CARGO_TARGET_DIR/android_hybrid" python3 jni/oracle/joined.py
python3 jni/oracle/receipt.py "${1:-check}"
