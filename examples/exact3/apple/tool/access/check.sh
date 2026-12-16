#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export AT_WORK="${ACCESS_WORK:-${CARGO_TARGET_DIR:?}/at_access}"
source ../oracle/environment.sh
exec python3 -B -u oracle/check.py "$@"
