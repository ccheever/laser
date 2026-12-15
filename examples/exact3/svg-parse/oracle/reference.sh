#!/usr/bin/env bash
source "$(dirname "$0")/env.sh"
build_reference
if [[ ${1:-} == arcs ]]; then
    compile_driver arcs
    "$D/arcs"
    exit
fi
compile_driver vectors
if [[ ${1:-} == replay-arcs ]]; then
    ./join.sh >"$D/arc_replay.lsrk"
    cat oracle/replay.lsrk >>"$D/arc_replay.lsrk"
    "$D/vectors" --audit-arcs >>"$D/arc_replay.lsrk"
    "$LASER" test "$D/arc_replay.lsrk" --target=native64
    exit
fi
schema=$(rust_schema)
"$D/vectors" "$schema" >"$D/vectors.lsrk"
