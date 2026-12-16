#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")"
group=${PWD##*/}
cd ..
if [[ "${1:-}" == --joined ]]; then
    python3 -B base/oracle/tools_cases.py "$2"
    exec python3 -B oracle/section.py "$group" "$2"
fi
# The public entry always regenerates Rust inputs and exercises the complete
# K and dependent workspace. One combined run serves every group.
exec ./check.sh
