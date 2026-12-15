#!/usr/bin/env bash
set -eu
name="$1"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 -B oracle/replay.py "$name" "$work" > "$work/replay.lsrk"
if [[ ${2:-} == wasm ]]; then
    "$LASER" build "$work/replay.lsrk" --release --lean --target=wasm32 -o "$work/replay.wasm"
    node oracle/wasm.js "$work/replay.wasm"
else
    "$LASER" test "$work/replay.lsrk" --json
fi
if [[ $name == rng ]]; then
    "$LASER" build lead/rng.lsrk --release --lean --emit-abi "$work/abi" --static-lib "$work/librng.a"
    DT_RNG="$work/abi/rng.rs" rustc --edition 2021 oracle/guard.rs -L "$work" -l static=rng -o "$work/guards"
    "$work/guards"
fi
