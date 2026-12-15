#!/usr/bin/env bash
set -euo pipefail
s="$EA_BUILD"
export TMPDIR="$s"
bash oracle/build.sh replay
(cd "$RUST_TREE" && cargo build --offline --locked --release -p exact-engine-api -p exact-collection-door -p exact-image-api)
clang -O3 -ffp-contract=off -c "$s/abi/api.c" -o "$s/api.o"
deps="$CARGO_TARGET_DIR/release"
args=()
for dir in "$deps"/build/*/*/out "$deps"/deps; do args+=(-L "dependency=$dir"); done
export BINDINGS="$s/abi/api.rs"
"$(cd "$RUST_TREE" && rustup which rustc)" -Cpanic=abort --edition=2021 -O oracle/main.rs "${args[@]}" --extern exact_engine_api="$deps/libexact_engine_api.rlib" -C link-arg="$s/api.o" -o "$s/compare"
"$s/compare"
