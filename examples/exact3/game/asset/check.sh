#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
export S="$(mktemp -d "$TMPDIR/asset.XXXXXXXX")"
echo "$S"
python3 oracle/join.py > "$S/asset.lsrk"
"$LASER" build "$S/asset.lsrk" --target=native64 --lean --release --emit-abi "$S/abi" --json > "$S/build.json"
# The portable library and the example need no reference source.
if [[ ${1:-} == k ]]; then exit 0; fi
: "${RUST_TREE:?set RUST_TREE to the Exact3 source checkout}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
export R="$RUST_TREE/game/asset"
rustc --version >"$S/rustc-version"
python3 oracle/revisions.py
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n "s/host: //p")/bin/gcc-ld:$PATH"
ln -s "$(command -v wasm-ld)" "$S/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$S:$PATH"
profile=debug
flags=(--profile dev)
if [[ ${1:-} == bench ]]; then
    profile=release
    flags=(--release)
fi
(cd "$R"; cargo build --offline --locked "${flags[@]}" -p exact-game-asset -p exact-game-core)
deps="$CARGO_TARGET_DIR/$profile"
args=(--edition=2021 -L "dependency=$deps/deps" --extern "exact_game_asset=$deps/libexact_game_asset.rlib" --extern "exact_game_core=$deps/libexact_game_core.rlib")
for dir in "$deps"/build/*/*/out; do args+=(-L "dependency=$dir"); done
clang -fPIC -std=c11 -O3 -ffp-contract=off -c "$S/abi/asset.c" -o "$S/asset.o"
if [[ "$profile" == release ]]; then
    clang -O2 -c oracle/memory.c -o "$S/memory.o"
    rustc "${args[@]}" -O -C overflow-checks=yes oracle/bench.rs -C link-arg="$S/asset.o" -C link-arg="$S/memory.o" -o "$S/bench"
    "$S/bench"
    exit
fi
rustc "${args[@]}" oracle/adapter/probe.rs -o "$S/probe"
"$S/probe" > "$S/stock-probe.log"
python3 oracle/harvest.py
rustc "${args[@]}" oracle/vectors.rs -o "$S/vectors-bin"
"$S/vectors-bin" > "$S/vectors"
python3 -c 'from pathlib import Path;import gzip,os;assert gzip.decompress(Path("oracle/vectors.gz").read_bytes())==(Path(os.environ["S"])/"vectors").read_bytes(),"Rust vector drift"'
python3 oracle/replay.py
"$LASER" test "$S/suite.lsrk" --target=native64 | tee "$S/test.log"
for target in native64 wasm32; do
    "$LASER" verify "$S/asset.lsrk" --lean --target="$target" --json > "$S/$target.json"
done
"$LASER" build "$S/suite.lsrk" --target=wasm32 --lean --release --wasm-ld-arg "$(rustc --print sysroot)"/lib/rustlib/wasm32-unknown-unknown/lib/libcompiler_builtins-*.rlib --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$S/suite.wasm"
(cd "$R"; cargo build --target wasm32-unknown-unknown --offline --locked -p exact-game-asset --example asset_refusals_wasm --release)
node oracle/wasm.mjs | tee "$S/wasm.log"
python3 oracle/mutate.py | tee "$S/mutations.log"
for package in exact-game-asset exact-game-clips; do
    (cd "$R"; cargo test --offline --locked -p "$package") > "$S/stock-$package.log"
done
bash oracle/adapter/run.sh
python3 oracle/integrated.py | tee "$S/integration.json"
python3 oracle/evidence.py
echo "Evidence written to $S/evidence.json"
