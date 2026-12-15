#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z "${CARGO_TARGET_DIR:-}" || -z "${LASER_CACHE_DIR:-}" ]]; then
    scratch=$(mktemp -d)
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$scratch/target}"
    export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$scratch/cache}"
fi
if [[ "${1:-}" != build && "${1:-}" != replay && -z "${RUST_TREE:-}" ]]; then
    if [[ -f ../../../../../rust/auth/oauth/Cargo.toml ]]; then
        export RUST_TREE=../../../../../rust
    else
        export RUST_TREE="${EXACT3_BASE:?provide RUST_TREE or EXACT3_BASE}"
    fi
fi
python3 -B oracle/run.py "$@"
