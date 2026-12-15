#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
export GC_ABI="$out/combined/joined.rs" CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export RUSTFLAGS="-Lnative=$out"
python3 "$GC_ROOT/oracle/adapter/overlay.py" "$out" --joined
cd "$out/integrated/game"
for package in exact-game-core exact-game-drift; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -45 "$out/$package.log"
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
