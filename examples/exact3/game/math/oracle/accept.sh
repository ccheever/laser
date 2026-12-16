#!/usr/bin/env bash
# Run inside the independent copy created by kmutate. Only the Rust
# vector streams come from outside the copy, in the check output.
set -euo pipefail
v="${GM_VECTORS:-$CARGO_TARGET_DIR/game-math-check}"
bash build.sh --tie > joined.lsrk
cat vendor/game-data/{text,digest,codec}.lsrk types.lsrk shader_fns.lsrk shaders/{expand,definitions}.lsrk \
    turn.lsrk scalar.lsrk power.lsrk mix.lsrk vector.lsrk array.lsrk data.lsrk windows.lsrk oracle/probe.lsrk \
    tests/{lib,ends,bits}.lsrk oracle/{replay,small,shader,audit,fixtures}.lsrk tests/guards.lsrk >> joined.lsrk
"$LASER" build joined.lsrk --target=wasm32 --lean --release -o expand.wasm
node shaders/build.mjs
cmp definitions.lsrk shaders/definitions.lsrk
for name in cases scalars mix norm roots; do ln -s "$v/$name.bin" "$name.bin"; done
node oracle/replay-wasm.mjs expand.wasm
# Exercise the opposite platform convention even on a single host.
O="$PWD" bash oracle/ties.sh
