#!/usr/bin/env bash
# Build a downstream consumer with only the single vendored file.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
vectors=${GM_VECTORS:-"$CARGO_TARGET_DIR/game-math-check"}
out=${1:-"$CARGO_TARGET_DIR/game-math-check/shared"}
mkdir -p "$out"
cp "$root/shared/lerp.lsrk" "$root/oracle/consumer.lsrk" "$out/"
cd "$out"
"$LASER" test consumer.lsrk --target=native64 --native-timeout-ms 3600000 --json | tee native.json
"$LASER" build consumer.lsrk --target=wasm32 --lean --release -o consumer.wasm
node "$root/oracle/consumer.mjs" "$vectors/cases.bin" | tee wasm.json
python3 "$root/oracle/share.py" > regenerated.lsrk
cmp regenerated.lsrk lerp.lsrk
