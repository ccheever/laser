#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export AT_WORK="${ADMISSION_WORK:-${CARGO_TARGET_DIR:?}/at_admission}"
source ../oracle/environment.sh
export CARGO_NET_OFFLINE=true
exec python3 -B oracle/check.py "$@"
