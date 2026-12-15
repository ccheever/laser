#!/usr/bin/env bash
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
export CP_BASE_DIR="${CP_BASE_DIR:-$(cd ../../base && pwd)}"
python3 -B "$CP_BASE_DIR/refresh.py" vendor/base
exec python3 -B oracle/combined.py "$@"
