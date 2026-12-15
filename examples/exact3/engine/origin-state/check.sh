#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh && -z ${LASER:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export R="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export S="$CARGO_TARGET_DIR/origin-state-work"
mkdir -p "$S/ref" "$S/bin"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
ln -sf "$(command -v wasm-ld)" "$S/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$S/bin:$PATH"
exec python3 oracle/run.py "$@"
