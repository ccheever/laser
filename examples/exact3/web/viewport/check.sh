#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/viewport"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true RUST_TEST_THREADS=2
# Some ld64.lld versions reject the new arm64e.x1 targets in SDK 27.
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
  sdk=$(pkgutil --files com.apple.pkg.CLTools_SDK_macOS_LMOS 2>/dev/null |
    awk '/SDKs\/MacOSX26[.]5[.]sdk$/ { print; exit }' || true)
  if [[ -n $sdk && -d /$sdk ]]; then export SDKROOT="/$sdk"; fi
fi
if [[ ${1:-} == release ]]; then exec python3 -B oracle/release.py; fi
if [[ ${1:-} == compare ]]; then exec python3 -B oracle/compare.py; fi
if [[ ${1:-} == audit ]]; then
  shift
  if [[ $# -gt 0 ]]; then exec python3 -B oracle/audit.py "$@"; fi
  set -- mutations
fi
if [[ ${1:-} == recheck ]]; then exec python3 -B oracle/recheck.py; fi
if [[ ${1:-} == stock-failures ]]; then exec python3 -B oracle/stock_failures.py; fi
exec python3 -B oracle/check.py "$@"
