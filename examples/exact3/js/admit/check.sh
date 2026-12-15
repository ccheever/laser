#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
resolve_tool() {
  local tool
  tool=$(command -v "$1") || return 1
  (cd "$(dirname "$tool")" && printf '%s/%s\n' "$PWD" "$(basename "$tool")")
}
LASER=$(resolve_tool "$LASER")
LASER_LEAN_CHECK=$(resolve_tool "$LASER_LEAN_CHECK")
export LASER LASER_LEAN_CHECK
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export JA_ROOT="$(cd "$(dirname "$0")" && pwd)"
export JA_OUTPUT="$CARGO_TARGET_DIR/js-admit-check"
mkdir -p "$JA_OUTPUT"
export TMPDIR="$(mktemp -d "$JA_OUTPUT/run.XXXXXXXX")"
echo "Working directory: $TMPDIR"
if [[ ${1:-} != k ]]; then
  if [[ -z ${RUST_TREE:-} ]]; then
    checkout=$(git -C "$JA_ROOT" rev-parse --show-toplevel) || {
      echo 'Set RUST_TREE to the pinned Exact3 checkout' >&2
      exit 2
    }
    RUST_TREE="$checkout/../rust"
  fi
  [[ -f "$RUST_TREE/js/admit/Cargo.toml" ]] || { echo 'Missing Exact3 RUST_TREE' >&2; exit 2; }
  export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
  if [[ -z ${RUSTUP_TOOLCHAIN:-} ]] && command -v rustup >/dev/null; then
    toolchain=$(cd "$RUST_TREE" && rustup show active-toolchain)
    export RUSTUP_TOOLCHAIN="${toolchain%% *}"
  fi
fi
cd "$JA_ROOT"
case "${1:-check}" in
  k) exec python3 oracle/limited.py bash oracle/build.sh ;;
  check) exec python3 oracle/evidence.py ;;
  bench) python3 oracle/limited.py python3 oracle/prepare.py; exec python3 oracle/limited.py bash oracle/bench.sh ;;
  *) echo "Usage: check.sh [k|bench]" >&2; exit 2 ;;
esac
