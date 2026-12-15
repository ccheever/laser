#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then CARGO_TARGET_DIR=$(mktemp -d); fi
export CARGO_TARGET_DIR CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="${CARGO_TARGET_DIR:?}/wgpu-check"
if [[ ${1:-} == bench ]]; then export TMPDIR="${CARGO_TARGET_DIR}/wgpu-bench"; fi
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if [[ $# == 0 ]]; then
  python3 oracle/snapshots.py
  ./oracle/mutate.sh
  export WG_SAMPLE_DIR="$CARGO_TARGET_DIR/wgpu-mutations"
fi
exec python3 oracle/check.py "$@"
