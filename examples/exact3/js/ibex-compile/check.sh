#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-$(git rev-parse --show-toplevel)/../rust}"
export CARGO_NET_OFFLINE=true
exec python3 -B oracle/check.py "$@"
