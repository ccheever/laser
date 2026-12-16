#!/bin/bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/ce-publish" LEAN_NUM_THREADS=2
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false RUST_TEST_THREADS=2
if [[ ${1:-} == k ]]; then export TMPDIR="$TMPDIR/mutations-${CE_SWEEP:-queue}"; fi
if [[ ${1:-} == bench || ${1:-} == projection || ${1:-} == unit ]]; then export TMPDIR="$TMPDIR/run-$1"; fi
mkdir -p "$TMPDIR"
if [[ ${1:-} == memory ]]; then export TMPDIR="$TMPDIR/run-bench"; exec python3 -B oracle/memory.py; fi
if [[ ${1:-} == commands ]]; then exec python3 -B oracle/commands.py; fi
if [[ ${1:-} == answers ]]; then export TMPDIR="$TMPDIR/run-projection"; exec python3 -B oracle/answers.py; fi
if [[ ${1:-} == projection ]]; then exec python3 -B oracle/project.py; fi
if [[ ${1:-} == bypass ]]; then exec python3 -B oracle/audit.py; fi
if [[ ${1:-} == native ]]; then exec python3 -B oracle/native.py; fi
exec python3 -B oracle/run.py "$@"
