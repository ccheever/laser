#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ -z "${RUST_TREE:-}" ] && [ -f ../../../../../rust/apple/account-origin/Cargo.toml ]; then
    export RUST_TREE="$(cd ../../../../../rust && pwd)"
fi
exec python3 -B oracle/check.py "$@"
