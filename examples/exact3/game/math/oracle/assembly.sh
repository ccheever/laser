#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
out=${2:-"$PWD"}
cd "$root"
bash build.sh --tie > "$out/assembly.lsrk"
cat vendor/game-data/{text,digest,codec}.lsrk types.lsrk shader_fns.lsrk shaders/{expand,definitions}.lsrk windows.lsrk shaders/assembly.lsrk oracle/assembly-bytes.lsrk tests/assembly.lsrk >> "$out/assembly.lsrk"
cd "$out"
if [[ ${1:-} == fast ]]; then
    "$LASER" build assembly.lsrk --lean --release --target=wasm32 -o assembly.wasm > assembly-build.log
    node "$root/oracle/assembly.mjs"
else
    "$LASER" test assembly.lsrk --target=native64 --native-timeout-ms 3600000 --json | tee assembly.json
fi
