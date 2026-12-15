#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/txn" CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=off
mkdir -p "$TMPDIR"
if [[ $(uname -s) == Darwin ]]; then export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld; fi
ulimit -c 0
exec python3 -Bu oracle/check.py "$@"
