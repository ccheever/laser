#!/usr/bin/env bash
if [[ ${CARGO_PKG_NAME:-} == exact-core-cost ]]; then
    # rustc follows debug assertions unless overflow checks are explicit.
    flags=('--check-cfg=cfg(cc_checked,cc_wrapping)')
    for opt in "$@"; do
        case "${opt#-C}" in
            overflow-checks=y|overflow-checks=yes|overflow-checks=on|overflow-checks=true)
                mode=cc_checked ;;
            overflow-checks=n|overflow-checks=no|overflow-checks=off|overflow-checks=false)
                mode=cc_wrapping ;;
        esac
    done
    if [[ -n ${mode:-} ]]; then flags+=(--cfg "$mode"); fi
    exec "$@" "${flags[@]}" "-Lnative=$CC_WORK" -Cstrip=debuginfo
fi
exec "$@"
