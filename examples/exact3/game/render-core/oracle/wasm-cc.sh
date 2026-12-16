#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
# Clang 18 may otherwise lower a row copy to a freestanding libc call.
exec "${RENDER_WASM_CLANG:-clang}" -mbulk-memory "$@"
