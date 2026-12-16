#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(python3 -B -c 'import tempfile; print(tempfile.mkdtemp(prefix="playtest-build."))')}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
export WORK="$(mktemp -d "$TMPDIR/playtest.XXXXXXXX")"
export RUST_TEST_THREADS=2
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} == k-only ]]; then
    exec python3 -B oracle/standalone.py
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Exact3 source root}}"
if [[ ${1:-} == audit ]]; then
    echo "$WORK"
    exec python3 -B oracle/audit.py "${@:2}"
fi
exec python3 -B oracle/check.py "$@"
