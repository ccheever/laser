#!/usr/bin/env bash
# The command kmutate runs in each mutated copy of this directory: join the
# copy's K, build it for wasm32, and replay the committed Rust vectors
# (oracle/vectors.jsonl). Exit 0 means the mutant was not caught.
#   kmutate FILE.lsrk --root . --run 'bash oracle/kcheck.sh'
set -eu
work=$(mktemp -d "${TMPDIR:-/tmp}/gv-kmutate.XXXXXX")
trap 'rm -rf "$work"' EXIT
python3 oracle/join.py "$work/all.lsrk"
"$LASER" build "$work/all.lsrk" --release --target=wasm32 -o "$work/all.wasm" --json >/dev/null 2>&1
TMPDIR="$work" node oracle/wasm.mjs "$work/all.wasm" >/dev/null 2>&1
