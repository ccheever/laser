#!/usr/bin/env bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/engine/api"
s="$LANE_ROOT/scratch"
export TMPDIR="$s"
linker="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/host: //p')/bin/gcc-ld/wasm-ld"
ln -sf "$linker" "$s/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$s:$PATH"
cat $(cat order) tests/*.lsrk | unexpand --first-only -t2 > "$s/api.lsrk"
cat "$s/api.lsrk" oracle/replay.lsrk "$s/replay.lsrk" > "$s/replay_all.lsrk"
"$LASER" test "$s/replay_all.lsrk" --target=native64
for target in native64 wasm32; do
    "$LASER" verify "$s/api.lsrk" --target="$target" --lean --json > "$s/$target.json"
done
"$LASER" build "$s/api.lsrk" --target=native64 --release --lean --emit-abi "$s/abi" > "$s/native.log"
head -3 "$s/native.log"
"$LASER" build "$s/replay_all.lsrk" --target=wasm32 --release --lean -o "$s/api.wasm"
node oracle/wasm.js "$s/api.wasm"
(cd "$LANE_ROOT/rust" && cargo build --offline --locked --release -p exact-engine-api -p exact-collection-door -p exact-image-api)
clang -O3 -ffp-contract=off -c "$s/abi/api.c" -o "$s/api.o"
deps="$CARGO_TARGET_DIR/release"
args=()
for dir in "$deps"/build/*/*/out "$deps"/deps; do args+=(-L "dependency=$dir"); done
export BINDINGS="$s/abi/api.rs"
"$(cd "$LANE_ROOT/rust" && rustup which rustc)" -Cpanic=abort --edition=2021 -O oracle/main.rs "${args[@]}" --extern exact_engine_api="$deps/libexact_engine_api.rlib" -C link-arg="$s/api.o" -o "$s/compare"
"$s/compare"
