#!/usr/bin/env bash
set -eu
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
work="$CARGO_TARGET_DIR/contract-session"
export TMPDIR="$work"
export SESSION_BINDINGS="$work/libsession_bindings.rlib"
export RUSTC_WORKSPACE_WRAPPER="$(cd "$(dirname "$0")" && pwd)/compile.py"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
export RUSTDOCFLAGS="--extern session_bindings=$SESSION_BINDINGS -L dependency=$work"
python3 "$(dirname "$0")/build.py"
host=$(rustc -vV | awk '/^host: / {print $2}' | tr '[:lower:]-' '[:upper:]_')
export "CARGO_TARGET_${host}_RUNNER=$(cd "$(dirname "$0")" && pwd)/runner.py"
cd "$work/sdk"
export CARGO_TARGET_DIR="$work/cargo"
export RUST_TEST_THREADS=2
cargo test --offline --locked --no-fail-fast -p contract -p exact-agent-mcp "$@"
