#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export K_PIN="${K_PIN:-${LASER_PIN:?}}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/environment-tmp"
mkdir -p "$TMPDIR/bin" "$LASER_CACHE_DIR"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
fi
if [[ $# == 0 ]]; then python3 -B environment/oracle/sweep_state.py; fi
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B environment/oracle/run.py --joined
fi
case "${1:-}" in
    build) unset RUST_TREE ;;
    ""|bench|dependent) : "${RUST_TREE:?Set RUST_TREE to the pinned Rust source tree}" ;;
    *) echo "usage: check.sh [build|bench|dependent]" >&2; exit 2 ;;
esac
if [[ ${1:-} != dependent ]]; then python3 -B environment/oracle/standalone.py "$@"; fi
if [[ $# == 0 || ${1:-} == dependent ]]; then python3 -B environment/oracle/dependent.py; fi
