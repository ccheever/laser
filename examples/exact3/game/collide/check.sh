#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export S="${PORT_WORK:-$CARGO_TARGET_DIR/exact3}/${PWD##*/}"
mkdir -p "$S"
export TMPDIR="$S/" PYTHONDONTWRITEBYTECODE=1
if [[ "$(uname)" == Darwin && -z "${SDKROOT:-}" ]]; then
    sdk="$(dirname "$(dirname "$(xcrun --show-sdk-path)")")/SDKs/MacOSX26.5.sdk"
    if [[ -d "$sdk" ]]; then export SDKROOT="$sdk"; fi
fi
exec python3 oracle/check.py "$@"
