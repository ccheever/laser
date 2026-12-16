#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export CLI_WORK="$CARGO_TARGET_DIR/fp"
python3 oracle/adapter/install.py
export RUSTC_WRAPPER="$PWD/../oracle/adapter/compiler.py"
export CARGO_TARGET_DIR="$CLI_WORK/tree/target" CARGO_PROFILE_TEST_DEBUG=0
export TMPDIR="$CLI_WORK"
cd "$CLI_WORK/tree"
cargo test --offline --locked -p contract --test it -- forma_levels:: forma_params:: forma_params_scope:: forma_params_tools:: forma_package_params:: forma_native_params:: --test-threads=2
