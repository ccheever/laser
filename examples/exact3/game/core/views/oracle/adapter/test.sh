#!/bin/bash
set -euo pipefail
python3 "$VIEWS/oracle/adapter/overlay.py"
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
bun --version > "$TMPDIR/bun-version"
export VIEWS_ABI="$TMPDIR/abi/views.rs" RUSTFLAGS="-Lnative=$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR/integrated-target" CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2
cd "$TMPDIR/integrated/game"
for package in exact-game-core exact-game-camera; do
    cargo test --offline --locked -p "$package" > "$TMPDIR/$package.log" 2>&1 || {
        tail -65 "$TMPDIR/$package.log"
        exit 1
    }
    grep '^test result:' "$TMPDIR/$package.log"
done
