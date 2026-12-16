#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export AT_WORK="${AT_WORK:-${CARGO_TARGET_DIR:?}/navigation}"
source ../oracle/environment.sh
if [[ ${1:-} == integrate || ${1:-} == libraries ]]; then exec python3 -B oracle/linked_navigation.py "$1"; fi
if [[ ${1:-} == bench ]]; then exec python3 -B oracle/bench.py; fi
if [[ ${1:-} == build ]]; then
    export RUST_TREE="${RUST_TREE:-$AT_WORK/no-rust-inputs}"
fi
python3 -B oracle/run.py "$@"
