#!/usr/bin/env bash
set -euo pipefail
if [[ -z "${CARGO_TARGET_DIR:-}" || -z "${LASER_CACHE_DIR:-}" ]]; then
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$scratch/target}"
    export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$scratch/cache}"
fi
source "$(dirname "$0")/oracle/run.sh"
