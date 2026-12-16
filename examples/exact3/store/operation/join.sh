#!/bin/bash
set -eu
cd "$(dirname "$0")"
. ./env.sh
# Build without the oracle checkout. Recheck generation in check.sh.
cat sha256.lsrk schema.lsrk emit.lsrk > "$S/table.lsrk"
"$LASER" build "$S/table.lsrk" --lean --release --target=native64 --emit-abi "$S/gen" > "$S/table.log"
bash shared/runtime.sh --core > "$S/op.lsrk"
cat tests/*.lsrk >> "$S/op.lsrk"
"$LASER" build "$S/op.lsrk" --release --lean --target=native64 --emit-abi "$S/abi" > "$S/build"
bash shared/runtime.sh > "$S/operation.lsrk"
cmp shared/operation.lsrk "$S/operation.lsrk"
grep '^pub fn ' "$S/operation.lsrk" > "$S/abi.txt"
cmp shared/abi.txt "$S/abi.txt"
"$LASER" build "$S/operation.lsrk" --release --target=native64 --lean --emit-abi "$S/integration" > "$S/integrate.log"
