#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}/devices"
mkdir -p "$TMPDIR"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} == survey ]]; then exec python3 -B oracle/audit.py "$@"; fi
exec python3 -B oracle/check.py "$@"
