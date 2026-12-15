#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z "${CARGO_TARGET_DIR:-}" || -z "${LASER_CACHE_DIR:-}" ]]; then
    work=$(mktemp -d "${TMPDIR:-/tmp}/oauth.XXXXXXXX")
    trap 'rm -rf "$work"' EXIT
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$work/target}"
    export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$work/cache}"
fi
if [[ -z "${RUST_TREE:-}" ]]; then
    sibling="$(git rev-parse --show-toplevel)/../rust"
    if [[ -f "$sibling/auth/oauth/Cargo.toml" ]]; then
        export RUST_TREE="$sibling"
    else
        export RUST_TREE="${EXACT3_BASE:-}"
    fi
fi
python3 -B oracle/run.py "$@"
