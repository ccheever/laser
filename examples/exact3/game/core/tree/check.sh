#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)" LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
# The Rust workspace sets lto = "thin"; a bare rustc cannot link thin-LTO rlibs.
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-check} != build ]]; then
    RUST_TREE=$(cd "${RUST_TREE:?}" && pwd -P)
    export RUST_TREE
fi
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/tree.XXXXXXXX")"
echo "$TMPDIR"
cd "$TMPDIR"
python3 "$here/oracle/run.py" "${1:-check}"
