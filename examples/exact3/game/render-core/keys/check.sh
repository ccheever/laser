#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B oracle/audit.py "$@"
