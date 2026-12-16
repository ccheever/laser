#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source ./environment.sh
export TMPDIR="$(cd "$CARGO_TARGET_DIR"/.. && pwd)"
export CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
exec python3 -B oracle/run.py "$@"
