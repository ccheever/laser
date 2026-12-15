#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ee-cargo}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$(dirname "${CARGO_TARGET_DIR:?}")" PYTHONDONTWRITEBYTECODE=1
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | awk '/^host:/ {print $2}')/bin/gcc-ld:$PATH"
mkdir -p "$CARGO_TARGET_DIR/ee/bin"
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$CARGO_TARGET_DIR/ee/bin/wasm-ld-$major"
    export PATH="$CARGO_TARGET_DIR/ee/bin:$PATH"
fi
python3 oracle/run.py "$@"
if [[ "${1:-}" != bench ]]; then
    exec python3 oracle/integration.py
fi
