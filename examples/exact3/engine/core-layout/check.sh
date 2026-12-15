#!/bin/bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
export RUST_TREE=${RUST_TREE:-${LANE_ROOT:?}/rust}
export work="${CARGO_TARGET_DIR:?}/../study"
mkdir -p "$work/bin" "$work/tmp" "$work/abi"
export TMPDIR="$work/tmp"
export PYTHONDONTWRITEBYTECODE=1
if [[ $(uname) == Darwin ]]; then
    ln -sf "$(command -v llvm-ar)" "$work/bin/ar"
    cp oracle/clang "$work/bin/clang"
    export PATH="$work/bin:$PATH"
fi
python3 oracle/check.py "$@"
if [[ $# -eq 0 ]]; then
    python3 oracle/sweep.py
    python3 oracle/adapter_check.py
fi
