#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${1:-} != build && ${KS_JOINED_CHECK:-} != 1 ]]; then
    : "${RUST_TREE:?point RUST_TREE at the pinned Rust checkout}" "${EXACT3_PIN:?}" "${RUSTUP_TOOLCHAIN:?}"
fi
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${LASER:?}"
export TMPDIR="$CARGO_TARGET_DIR/ks-storage-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
unset KS_GROUP
export KS_FAULT_JOBS="${KS_FAULT_JOBS:-2}"
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B storage/oracle/focused.py --joined
fi
if [[ $# -ne 0 ]]; then
    exec python3 -B storage/oracle/join.py "$@"
fi
python3 -B storage/oracle/foundations.py
python3 -B storage/oracle/join.py
python3 -B storage/oracle/focused.py
python3 -B storage/oracle/collect.py
