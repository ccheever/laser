#!/usr/bin/env bash
set -eu
export CC_WORK="$CARGO_TARGET_DIR/cc-audit"
w=$CC_WORK
python3 oracle/work.py adapter
python3 oracle/adapter/stage.py
export RUSTC_WRAPPER="$PWD/oracle/link.sh"
cd "$w/adapter"
cargo test --offline --locked --no-fail-fast -p exact-core-cost "$@" -- --test-threads=1
