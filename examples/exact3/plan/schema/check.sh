#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
# The release oracle links Cargo artifacts from a standalone rustc.
export CARGO_PROFILE_RELEASE_LTO=false
if [[ "${1:-}" == bench ]]; then
    # Provide LLVM input to the standalone thin-LTO benchmark link.
    export CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS:+$CARGO_ENCODED_RUSTFLAGS$'\x1f'}-Cembed-bitcode=yes"
fi
if [[ "${1:-}" == mutations ]]; then
    shift
    exec python3 oracle/faults.py "$@"
fi
exec python3 oracle/check.py "$@"
