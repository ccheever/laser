#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} ]]; then
    target=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    if [[ -n $target ]]; then export CARGO_TARGET_DIR="$target"; fi
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
# The carrier embeds CARGO_MANIFEST_DIR. Reusing a dependency built in
# the stock checkout can point a linked build at two exact-canvas paths.
if [[ $# == 0 ]]; then
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:?}/linked-${WORLD_WORK:-world}"
fi
export TMPDIR="${CARGO_TARGET_DIR:?}/${WORLD_WORK:-world}"
if [[ -n ${KMUTATE_ROOT:-} ]]; then export TMPDIR="$CARGO_TARGET_DIR/mutant-world"; ulimit -t 40; fi
mkdir -p "$TMPDIR"
if [[ $(uname) == Darwin ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    location=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || location=
    rel=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || rel=
    if [[ -n $rel && -d "${location%/}/$rel" ]]; then
        export AT_SDKROOT="${location%/}/$rel"
    fi
fi
if [[ ${1:-} == pipeline ]]; then
    python3 -B oracle/check.py harvest
    exec python3 -B oracle/controls/pipeline.py
fi
if [[ ${1:-} == controls ]]; then
    export CARGO_TARGET_DIR="$TMPDIR/stock-target"
    exec python3 -B oracle/controls/stock.py
fi
if [[ ${1:-} == sweep ]]; then
    files=()
    while read -r file; do [[ "$file" == vendor/* ]] || files+=("${file%.lsrk}"); done <order
    exec ./oracle/sweep.sh "${files[@]}"
fi
exec python3 -B oracle/check.py "$@"
