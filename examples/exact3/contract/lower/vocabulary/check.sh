#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE="$(cd "$RUST_TREE" && pwd)"; fi
export CARGO_TARGET_DIR="$(mkdir -p "${CARGO_TARGET_DIR:?}" && cd "$CARGO_TARGET_DIR" && pwd)"
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} == sweep ]]; then
    shift
    exec python3 -B oracle/sweep.py "$@"
fi
exec python3 -B oracle/check.py "$@"
