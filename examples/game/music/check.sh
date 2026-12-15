#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
lib=${1:?music build directory}
control=${2:?Rust blocks executable}
clang -O3 -ffp-contract=off -std=c11 --target=wasm32-unknown-unknown -ffreestanding \
  -DLASER_FREESTANDING -I "$lib/exm1" -c "$here/block.c" -o "$lib/probe.o"
wasm-ld --no-entry --export-memory --export=probe --export=original --export=encoded \
  --export=decoded "$lib/probe.o" "$lib/exm1.wasm.o" -o "$lib/block.wasm"
bun "$here/blocks.mjs" "$control" "$lib/block" "$lib/block.wasm"
