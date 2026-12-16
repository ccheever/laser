#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    target=$(mktemp -d)
    export CARGO_TARGET_DIR="$target/target"
fi
case "${1:-check}" in
    receipts) exec python3 -B oracle/receipts.py ;;
    check|strict)
        python3 -u oracle/check.py "$@"
        exec python3 -B oracle/receipts.py ;;
    *) exec python3 -u oracle/check.py "$@" ;;
esac
