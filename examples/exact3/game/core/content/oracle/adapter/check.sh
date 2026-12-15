#!/bin/bash
set -euo pipefail
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
export CONTENT_ABI="$PWD/abi/content.rs" RUSTFLAGS="-Lnative=$PWD"
export CARGO_TARGET_DIR="$PWD/adapter-target" CARGO_PROFILE_DEV_DEBUG=0
python3 "$GROUP/oracle/adapter/overlay.py"
cd integrated/game
for package in exact-game-core exact-game-scene; do
    cargo test --offline --locked -p "$package" -- --test-threads=2 > "$TMPDIR/$package.log" 2>&1 || {
        tail -45 "$TMPDIR/$package.log"
        exit 1
    }
    grep '^test result:' "$TMPDIR/$package.log"
done
