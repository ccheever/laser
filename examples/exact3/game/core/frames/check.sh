#!/usr/bin/env bash
set -euo pipefail
# Bare rustc also links the harvested release artifacts on macOS.
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${K_PIN:?}"
here=$(cd "$(dirname "$0")" && pwd -P)
mode=${1:-check}
case "$mode" in
  banks|session|pair|field|batch|staging|declarations|instances|readers|machine|cleanup|copies|warm|inputs|build|replay|extra|folds|mutation) ;;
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
mkdir bin
# Select the active SDK's native linker for Laser's -fuse-ld=lld.
# Older ld64.lld cannot read newer Apple TAPI stubs. Leave wasm-ld alone.
if [[ $(uname -s) == Darwin ]]; then
    ln -s "$(xcrun --find ld)" bin/ld64.lld
fi
# Laser uses ar rcsD. Prefer LLVM when the host archiver lacks D.
if command -v llvm-ar >/dev/null 2>&1; then
    ln -s "$(command -v llvm-ar)" bin/ar
fi
export PATH="$PWD/bin:$PATH"
mkdir -p "${LASER_CACHE_DIR:-$TMPDIR/cache}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then work=$TMPDIR/target; fi
export CARGO_TARGET_DIR="$work" LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/cache}"
if [[ $mode == check ]]; then
    python3 -B "$here/oracle/adapter/bun.py" "$PWD/bin"
fi
if [[ $mode == session || $mode == banks ]]; then
    exec python3 -B "$here/oracle/$mode/check.py" "$mode"
fi
python3 -B "$here/oracle/run.py" "$mode"
if [[ $mode == check || $mode == readers ]]; then
    python3 -B "$here/oracle/mutations/seams/pressure.py"
fi
if [[ $mode == check || $mode == inputs ]]; then
    python3 -B "$here/oracle/mutations/seams/verify.py"
fi
if [[ $mode == check ]]; then
    python3 -B "$here/oracle/supplement.py" check
    python3 -B "$here/oracle/adapter/answers.py"
fi
if [[ $mode == check || $mode == inputs || $mode == build ]]; then
    python3 -B "$here/oracle/session/check.py" "$mode"
    python3 -B "$here/oracle/banks/check.py" "$mode"
fi
if [[ $mode == check ]]; then
    echo "Receipt saved in $PWD/evidence.json"
fi
