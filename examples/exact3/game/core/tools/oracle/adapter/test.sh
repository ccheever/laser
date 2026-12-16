#!/usr/bin/env bash
set -euo pipefail
pin=$(node -p "require(process.env.RUST_TREE+'/package.json').packageManager.split('@')[1]")
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
bun --version
export TOOLS_ABI="$PWD/abi/tools.rs" RUSTFLAGS="-Lnative=$PWD" RUSTDOCFLAGS="-Lnative=$PWD"
export CARGO_TARGET_DIR="$PWD/adapter-target"
python3 -B "$1/adapter/overlay.py"
cd integration/game
cargo test --locked --offline -p exact-game-core -p exact-game-replay --no-fail-fast
