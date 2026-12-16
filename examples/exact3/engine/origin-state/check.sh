#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
resolve_tool() {
    local tool
    tool=$(command -v "$1")
    (cd "$(dirname "$tool")" && printf '%s/%s\n' "$PWD" "$(basename "$tool")")
}
LASER=$(resolve_tool "$LASER")
LASER_LEAN_CHECK=$(resolve_tool "$LASER_LEAN_CHECK")
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
if [[ ${1:-} != k ]]; then
    : "${RUST_TREE:?}"
    export R
    R=$(cd "$RUST_TREE" && pwd)
fi
cd "$(dirname "$0")"
export S="$CARGO_TARGET_DIR/origin-state-work"
mkdir -p "$S/ref" "$S/bin"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
# Some clang builds look for wasm-ld-MAJOR. Prefer the selected linker.
if ! command -v wasm-ld >/dev/null; then
    host=$(rustc -vV | awk '/^host: / {print $2}')
    export PATH="$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld:$PATH"
fi
if command -v wasm-ld >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$S/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
    export PATH="$S/bin:$PATH"
fi
case ${1:-} in
    launch) exec python3 oracle/launch.py stock ;;
    k) python3 oracle/launch.py k ;;
    "") python3 oracle/launch.py stock ;;
esac
exec python3 oracle/run.py "$@"
