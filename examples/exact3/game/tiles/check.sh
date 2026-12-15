#!/bin/bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
set -euo pipefail
cd "$(dirname "$0")"
export S="${CARGO_TARGET_DIR:?}/../tiles"
mkdir -p "$S"
export TMPDIR="$S" TILES_ABI="$S/abi/tiles.rs" PYTHONDONTWRITEBYTECODE=1
source oracle/vulkan.sh
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
if [[ ${1:-} == seeds ]]; then shift; exec oracle/seed.sh "$@"; fi
if [[ $# == 0 ]]; then
    # kmutate exits nonzero for equivalent edits as well. Keep every result.
    oracle/seed.sh || echo "Review the mutation survey in evidence.json" >&2
fi
exec python3 oracle/check.py "$@"
