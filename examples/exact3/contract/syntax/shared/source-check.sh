#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
mkdir -p "$CARGO_TARGET_DIR/contract-syntax"
work=$(mktemp -d "$CARGO_TARGET_DIR/contract-syntax/source.XXXXXXXX")
cd "$work"
python3 -B "$src/source-vendor.py" "$work"
python3 -B "$src/guard-vendor.py" "$work"
python3 -B "$src/action-vendor.py" "$work"
cp "$src/equality.lsrk" .
# One probe ABI is shared by the K tests, native replay and Wasm replay.
cp "$src/source_tests.lsrk" .
for family in region view declaration expansion; do
    printf '\n' >>source_tests.lsrk
    cat "$src/source_${family}_probes.lsrk" >>source_tests.lsrk
done
"$LASER" test source_tests.lsrk --native-timeout-ms 3600000
"$LASER" build source_tests.lsrk --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libsource.a"
"$LASER" build source_tests.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_probe_source
if [[ ${1:-} == build ]]; then exit 0; fi
(cd "$RUST_TREE" && CARGO_PROFILE_RELEASE_LTO=false cargo build --offline --locked --release -p contract-syntax)
deps=()
for dir in "$CARGO_TARGET_DIR"/release/{deps,build/*/*/out}; do
    if [[ -d "$dir" ]]; then deps+=(-L "dependency=$dir"); fi
done
rustc --edition 2024 -O -C panic=abort "$src/../oracle/source.rs" --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" "${deps[@]}" -o oracle
node "$src/source.js"
K_SOURCE_ABI="$work/abi/source_tests.rs" rustc --edition 2021 -O -L "$work" -l static=source "$src/../oracle/source_native.rs" -o native
./native
