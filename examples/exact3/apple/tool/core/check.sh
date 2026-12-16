#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
target=${CARGO_TARGET_DIR:-}
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export CARGO_TARGET_DIR="${target:-${CARGO_TARGET_DIR:?}}"
export CORE_WORK="$CARGO_TARGET_DIR/core"
export TMPDIR="$CORE_WORK/tmp"
mkdir -p "$TMPDIR"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ $(uname) = Darwin && -z ${AT_SDKROOT:-} ]]; then
  sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
  location=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || location=
  path26=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || path26=
  if [[ -n $path26 && -d "${location%/}/$path26" ]]; then export AT_SDKROOT="${location%/}/$path26"; fi
fi
exec python3 -B oracle/check.py "$@"
