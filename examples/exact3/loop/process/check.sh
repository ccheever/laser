#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export K_PIN="${K_PIN:-${LASER_PIN:-}}"
# Apple SDK 27 uses TAPI stubs that LLD 21 cannot read. Keep the system linker.
if [[ $(uname -s) == Darwin ]]; then export CCC_OVERRIDE_OPTIONS="#x-fuse-ld=lld"; fi
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/lo_process/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
