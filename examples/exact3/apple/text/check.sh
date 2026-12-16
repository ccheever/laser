#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/apple-unit-text"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR"
if [ "$(uname)" = Darwin ]; then export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld; fi
case "${1:-}" in
    bench) python3 -B ../oracle/group.py build; exec python3 -B oracle/bench.py ;;
    mutate) shift; python3 -B oracle/resample.py "$@"; exec python3 -B oracle/audit.py mutate ;;
    build) python3 -B ../oracle/group.py build; exec python3 -B oracle/build.py ;;
esac
if [ "${1:-}" != refresh ]; then python3 -B oracle/audit.py preflight; fi
python3 -B ../oracle/group.py "$@"
python3 -B oracle/check.py "$@"
exec python3 -B oracle/audit.py
