#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export TMPDIR="$CARGO_TARGET_DIR/hosted"
mkdir -p "$TMPDIR"
source oracle/sdk.sh
if [[ -n ${HOSTED_SDK:-} ]]; then export SDKROOT="$HOSTED_SDK"; fi
if [[ "$1" == --file ]]; then exec "$LASER" test "$2"; fi
exec python3 -B oracle/fast.py "$@"
