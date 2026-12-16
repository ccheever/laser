#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR to a build directory}"
export CARGO_TARGET_DIR="$(python3 -c 'from pathlib import Path; import os; print(Path(os.environ["CARGO_TARGET_DIR"]).resolve())')"
if [[ -n ${RUST_TREE:-} ]]; then
    export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/loader-check"
if [[ ${1:-} == bench ]]; then export TMPDIR="$CARGO_TARGET_DIR/loader-bench"; fi
mkdir -p "$TMPDIR"
if [[ ${1:-} == mutate || ${1:-} == bounds ]]; then
    python3 oracle/base_snapshot.py
    exec python3 -u oracle/audit.py "$1"
fi
if [[ ${1:-} == shared ]]; then
    exec python3 -u oracle/shared_gate.py
fi
if [[ $# == 0 || ${1:-} == all ]]; then
    python3 -u oracle/check.py
    python3 -u oracle/audit.py bounds --record
    python3 -u oracle/plan_inputs.py
    python3 -u oracle/shared_gate.py --record
    if [[ ${1:-} == all ]]; then
        python3 -u oracle/audit.py mutate
    fi
else
    exec python3 -u oracle/check.py "$@"
fi
