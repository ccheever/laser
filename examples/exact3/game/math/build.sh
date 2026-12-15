#!/usr/bin/env bash
# The library build has no Rust or generator dependency.
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
out="${1:-$LASER_CACHE_DIR/game-math}"
mkdir -p "$out"
out=$(cd "$out" && pwd)
cd "$(dirname "$0")"
cat vendor/game-data/{text,digest,codec}.lsrk types.lsrk shader_fns.lsrk shaders/expand.lsrk > "$out/expand.lsrk"
cat "$out/expand.lsrk" shaders/definitions.lsrk turn.lsrk scalar.lsrk power.lsrk mix.lsrk vector.lsrk array.lsrk data.lsrk > "$out/core.lsrk"
cd "$out"
"$LASER" build core.lsrk --target=native64 --lean --release --emit-abi library > library.log
"$LASER" build core.lsrk --target=wasm32 --lean --release -o library.wasm
