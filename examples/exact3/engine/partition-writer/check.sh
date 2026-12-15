#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
case ${1:-full} in
    full|bench) : "${RUST_TREE:?point RUST_TREE at the Exact3 checkout}" ;;
esac
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
export PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-} == audit ]]; then
    python3 oracle/check.py quick
    exec python3 oracle/audit.py
fi
exec python3 oracle/check.py "$@"
