#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/apple-unit-text"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR"
if [ "$(uname)" = Darwin ]; then export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld; fi
case "${1:-}" in
    bench) python3 -B ../oracle/group.py build; exec python3 -B oracle/bench.py ;;
    mutate) python3 -B ../oracle/group.py mutate; python3 -B oracle/build.py; python3 -B oracle/mutate.py; exec python3 -B oracle/audit.py mutate ;;
    build) python3 -B ../oracle/group.py build; exec python3 -B oracle/build.py ;;
esac
python3 -B ../oracle/group.py "$@"
python3 -B oracle/check.py "$@"
exec python3 -B oracle/audit.py
