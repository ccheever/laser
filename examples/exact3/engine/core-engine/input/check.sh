#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-$(python3 -c "import tempfile; print(tempfile.gettempdir())")}/exact3-build}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/ce-input" RUST_TEST_THREADS=2 LEAN_NUM_THREADS=2
mkdir -p "$TMPDIR"
# LLD cannot read the arm64e.x1 target in the macOS 27 SDK's libSystem.
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    sdk=$(xcrun --sdk macosx --show-sdk-path)
    for candidate in "${sdk%/*}"/MacOSX26{,.5}.sdk; do
        if [[ -d $candidate ]]; then export SDKROOT="$candidate"; break; fi
    done
fi
python3 -B oracle/check.py "$@"
