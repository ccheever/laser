#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B oracle/check.py "$@"
