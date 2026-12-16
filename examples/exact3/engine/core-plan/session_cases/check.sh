#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} == bench ]]; then exec python3 -B oracle/bench.py; fi
exec python3 -B oracle/check.py "$@"
