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
# A game checkout can have its pinned Bun cached alongside an older PATH
# executable. Use the exact cached binary in place, without installing.
if [[ $# == 0 || ${1:-} == controls || ${1:-} == simulator ]]; then
    pin=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$RUST_TREE/package.json")
    for dir in "$HOME/.bun-$pin/bin" "$HOME/.bun/install/cache/@oven/bun-darwin-aarch64@$pin"@@@*/bin; do
        if [[ -x $dir/bun && $("$dir/bun" --version) == "$pin" ]]; then
            export PATH="$dir:$PATH"
            break
        fi
    done
fi
if [[ ${1:-} == simulator ]]; then
    exec python3 -B oracle/controls/simulator.py "${@:2}"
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
