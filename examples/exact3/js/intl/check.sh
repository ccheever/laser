#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
# Resolve relative inputs before changing directory or starting Cargo.
absolute_input() {
    case "$1" in
        /*) printf '%s\n' "$1" ;;
        *) printf '%s/%s\n' "$PWD" "$1" ;;
    esac
}
if [[ ${1:-} != k ]]; then
    : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
    export RUST_TREE="$(absolute_input "$RUST_TREE")"
fi
export CARGO_TARGET_DIR="$(absolute_input "$CARGO_TARGET_DIR")"
export LASER_CACHE_DIR="$(absolute_input "$LASER_CACHE_DIR")"
case "$LASER" in */*) export LASER="$(absolute_input "$LASER")" ;; esac
case "$LASER_LEAN_CHECK" in */*) export LASER_LEAN_CHECK="$(absolute_input "$LASER_LEAN_CHECK")" ;; esac
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/intl-check/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null; then
    mkdir -p "$TMPDIR/bin"
    linker=$(command -v wasm-ld || true)
    if [[ -z "$linker" ]]; then
        linker="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/rust-lld"
        ln -sf "$linker" "$TMPDIR/bin/wasm-ld"
    fi
    ln -sf "$linker" "$TMPDIR/bin/wasm-ld-$major"
    export PATH="$TMPDIR/bin:$PATH"
fi
exec python3 -B oracle/run.py "$@"
