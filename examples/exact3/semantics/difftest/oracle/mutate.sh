#!/usr/bin/env bash
set -eu
name="$1"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 oracle/replay.py "$name" > "$work/replay.lsrk"
"$LASER" test "$work/replay.lsrk" --json
if [[ $name == rng ]]; then
    "$LASER" build lead/rng.lsrk --release --lean --emit-abi "$work/abi" --static-lib "$work/librng.a"
    DT_RNG="$work/abi/rng.rs" rustc --edition 2021 oracle/guard.rs -L "$work" -l static=rng -o "$work/guards"
    "$work/guards"
fi
