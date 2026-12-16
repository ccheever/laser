#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
exec python3 -u oracle/audit.py "$@"
