#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    # The lead runs this hook inside its disposable copy.
    exec python3 -B timelines/oracle/run.py --joined
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${K_PIN:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/timelines-tmp"
mkdir -p "$TMPDIR/bin" "$LASER_CACHE_DIR"
echo "Timeline results in $CARGO_TARGET_DIR/timelines-evidence"
if [[ ${1:-} == build ]]; then
    unset RUST_TREE
else
    if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
    : "${RUST_TREE:?}" "${EXACT3_PIN:?}" "${RUSTUP_TOOLCHAIN:?}"
fi
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
fi
case ${1:-} in
    combined)
        # The lead's driver publishes in its own source directory.
        # This optional upstream driver still resolves its pin through Git.
        if repo=$(git rev-parse --absolute-git-dir 2>/dev/null); then
            export GIT_DIR="$repo"
        fi
        copy=$(mktemp -d "$TMPDIR/combined.XXXXXXXX")
        python3 -B -c 'import shutil,sys; shutil.copytree(".", sys.argv[1]+"/style",ignore=shutil.ignore_patterns(".git","target","__pycache__"))' "$copy"
        cd "$copy/style"
        export KS_GROUP=timelines
        exec ./check.sh ;;
    slice|dependent|entries|boundaries) exec python3 -B "timelines/oracle/$1.py" ;;
    build|bench) exec python3 -B timelines/oracle/standalone.py "$@" ;;
    "") ;;
    *) echo "Unknown timeline check: $1" >&2; exit 2 ;;
esac
python3 -B timelines/oracle/standalone.py
python3 -B timelines/oracle/boundaries.py
python3 -B timelines/oracle/entries.py
exec python3 -B timelines/oracle/dependent.py
