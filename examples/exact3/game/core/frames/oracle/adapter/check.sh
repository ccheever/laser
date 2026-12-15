#!/usr/bin/env bash
set -euo pipefail
out=$PWD
script=$(cd "$(dirname "$0")" && pwd)
python3 -B "$script/audit.py"
export FRAME_CALLS="$out/calls"
mkdir "$FRAME_CALLS"
export FRAME_ABI="$out/observed.rs" CARGO_ENCODED_RUSTFLAGS="-Lnative=$out"
export CARGO_TARGET_DIR="$out/adapter-target" CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2
python3 -B "$script/overlay.py"
cd integrated/game
# The core registration test includes render-core's Bun version check.
# Prefer the versioned installation documented by the reference game.
version=$(python3 -c 'import json; print(json.load(open("../package.json"))["packageManager"].split("@")[1])')
if [[ -n ${HOME:-} && -x "$HOME/.bun-$version/bin/bun" ]]; then
    export PATH="$HOME/.bun-$version/bin:$PATH"
fi
for pkg in core drift; do
    cargo test --offline --locked -p "exact-game-$pkg" > "$out/$pkg.log" 2>&1 || {
        tail -60 "$out/$pkg.log"
        exit 1
    }
    grep '^test result:' "$out/$pkg.log"
done
