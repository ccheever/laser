#!/bin/bash
set -eu
cd "$(dirname "$0")"
. ./env.sh
# Build without the oracle checkout. Recheck generation in check.sh.
cat sha256.lsrk schema.lsrk > "$S/table.lsrk"
"$LASER" build "$S/table.lsrk" --lean --release --target=native64 --emit-abi "$S/gen" > "$S/table.log"
{
    cat constants.lsrk
    # Do not export the base modules' standalone entry points in this library.
    sed '/^@export_abi$/d' vendor/base/text.lsrk vendor/base/codec.lsrk
    cat receipt.lsrk sha256.lsrk wire.lsrk form.lsrk snapshot.lsrk evaluate.lsrk agent.lsrk tests/*.lsrk
} > "$S/op.lsrk"
"$LASER" build "$S/op.lsrk" --release --lean --target=native64 --emit-abi "$S/abi" > "$S/build"
cat "$S/op.lsrk" bridge.lsrk > "$S/operation.lsrk"
"$LASER" build "$S/operation.lsrk" --release --target=native64 --lean --emit-abi "$S/integration" > "$S/integrate.log"
