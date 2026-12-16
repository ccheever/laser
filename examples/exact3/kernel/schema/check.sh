#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source env.sh
if [[ ${1:-} == k-only ]]; then
  bash oracle/shared.sh
  python3 join.py
  "$LASER" build "$S/schema.lsrk" --target=native64 --lean --release --emit-abi "$S/native" --static-lib "$S/native/libschema.a" > "$S/library.log"
  sc_check_header
  head -3 "$S/library.log"
  "$LASER" build "$S/schema.lsrk" --target=wasm32 --lean --release -o "$S/library.wasm"
  exit
fi
: "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
if [[ ${1:-} == bench ]]; then
  bash oracle/bench.sh
else
  python3 oracle/evidence.py
fi
