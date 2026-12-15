#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${K_PIN:?}"
here=$(cd "$(dirname "$0")" && pwd -P)
mode=${1:-check}
case "$mode" in
  build|replay|extra|folds|mutation) ;;
  bench|check) RUST_TREE=$(cd "${RUST_TREE:?}" && pwd -P); export RUST_TREE ;;
  *) exit 2 ;;
esac
if [[ -n ${LASER_CACHE_DIR:-} ]]; then
    mkdir -p "$LASER_CACHE_DIR"
    LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
fi
work=${CARGO_TARGET_DIR:-${TMPDIR:-$(python3 -c 'import tempfile; print(tempfile.gettempdir())')}}
mkdir -p "$work"
work=$(cd "$work" && pwd -P)
TMPDIR=$(mktemp -d "$work/frames.XXXXXXXX")
export TMPDIR
cd "$TMPDIR"
echo "$PWD"
# Laser uses ar rcsD. Prefer LLVM when the host archiver lacks D.
if command -v llvm-ar >/dev/null 2>&1; then
    mkdir bin
    ln -s "$(command -v llvm-ar)" bin/ar
    export PATH="$PWD/bin:$PATH"
fi
mkdir -p "${LASER_CACHE_DIR:-$TMPDIR/cache}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then work=$TMPDIR/target; fi
export CARGO_TARGET_DIR="$work" LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/cache}"
python3 -B "$here/oracle/run.py" "$mode"
if [[ $mode == check ]]; then
    python3 -B "$here/oracle/supplement.py" check
    echo "Receipt saved in $PWD/evidence.json"
fi
