#!/bin/bash
set -euo pipefail
export CARGO_TARGET_DIR="$TMPDIR/harvest-target" CARGO_PROFILE_DEV_DEBUG=0
cd "$TMPDIR/harvest/game"
cat "$E/oracle/private.rs" >> core/src/input.rs
cargo test --locked --offline -p exact-game-core --lib private_event_vectors -- --nocapture > "$TMPDIR/private.log" 2>&1 || {
    tail -45 "$TMPDIR/private.log"
    exit 1
}
cd "$TMPDIR"
python3 "$E/oracle/private.py"
