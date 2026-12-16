#!/usr/bin/env bash
set -euo pipefail
# Resolve caller-relative paths before entering the source directory.
for key in LASER LASER_LEAN_CHECK LASER_CACHE_DIR CARGO_TARGET_DIR RUST_TREE; do
    value=${!key:-}
    case "$value" in
        ""|/*) continue ;;
        *) if [[ "$key" == LASER || "$key" == LASER_LEAN_CHECK ]]; then
               [[ "$value" == */* ]] || continue
           fi
           export "$key=$PWD/$value" ;;
    esac
done
cd "$(dirname "$0")"
export TMPDIR="${CARGO_TARGET_DIR:?}/apple-fields"
mkdir -p "$TMPDIR"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B oracle/check.py "$@"
