#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export SEEDS_TEMP_ROOT="${TMPDIR:-$CARGO_TARGET_DIR}"
export TMPDIR="$CARGO_TARGET_DIR/${SEEDS_WORK_NAME:-at_seeds}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
