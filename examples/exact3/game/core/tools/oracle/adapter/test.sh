#!/usr/bin/env bash
set -euo pipefail
pin=$(node -p "require(process.env.RUST_TREE+'/package.json').packageManager.split('@')[1]")
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
bun --version
export TOOLS_ABI="$PWD/bridge.rs" RUSTFLAGS="-Lnative=$PWD" RUSTDOCFLAGS="-Lnative=$PWD"
export CARGO_TARGET_DIR="$PWD/adapter-target"
python3 -B "$1/adapter/overlay.py"
work="$PWD"
export RUST_TEST_THREADS=2
cd integration/game
rc=0
for crate in exact-game-core exact-game-scenario; do
    cargo test --locked --offline -p "$crate" --no-fail-fast >"$work/$crate.log" 2>&1 || rc=1
    grep -E "^(error|test result:|test .* FAILED)" "$work/$crate.log" || true
done
exit "$rc"
