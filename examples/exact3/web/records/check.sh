#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/records-check"
mkdir -p "$TMPDIR"
export TMPDIR="$(cd "$TMPDIR" && pwd -P)"
export CARGO_NET_OFFLINE=true
exec python3 oracle/run.py "$@"
