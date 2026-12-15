#!/usr/bin/env bash
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
if [[ ${CARGO_PKG_NAME:-} == exact-core-cost ]]; then
    exec "$@" "-Lnative=$CC_WORK" -Cstrip=debuginfo
fi
exec "$@"
