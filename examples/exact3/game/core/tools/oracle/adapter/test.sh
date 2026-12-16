#!/usr/bin/env bash
set -euo pipefail
export TOOLS_ABI="$PWD/abi/tools.rs" RUSTFLAGS="-Lnative=$PWD" RUSTDOCFLAGS="-Lnative=$PWD"
export CARGO_TARGET_DIR="$PWD/adapter-target"
python3 -B "$1/adapter/overlay.py"
cd integration/game
cargo test --locked --offline -p exact-game-core -p exact-game-replay --no-fail-fast
