#!/bin/bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
source "${LANE_ROOT:-$(cd ../../../../.. && pwd)}/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
if [[ -d "$TMPDIR/cargo/registry" ]]; then export CARGO_HOME="$TMPDIR/cargo"; fi
export RUST_TEST_THREADS=2
exec python3 oracle/run.py "$@"
