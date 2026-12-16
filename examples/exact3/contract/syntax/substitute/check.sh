#!/usr/bin/env bash
set -euo pipefail
group=$(cd "$(dirname "$0")" && pwd)
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
mkdir -p "${CARGO_TARGET_DIR:?}/substitute" "${LASER_CACHE_DIR:?}"
export TMPDIR=$(cd "$CARGO_TARGET_DIR/substitute" && pwd)
if [[ ${1:-} != build ]]; then export RUST_TREE=$(cd "${RUST_TREE:?}" && pwd); fi
work=$(mktemp -d "$TMPDIR/run.XXXXXXXX")
echo "$work"
cd "$work"
source "$group/oracle/join.sh" >su.lsrk
while read -r name; do cat "$group/$name"; done <"$group/sources.txt" >>su.lsrk
"$LASER" build su.lsrk --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libsub.a" > native.log
"$LASER" build su.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_su_shown --wasm-export laser_cs_su_run > wasm.log
grep CheckIr native.log
if [[ ${1:-} != bench ]]; then
  python3 -B "$group/../oracle/join.py" "$work" lex tree members walk substitute >join.log
  "$LASER" build graph.lsrk --release --lean --target=native64 --static-lib libgraph.a >graph.native
  "$LASER" build graph.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_su_run >graph.wasm.log
fi
if [[ ${1:-} == build ]]; then exit 0; fi
(cd "${RUST_TREE:?}" && cargo build --offline --locked --release -p contract-syntax --message-format=json) > artifacts.json
rustc --edition 2024 -O --crate-name su --crate-type rlib abi/su.rs -L "$work" -l static=sub -o libsu.rlib
python3 "$group/oracle/run.py" "${1:-check}"
if [[ ${1:-} != bench ]]; then
  python3 "$group/oracle/private.py"
  source "$group/oracle/adapter/run.sh"
  python3 "$group/oracle/integrated.py"
fi
