#!/bin/bash
set -euo pipefail
out=$1
export SAVES_ABI="$out/abi/saves.rs" CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export CARGO_ENCODED_RUSTFLAGS="-L$out" CARGO_ENCODED_RUSTDOCFLAGS="-L$out"
python3 "$(dirname "$0")/overlay.py" "$out"
cd "$out/integrated/game"
for package in exact-game-core exact-game-save-check; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -65 "$out/$package.log"
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
