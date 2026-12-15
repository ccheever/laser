#!/usr/bin/env bash
source "$(dirname "$0")/env.sh"
build_reference
if [[ ${1:-} == arcs ]]; then
    compile_driver arcs
    "$D/arcs"
    exit
fi
compile_driver vectors
schema=$(rust_schema)
"$D/vectors" "$schema" >"$D/vectors.lsrk"
