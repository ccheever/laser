#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -u
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true
export TMPDIR="${CARGO_TARGET_DIR:?}/layout-corpus"
mkdir -p "$TMPDIR"
ulimit -c 0
if [[ $# != 0 ]]; then exec python3 -B oracle/check.py "$@"; fi
# Keep the original suite failure even if the additional debug law passes.
status=0
python3 -B oracle/check.py || status=$?
if [[ $status == 0 || $status == 3 ]]; then
    python3 -B oracle/observer.py
fi
exit "$status"
