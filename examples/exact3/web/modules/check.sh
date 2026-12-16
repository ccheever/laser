#!/usr/bin/env bash
# Tools and trees come from the environment: LASER, K_PIN, EXACT3_PIN,
# CARGO_TARGET_DIR and LASER_CACHE_DIR, and the pinned Rust tree from
# RUST_TREE or else EXACT3_BASE. Nothing here names a checkout.
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="$CARGO_TARGET_DIR/web_modules"
case "${1:-}" in
    bench|message-bench) export TMPDIR="$TMPDIR/run-$1" ;;
esac
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
exec python3 -B oracle/check.py "$@"
