#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export S="${CARGO_TARGET_DIR:?}/../tiles"
mkdir -p "$S"
export TMPDIR="$S" TILES_ABI="$S/abi/tiles.rs" PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
python3 ../../base/refresh.py vendor/base
source oracle/vulkan.sh
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
if [[ ${1:-} == seeds ]]; then shift; exec oracle/seed.sh "$@"; fi
exec python3 -u oracle/check.py "$@"
