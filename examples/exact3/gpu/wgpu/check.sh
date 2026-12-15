#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="${CARGO_TARGET_DIR:?}/wgpu-check"
if [[ ${1:-} == bench ]]; then export TMPDIR="${CARGO_TARGET_DIR}/wgpu-bench"; fi
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if [[ $# == 0 ]]; then
  ./oracle/mutate.sh
fi
exec python3 oracle/check.py "$@"
