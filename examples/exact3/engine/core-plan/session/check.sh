#!/usr/bin/env bash
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
if [[ ${1-} == bench ]]; then exec python3 -B oracle/bench.py; fi
exec python3 -B oracle/check.py "$@"
