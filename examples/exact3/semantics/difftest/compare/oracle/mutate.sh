#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 -B oracle/replay.py "$1" "$work" > "$work/replay.lsrk"
"$LASER" build "$work/replay.lsrk" --release --lean --target=wasm32 -o "$work/replay.wasm"
node ../oracle/wasm.js "$work/replay.wasm"
