#!/usr/bin/env bash
source "$(dirname "$0")/env.sh"
python3 oracle/adapter/overlay.py
cd "$D/integration"
export CARGO_TARGET_DIR="$D/integration-target"
cargo test --locked --offline --release --no-fail-fast -p exact-svg-parse -p exact-kernel-style
