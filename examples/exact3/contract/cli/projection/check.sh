#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} == joint ]]; then
    exec python3 -u oracle/joint.py
fi
status=0
python3 -u oracle/check.py "$@" || status=$?
# Run the combined lexer and writer target even after a failed full suite.
if [[ $# -eq 0 && -f "$CARGO_TARGET_DIR/cli-projection/decl/work/contract/syntax/src/lexer.rs" ]]; then
    python3 -u oracle/joint.py || status=$?
fi
exit "$status"
