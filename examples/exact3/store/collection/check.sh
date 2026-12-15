#!/bin/bash
set -eo pipefail
source "${LANE_ROOT:-$(cd "$(dirname "$0")/../../../../.." && pwd)}/lane-env.sh"
set -u
cd "$LANE_ROOT/laser/examples/exact3/store/collection"
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
if [[ -d "$S/cargo/registry" ]]; then export CARGO_HOME="$S/cargo"; fi
mkdir -p "$S/bin" "$S/native"
if command -v llvm-ar >/dev/null; then ln -sf "$(command -v llvm-ar)" "$S/bin/ar"; fi
export PATH="$S/bin:$PATH"
if [[ -d /Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk ]]; then export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk; fi
python3 oracle/check.py "$@"
