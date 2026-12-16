#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export AT_WORK="${ACCESS_WORK:-${CARGO_TARGET_DIR:?}/at_access}"
source ../oracle/environment.sh
if [[ ${1:-} == graph ]]; then exec python3 -B -u oracle/all_groups.py; fi
if [[ ${1:-} == faults ]]; then exec python3 -B -u oracle/owner_faults.py; fi
exec python3 -B -u oracle/check.py "$@"
