#!/usr/bin/env bash
# Rebuild and recheck this port. Needs ~/k-port/env.sh (LASER, K_PIN, ...),
# RUST_TREE (the Rust tree at EXACT3_PIN) and CARGO_TARGET_DIR.
#   check.sh            every stage of oracle/check.py
#   check.sh kmutate    the kmutate sample of every implementation file
#   check.sh all        both
#   check.sh bench      paired timing only
set -eu
cd "$(dirname "$0")"
: "${RUST_TREE:?Set RUST_TREE to the Rust tree}"
: "${CARGO_TARGET_DIR:?Set CARGO_TARGET_DIR}"
# exact-session-verify binds Unix sockets under TMPDIR, whose paths must
# stay under SUN_LEN (108 bytes): keep it short, beside the target dir.
export TMPDIR="${PORT_TMPDIR:-$(dirname "$CARGO_TARGET_DIR")/tmp}"
export CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR"
case "${1:-}" in
    kmutate) shift; exec python3 -B oracle/kmcheck.py "$@" ;;
    all) python3 -B oracle/kmcheck.py; shift ;;
esac
exec python3 -B oracle/check.py "$@"
