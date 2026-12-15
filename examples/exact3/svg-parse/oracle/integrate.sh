#!/usr/bin/env bash
source "$(dirname "$0")/env.sh"
compile_driver adapter_check -lstatic=svg
# Preserve the nonzero differential result for evidence.py after the Cargo tests.
status=0
"$D/adapter_check" || status=$?
printf '%s\n' "$status" >"$D/adapter-check.status"
python3 oracle/adapter/overlay.py
cd "$D/integration"
export CARGO_TARGET_DIR="$D/integration-target"
cargo test --locked --offline --release --no-fail-fast -p exact-svg-parse -p exact-kernel-style
