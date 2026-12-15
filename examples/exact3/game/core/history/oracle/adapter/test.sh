#!/usr/bin/env bash
set -euo pipefail
out=$1
export HISTORY_ABI="$out/abi/history.rs" CARGO_TARGET_DIR="$out/adapter-target" CARGO_PROFILE_DEV_DEBUG=0
export RUSTFLAGS="-Lnative=$out" RUSTDOCFLAGS="-Lnative=$out"
python3 "$(dirname "$0")/overlay.py" "$out"
cd "$out/integrated/game"
for package in exact-game-core exact-game-drift; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -65 "$out/$package.log"
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
