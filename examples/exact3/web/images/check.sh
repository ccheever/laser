#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR/web_images" "$LASER_CACHE_DIR"
export TMPDIR="$(cd "$CARGO_TARGET_DIR/web_images" && pwd -P)"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true RUST_TEST_THREADS=2
if [[ ${1:-} == mutations ]]; then shift; . oracle/audit.sh "$@"; exit; fi
python3 -B oracle/check.py "$@"
