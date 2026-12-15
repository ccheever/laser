#!/usr/bin/env bash
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
exec python3 -B ../media/oracle/run.py "$@"
