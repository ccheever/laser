#!/bin/bash
set -eu
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?set a private build directory}" "${LASER:?set the compiler}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="$CARGO_TARGET_DIR/ce-publish" LEAN_NUM_THREADS=2
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false RUST_TEST_THREADS=2
mkdir -p "$TMPDIR"
if [[ ${1:-} == k || ${1:-} == controller ]]; then
    TMPDIR=$(mktemp -d "$TMPDIR/replay.XXXXXXXX")
    trap 'rm -rf "$TMPDIR"' EXIT
    if [[ $1 == controller ]]; then python3 -B oracle/controller.py; else python3 -B oracle/run.py k; fi
    exit
fi
: "${RUST_TREE:?set the pinned Rust checkout}"
if [[ ${1:-} == bench || ${1:-} == projection || ${1:-} == unit ]]; then export TMPDIR="$TMPDIR/run-$1"; fi
mkdir -p "$TMPDIR"
if [[ ${1:-} == headers ]]; then export TMPDIR="$TMPDIR/run-bench"; exec python3 -B oracle/header_cost.py; fi
if [[ ${1:-} == memory ]]; then export TMPDIR="$TMPDIR/run-bench"; exec python3 -B oracle/memory.py; fi
if [[ ${1:-} == edges ]]; then exec python3 -B oracle/edges.py; fi
if [[ ${1:-} == intmut ]]; then exec python3 -B oracle/intmut.py; fi
if [[ ${1:-} == commands ]]; then exec python3 -B oracle/commands.py; fi
if [[ ${1:-} == answers ]]; then export TMPDIR="$TMPDIR/run-projection"; exec python3 -B oracle/answers.py; fi
if [[ ${1:-} == projection ]]; then exec python3 -B oracle/project.py; fi
if [[ ${1:-} == bypass ]]; then exec python3 -B oracle/audit.py; fi
if [[ ${1:-} == native ]]; then exec python3 -B oracle/native.py; fi
if [[ $# == 0 ]]; then python3 -B oracle/sweep.py verify; fi
exec python3 -B oracle/run.py "$@"
