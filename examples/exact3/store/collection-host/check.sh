#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${RUST_TREE:?point RUST_TREE at the Exact3 pin}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/collection-host-tmp"
mkdir -p "$TMPDIR"
python3 -B oracle/snapshots.py
if [[ "${1:-}" == sweep ]]; then exec python3 -B oracle/sweep.py "$@"; fi
python3 -B oracle/sweep.py
if [[ "${1:-}" == bench ]]; then exec python3 -B oracle/check.py "$@"; fi
CH_EVIDENCE=$(mktemp "$TMPDIR/collection-evidence.XXXXXXXX")
export CH_EVIDENCE
trap 'rm -f -- "$CH_EVIDENCE"' EXIT
python3 -B oracle/check.py "$@"
python3 -B oracle/named.py
mv -f -- "$CH_EVIDENCE" evidence.json
