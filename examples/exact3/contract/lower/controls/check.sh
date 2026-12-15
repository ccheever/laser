#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR"
mkdir -p "$TMPDIR"
python3 -B "$(dirname "$0")/oracle/check.py" "$@"
if [[ ${1:-} != "bench" && ${1:-} != "k-only" ]]; then
    python3 -B "$(dirname "$0")/oracle/supplement.py" "$@"
fi
