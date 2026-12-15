#!/usr/bin/env bash
set -eu
export PYTHONDONTWRITEBYTECODE=1
# Resolve caller-relative paths before changing directory or invoking Cargo.
for name in CARGO_TARGET_DIR LASER_CACHE_DIR RUST_TREE CARGO_HOME; do
    if [[ -n ${!name:-} && ${!name} != /* ]]; then
        export "$name=$PWD/${!name}"
    fi
done
for name in LASER LASER_LEAN_CHECK LASER_WASM_CC; do
    if [[ ${!name:-} == */* && ${!name} != /* ]]; then
        export "$name=$PWD/${!name}"
    fi
done
cd "$(dirname "$0")"
export TMPDIR="${CARGO_TARGET_DIR:?}/worker-check"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if [[ ${1:-} == replay ]]; then exec python3 oracle/portable.py; fi
if ! command -v wasm-ld >/dev/null && command -v rustc >/dev/null; then
    host=$(rustc -vV | sed -n 's/^host: //p')
    linkers="$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld"
    if [[ -x $linkers/wasm-ld ]]; then export PATH="$linkers:$PATH"; fi
fi
exec python3 oracle/check.py "$@"
