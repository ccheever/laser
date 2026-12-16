#!/usr/bin/env bash
# Run from the production graph build so the probes use its actual imports.
set -euo pipefail
src=$(cd "$(dirname "$BASH_SOURCE")/.." && pwd)
work=$(mktemp -d "$PWD/motion.XXXXXXXX")
for file in motion_slots.lsrk motion_slot_edits.lsrk test_motion_slots.lsrk; do
    cmp "$src/shared/$file" "$src/../../motion/shared/$file"
    cp "$src/shared/$file" "$work/"
done
cmp motion_slots.lsrk "$work/motion_slots.lsrk"
ln -s "$PWD/graph.wasm" "$work/scope.wasm"
ln -s "$PWD/libgraph.a" "$work/libgraph.a"
cp graph_abi/graph.rs "$work/"
cd "$work"
"$LASER" test test_motion_slots.lsrk
cp "$src/scope/oracle/"{roles,vectors}.txt .
node "$src/scope/oracle/wasm.js"
if [[ $# != 0 ]]; then exit 0; fi

# Compile the scope owner's differential driver against the aggregate K ABI.
# The pinned Rust role search supplies only the expected token outcomes.
here=$work
(cd "$RUST_TREE" && cargo build --offline --locked --release -p contract-syntax \
    --message-format=json-render-diagnostics) >release.jsonl
source "$src/oracle/compile.sh"
cp "$src/scope/oracle/roles.rs" "$RUST_TREE/contract/syntax/src/scope/motion.rs" .
rustc --edition 2024 -O --crate-name scope_ffi --crate-type rlib graph.rs \
    -L "$work" -l static=graph -o libscope_ffi.rlib
rustc --edition 2024 -O -C panic=abort roles.rs -L "$work" \
    --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" \
    --extern "exact_motion=$motion" --extern scope_ffi=libscope_ffi.rlib \
    "${deps[@]}" -o roles
./roles 1000000 >native.txt
tail -1 native.txt
sed -e '$d' -e 's/ *$//' native.txt | cmp - roles.txt
./roles boundaries 1000000
