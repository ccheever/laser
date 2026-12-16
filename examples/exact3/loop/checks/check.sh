#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/loop-checks/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if ! command -v wasm-ld >/dev/null; then
    export PATH="$PATH:$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
fi
major=$(clang -dumpversion | cut -d. -f1)
if command -v wasm-ld >/dev/null && ! command -v "wasm-ld-$major" >/dev/null; then
    ln -sfn "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$major"
    export PATH="$TMPDIR:$PATH"
fi
if [[ ${1:-} == joined ]]; then cd ..; exec python3 -B checks/oracle/joined_probe.py; fi
if [[ ${1:-} == sweep ]]; then exec python3 -B oracle/sweep.py; fi
if [[ ${1:-} == fault ]]; then exec python3 -B oracle/fault.py; fi
python3 -B oracle/check.py "$@"
