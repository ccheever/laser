#!/bin/bash
set -eo pipefail
if [[ -n ${K_SHELL_ENV:-} ]]; then source "$K_SHELL_ENV"; fi
set -u
cd "$(dirname "$0")"
export work="${CARGO_TARGET_DIR:?}/../study"
mkdir -p "$work/bin" "$work/tmp" "$work/abi"
export TMPDIR="$work/tmp"
export PYTHONDONTWRITEBYTECODE=1
if [[ $(uname) == Darwin ]]; then
    export HOST_CLANG="$(command -v clang)"
    ln -sf "$(command -v llvm-ar)" "$work/bin/ar"
    cp oracle/clang "$work/bin/clang"
    export PATH="$work/bin:$PATH"
fi
if [[ ${1:-} == sweep ]]; then
    exec python3 oracle/sweep.py
fi
if [[ ${1:-} != k-only ]]; then
    export RUST_TREE=${RUST_TREE:?set RUST_TREE to the Exact3 checkout}
fi
if [[ ${1:-} == paired ]]; then
    exec python3 oracle/paired.py
fi
python3 oracle/check.py "$@"
