#!/usr/bin/env bash
set -euo pipefail
source /home/ccheever/k-port/lanes/game-input/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/input"
source oracle/env.sh
python3 oracle/adapter/prepare.py
cd "$W/overlay/game"
export CARGO_TARGET_DIR="$W/adapter-target" RUSTFLAGS="-L native=$W"
cargo test --offline --locked -p exact-game-input > "$W/adapter.log"
grep 'test result:' "$W/adapter.log"
cargo test --offline --locked -p exact-game-arena-shooter > "$W/dependent.log"
grep 'test result:' "$W/dependent.log"
