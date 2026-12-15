#!/bin/bash
set -eo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
elif [[ -f ../../../../../lane-env.sh ]]; then
    source ../../../../../lane-env.sh
fi
set -u
if [[ -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
else
    export RUST_TREE="${RUST_TREE:-$EXACT3_BASE}"
    if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
        build=$(mktemp -d)
        export CARGO_TARGET_DIR="$build/target" LASER_CACHE_DIR="${LASER_CACHE_DIR:-$build/cache}"
    fi
fi
export S="${COL_SCRATCH:-$(dirname "$CARGO_TARGET_DIR")}"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
if [[ -d "$S/cargo/registry" ]]; then export CARGO_HOME="$S/cargo"; fi
mkdir -p "$S/bin" "$S/native"
if command -v llvm-ar >/dev/null; then ln -sf "$(command -v llvm-ar)" "$S/bin/ar"; fi
export PATH="$S/bin:$PATH"
if [[ -d /Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk ]]; then export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk; fi
if [[ "${1:-}" == audit ]]; then shift; exec python3 oracle/audit.py "$@"; fi
if [[ "${1:-}" == extended ]]; then
    python3 oracle/check.py
    exec python3 oracle/extended.py
fi
python3 oracle/check.py "$@"
