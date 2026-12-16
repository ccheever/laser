#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false PYTHONOPTIMIZE=0
case ${1:-} in
  ""|bench|replay) [[ $# -le 1 ]] || exit 2 ;;
  probe|probe-wasm) [[ $# == 2 ]] || exit 2 ;;
  *) echo "usage: ./check.sh [bench|replay]" >&2; exit 2 ;;
esac
if [[ ${1:-} == bench ]]; then exec python3 -B oracle/bench.py; fi
exec python3 -B oracle/check.py "$@"
