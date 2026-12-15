#!/usr/bin/env bash
# Lower overlapping copies to Wasm memory.copy with no libc dependency.
set -eu
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
exec "${LA_WASM_CLANG:-clang}" -mbulk-memory "$@"
