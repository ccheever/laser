#!/usr/bin/env bash
set -eu
export PYTHONDONTWRITEBYTECODE=1
# Resolve caller-relative paths before changing directory or invoking Cargo.
for name in CARGO_TARGET_DIR LASER_CACHE_DIR RUST_TREE CARGO_HOME; do
    if [[ -n ${!name:-} && ${!name} != /* ]]; then
        export "$name=$PWD/${!name}"
    fi
done
for name in LASER LASER_LEAN_CHECK LASER_WASM_CC WASM_LD BASE_SNAPSHOTS; do
    if [[ ${!name:-} == */* && ${!name} != /* ]]; then
        export "$name=$PWD/${!name}"
    fi
done
cd "$(dirname "$0")"
export TMPDIR="${CARGO_TARGET_DIR:?}/worker-check"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if [[ ${1:-} == replay ]]; then exec python3 oracle/portable.py; fi
exec python3 oracle/check.py "$@"
