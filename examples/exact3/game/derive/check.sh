#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/gdr.XXXXXX")"
echo "$TMPDIR" >&2
if [[ ${1:-} == fast ]]; then exec python3 oracle/fast.py "$2"; fi
if [[ ${1:-} == bench ]]; then exec python3 oracle/bench.py; fi
if [[ $(uname -s) == Darwin ]]; then export CCC_OVERRIDE_OPTIONS="#x-fuse-ld=lld"; fi
if [[ ${1:-} == shared || ${1:-} == shared-sweep ]]; then exec python3 oracle/published.py "$@"; fi
if [[ ${1:-} == own ]]; then exec python3 oracle/ownership.py; fi
if [[ ${1:-} == sweep ]]; then exec python3 oracle/sweep.py "$@"; fi
python3 oracle/check.py "$@"
python3 oracle/published.py "$@"
if [[ ${1:-} != replay ]]; then python3 oracle/consumers.py; fi
