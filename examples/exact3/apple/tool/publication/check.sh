#!/usr/bin/env bash
set -eo pipefail
target=${CARGO_TARGET_DIR:-}
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="${target:-${CARGO_TARGET_DIR:?}}"
export TMPDIR="$CARGO_TARGET_DIR/publication"
mkdir -p "$TMPDIR"
export CARGO_NET_OFFLINE=true
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ $(uname) = Darwin && -z ${AT_SDKROOT:-} ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    location=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || location=
    rel=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || rel=
    if [[ -n $rel && -d "${location%/}/$rel" ]]; then export AT_SDKROOT="${location%/}/$rel"; fi
fi
if [[ ${1:-} == extra ]]; then shift; exec python3 -B oracle/extra.py "$@"; fi
if [[ ${1:-} == sweep ]]; then exec python3 -B oracle/mutate.py "$@"; fi
exec python3 -B oracle/check.py "$@"
