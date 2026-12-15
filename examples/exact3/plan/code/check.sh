#!/usr/bin/env bash
# The lane exports these before invocation. Audits can supply the paths directly.
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
export TMPDIR="${CARGO_TARGET_DIR:?}/plan-code-scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
if [[ ${1:-} != build ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
    cd "$RUST_TREE"
    export RUST_TREE="$PWD"
    export PLAN_RUSTC="${RUSTC:-$(rustup which rustc)}"
fi
exec python3 "$here/oracle/check.py" "$@"
