#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
