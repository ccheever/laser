#!/usr/bin/env bash
set -euo pipefail
case ${1:-check} in
    build) ;;
    check|test|bench) : "${RUST_TREE:?Set RUST_TREE to the pinned checkout for comparison}" ;;
    *) echo "usage: ./check.sh [build|check|test|bench]" >&2; exit 2 ;;
esac
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
for name in CARGO_TARGET_DIR LASER_CACHE_DIR RUST_TREE EXACT3_BASE_SNAPSHOTS; do
    if [[ -n ${!name:-} ]]; then export "$name=$(cd "${!name}" && pwd -P)"; fi
done
for name in LASER LASER_LEAN_CHECK; do
    case ${!name} in /*) ;; */*) export "$name=$PWD/${!name}" ;; esac
done
cd "$(dirname "$0")"
export S="$CARGO_TARGET_DIR/vulkan_readings"
mkdir -p "$S"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1 PYTHONOPTIMIZE=0 CARGO_PROFILE_RELEASE_LTO=false
if [[ $(uname -s) == Darwin ]]; then
    # Use the platform linker for the installed SDK's text stubs.
    mkdir -p "$S/bin"
    ln -sf "$(xcrun --find ld)" "$S/bin/ld64.lld"
    export PATH="$S/bin:$PATH"
fi
if [[ ${1:-} == build ]]; then exec python3 oracle/join.py; fi
if [[ ${1:-} == bench ]]; then exec python3 oracle/bench.py; fi
exec python3 oracle/check.py "$@"
