#!/usr/bin/env bash
set -euo pipefail
export POSE_TRACE="$PWD/trace" CARGO_TARGET_DIR="$PWD/reference-target"
python3 "$POSE/oracle/harvest.py"
cd reference/game
cargo test --locked --offline -p exact-game-core --lib --test suite -- old_step:: hier::compose:: fallback_contract:: pose_edge_vectors > "$TMPDIR/harvest.log" 2>&1 || { tail -50 "$TMPDIR/harvest.log"; exit 1; }
grep '^test result:' "$TMPDIR/harvest.log"
if cargo test --offline --locked -p exact-game-core --test suite -- --ignored fallback_contract::finding_ > "$TMPDIR/reference-findings.log" 2>&1; then
    echo 'Unexpectedly passed both ignored upstream findings' >&2
    exit 1
fi
grep '^test result: FAILED. 1 passed; 1 failed' "$TMPDIR/reference-findings.log"
