#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR=$(mktemp -d "${TMPDIR:-/tmp}/ce-fields.XXXXXXXX")
fi
export LASER_CACHE_DIR=${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}
export TMPDIR="$CARGO_TARGET_DIR/fields" LEAN_NUM_THREADS=2 RUST_TEST_THREADS=2
if [[ ${1:-} == quick ]]; then
    mkdir -p "$TMPDIR"
    export TMPDIR=$(mktemp -d "$TMPDIR/replay.XXXXXXXX")
fi
mkdir -p "$TMPDIR"
if [[ -z ${RUST_TREE:-} ]]; then
    if [[ -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"
    else export RUST_TREE="${EXACT3_BASE:-.}"; fi
fi
host=$(rustc -vV | sed -n "s/^host: //p")
mkdir -p "$TMPDIR/bin"
ln -sf "$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
if [[ ${1:-} == recheck ]]; then shift; exec python3 -B oracle/recheck.py "$@"; fi
if [[ ${1:-} == native ]]; then exec python3 -B oracle/native.py; fi
if [[ ${1:-} == lead ]]; then exec python3 -B oracle/lead.py; fi
exec python3 -B oracle/check.py "$@"
