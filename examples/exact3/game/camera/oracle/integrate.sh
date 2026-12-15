#!/usr/bin/env bash
set -euo pipefail
export CAM_LIB="$1"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
python3 oracle/overlay.py "$CAM_LIB"
cd "$CAM_LIB/overlay/game"
for package in camera session; do
    cargo test --offline --locked --no-fail-fast -p "exact-game-$package" 2>&1 | tee "$CAM_LIB/$package.log"
done
