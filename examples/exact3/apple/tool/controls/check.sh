#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export AT_WORK="${CARGO_TARGET_DIR:?}/controls-standalone"
source oracle/environment.sh
export AT_WORK="$(cd "$AT_WORK" && pwd -P)"
export TMPDIR="$AT_WORK" CARGO_TARGET_DIR="$AT_WORK/cargo"
exec python3 -B controls/oracle/controls.py "$@"
