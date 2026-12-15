#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/web-edits"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ -n ${KMUTATE_ROOT:-} ]]; then export TMPDIR=$(mktemp -d "$TMPDIR/mutant.XXXXXX"); fi
# Apple ld understands current Xcode SDK stubs.
if [[ $(uname -s) == Darwin ]]; then export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld; fi
if [[ ${1:-} == focus ]]; then exec python3 -B oracle/focused.py "$2"; fi
if [[ ${1:-} == shifts || ${1:-} == repro ]]; then exec python3 -B oracle/shift_replay.py "$1"; fi
exec python3 -B oracle/check.py "$@"
