#!/usr/bin/env bash
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
if [[ ${1:-} == sweep ]]; then exec python3 -B oracle/sweep.py "${@:2}"; fi
exec python3 -B oracle/check.py "$@"
