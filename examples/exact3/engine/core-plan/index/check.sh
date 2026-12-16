#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
export CARGO_PROFILE_RELEASE_LTO=false
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
exec python3 -B index/oracle/run.py "$@"
