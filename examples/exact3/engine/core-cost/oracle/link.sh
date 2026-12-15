#!/usr/bin/env bash
if [[ ${CARGO_PKG_NAME:-} == exact-core-cost ]]; then
    exec "$@" "-Lnative=$CC_WORK" -Cstrip=debuginfo
fi
exec "$@"
