#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} ]]; then
    # The lead may already have allocated a per-group Cargo target.
    target=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="$LANE_ROOT/scratch"
fi
export CAP="${CARGO_TARGET_DIR:?}/capture"
mkdir -p "$CAP"
# Cargo dependencies can embed their build-time CARGO_MANIFEST_DIR.
# Never share them with another copy of the Exact3 workspace.
export CARGO_TARGET_DIR="$CAP/cargo"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
exec python3 -B oracle/check.py "$@"
