#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
# The workspace release profile uses thin LTO; the K static library links
# into release examples, which macOS cannot do with LTO enabled.
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="${CARGO_TARGET_DIR:?}/kernel-helpers"
case "$*" in
    k-only) export TMPDIR="$TMPDIR-k" ;;
    ""|bench) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}" ;;
    *) echo "usage: ./check.sh [k-only|bench]" >&2; exit 2 ;;
esac
mkdir -p "$TMPDIR"
python3 ../../base/refresh.py vendor/base
# Each K file's recorded mutation sweep must match its text and probe.
python3 oracle/sweeps.py verify
python3 oracle/check.py "$@"
if [[ $# -eq 0 ]]; then python3 oracle/audit.py; fi
printf 'Results in %s\n' "$TMPDIR"
