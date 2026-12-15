#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
else
    : "${EXACT3_BASE:?Source the port environment first}"
    LANE_ROOT=$(mktemp -d "${TMPDIR:-/tmp}/store-web.XXXXXXXX")
    export LANE_ROOT
    mkdir "$LANE_ROOT/scratch"
    ln -s "$EXACT3_BASE" "$LANE_ROOT/rust"
    export LASER_CACHE_DIR="$LANE_ROOT/scratch/laser-cache"
    export CARGO_TARGET_DIR="$LANE_ROOT/scratch/target"
    export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
    printf 'Check workspace %s\n' "$LANE_ROOT"
fi
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
if [[ ${1:-} == shared ]]; then
    shift
    exec python3 -B oracle/shared.py "$@"
fi
if [[ ${1:-} == groups ]]; then
    shift
    if [[ $# == 0 ]]; then set -- A B C D E F G H I J K; fi
    exec python3 -B oracle/group.py "$@"
fi
if [[ $# == 0 ]]; then python3 -B oracle/shared.py; fi
python3 -B oracle/run.py "$@"
if [[ $# == 0 ]]; then
    python3 -B oracle/extended.py
    python3 -B oracle/group.py A B C D E F G H I J K
fi
