#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [ -z "${RUST_TREE:-}" ] && [ -n "${LANE_ROOT:-}" ]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/ash-tmp"
mkdir -p "$TMPDIR"
if [ -z "${JAVA_HOME:-}" ]; then
    for home in "$HOME"/.gradle/jdks/*/*/Contents/Home; do
        if [ -x "$home/bin/javac" ] && [ -f "$home/include/jni.h" ]; then
            export JAVA_HOME="$home"
            break
        fi
    done
fi
exec python3 oracle/check.py "$@"
