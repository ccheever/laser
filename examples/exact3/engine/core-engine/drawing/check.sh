#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source ../oracle/env.sh
export RUSTFLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_draw --cfg exact_app_calls --cfg exact_canvas_images'
export CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2
export TMPDIR="$CARGO_TARGET_DIR/ce-drawing"
mkdir -p "$TMPDIR"
if [[ ${1:-} == reference-apple ]]; then exec python3 -B oracle/reference_apple.py; fi
exec python3 -B oracle/check.py "$@"
