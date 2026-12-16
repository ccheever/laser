#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
export TMPDIR="${CARGO_TARGET_DIR:?}/derives"
if [[ "${1:-check}" != k && "${1:-check}" != mutate ]]; then : "${RUST_TREE:?set RUST_TREE to the pinned Rust checkout}"; fi
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
export TMPDIR="$(cd "$TMPDIR" && pwd -P)"
python3 -B oracle/check.py "${1:-check}"
