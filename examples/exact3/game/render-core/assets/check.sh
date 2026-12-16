#!/usr/bin/env bash
set -euo pipefail
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
exec python3 -B "$(dirname "$0")/oracle/run.py" "$@"
