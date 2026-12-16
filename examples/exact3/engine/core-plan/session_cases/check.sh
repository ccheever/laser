#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false PYTHONOPTIMIZE=0
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
case ${1:-} in
  ""|bench|replay) ;;
  *) echo "usage: ./check.sh [bench|replay]" >&2; exit 2 ;;
esac
if [[ ${1:-} == bench ]]; then exec python3 -B oracle/bench.py; fi
exec python3 -B oracle/check.py "$@"
