#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?Set LASER to the pinned compiler}" "${K_PIN:?Set K_PIN to the compiler revision}"
cd "$(dirname "${BASH_SOURCE[0]}")"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
fi
export CARGO_TARGET_DIR
export TMPDIR="$CARGO_TARGET_DIR/rows-check"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/laser-cache}"
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} != k-only && ${1:-} != sweep ]]; then
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Set RUST_TREE to an Exact3 checkout at the pin}}"
fi
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
