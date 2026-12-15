#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export K_PIN="${K_PIN:-${LASER_PIN:?}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(python3 -c 'import tempfile; print(tempfile.mkdtemp(prefix="apple-stamp-"))')}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/ast_tmp"
mkdir -p "$TMPDIR"
export PATH="$TMPDIR:$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
if command -v wasm-ld >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
fi
if [[ ${1:-} == dependent ]]; then ./check.sh build; exec python3 oracle/integration.py --lib; fi
if [[ ${1:-} == control ]]; then exec python3 oracle/control.py; fi
if [[ ${1:-} == seeds ]]; then exec python3 oracle/seeds.py; fi
if [[ ${1:-} == fault ]]; then exec python3 oracle/fault.py; fi
exec python3 oracle/driver.py "$@"
