#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE=${RUST_TREE:-"$LANE_ROOT/rust"}
fi
cd "$(dirname "$0")"
source oracle/sdk.sh
exec python3 -B oracle/check.py "$@"
