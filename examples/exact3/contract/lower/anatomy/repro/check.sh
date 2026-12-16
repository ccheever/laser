#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
src=$(cd "$(dirname "$0")" && pwd -P)
cd "$CARGO_TARGET_DIR/anatomy"
cat anatomy.lsrk "$src"/*.lsrk > producer_probes.lsrk
"$LASER" test producer_probes.lsrk --native-timeout-ms 3600000 --json
