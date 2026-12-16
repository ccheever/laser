#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
# Trees and tools come from the environment (~/k-port/env.sh): the pinned
# Exact3 source is EXACT3_BASE unless RUST_TREE names another copy of it.
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?source ~/k-port/env.sh or set RUST_TREE}}"
: "${LASER:?source ~/k-port/env.sh}" "${LASER_PIN:?source ~/k-port/env.sh}" "${EXACT3_PIN:?source ~/k-port/env.sh}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}/web-records-check/target}"
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/records-check"
mkdir -p "$TMPDIR"
export TMPDIR="$(cd "$TMPDIR" && pwd -P)"
export CARGO_NET_OFFLINE=true
exec python3 oracle/run.py "$@"
