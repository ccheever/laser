#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
g=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(realpath "$CARGO_TARGET_DIR") LASER_CACHE_DIR=$(realpath "$LASER_CACHE_DIR")
export LASER=$(command -v "$LASER") LASER_LEAN_CHECK=$(command -v "$LASER_LEAN_CHECK")
export PYTHONDONTWRITEBYTECODE=1 RUST_TEST_THREADS=4
if [[ ${1:-check} != build ]]; then export RUST_TREE=$(realpath "${RUST_TREE:?}"); fi
w=$(mktemp -d "$CARGO_TARGET_DIR/pages.XXXXXXXX")
export TMPDIR="$w"
echo "Results in $w"
# lld 21 cannot parse arm64e.x1 in the macOS 27 SDK stubs.
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    sdk=$(pkgutil --files com.apple.pkg.CLTools_SDK_macOS_LMOS 2>/dev/null |
        awk '/MacOSX26[.][0-9]+[.]sdk$/ {print; exit}' || true)
    if [[ -n $sdk && -d /$sdk ]]; then export SDKROOT="/$sdk"; fi
fi
python3 "$g/oracle/join_sources.py" > "$w/pages.lsrk"
cd "$w"
python3 "$g/oracle/audit.py" pages.lsrk | tee audit.log
python3 -c 'import hashlib,os,pathlib; print(hashlib.sha256(pathlib.Path(os.environ["LASER"]).read_bytes()).hexdigest())' > compiler.sha256
python3 "$g/oracle/adapter/shared.py"
for target in native64 wasm32; do
    "$LASER" verify "$target/pages.lsrk" --lean --target="$target" --json > "$target.json"
done
"$LASER" build native64/pages.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libpages.a > build.log
"$LASER" build wasm32/pages.lsrk --release --lean --target=wasm32 -o pages.wasm
python3 "$g/oracle/adapter/arena.py"
cc -std=c11 -O2 -c abi/bridge.c -o bridge.o
ar rcs libpages.a bridge.o
cp "$g/cells.lsrk" "$g/oracle/cell_graph.lsrk" .
"$LASER" verify cell_graph.lsrk --lean --target=native64 --json > graph-native64.json
"$LASER" verify cell_graph.lsrk --lean --target=wasm32 --json > graph-wasm32.json
"$LASER" build cell_graph.lsrk --target=native64 --release --lean --emit-abi graph --static-lib libgraph.a > graph-build.log
"$LASER" build cell_graph.lsrk --target=wasm32 --release --lean -o graph.wasm | tee graph-wasm-build.log
if [[ ${1:-check} == build ]]; then exit 0; fi
python3 "$g/oracle/adapter/seams.py" | tee seams.log
python3 "$g/oracle/shared_vectors.py"
rustc --version | tee rustc.log
printf '%s\n' "${K_PIN:-${LASER_PIN:-${COMPILER_PIN:?provide the compiler commit}}}" > compiler.log
cd "$RUST_TREE/game"
cp core/src/paged_index.rs "$w/reference.rs"
if [[ ${1:-check} == bench ]]; then
    cargo build --offline --locked -p exact-game-core --release --message-format=json > "$w/release.jsonl"
    libs=()
    while IFS= read -r flag; do libs+=("$flag"); done < <(python3 "$g/oracle/deps.py" "$w/release.jsonl")
    cp "$g/oracle/bench.rs" "$w"
    PAGES_ABI="$w/abi/pages.rs" rustc --edition 2021 -O -C overflow-checks=yes -C debug-assertions=no \
        "${libs[@]}" -Lnative="$w" -lstatic=pages "$w/bench.rs" -o "$w/bench"
    cd "$w"
    python3 "$g/oracle/bench.py" | tee "$g/bench.csv"
    exit 0
fi
cargo build --offline --locked -p exact-game-core --message-format=json > "$w/cargo.jsonl"
libs=()
while IFS= read -r flag; do libs+=("$flag"); done < <(python3 "$g/oracle/deps.py" "$w/cargo.jsonl")
cd "$w"
python3 "$g/oracle/registration.py" "$RUST_TREE/game/core/tests/paged/registration.rs"
cd "$RUST_TREE/game"
python3 "$g/oracle/cases.py" "$w"
cmp "$w/inputs.txt" "$g/oracle/inputs.txt"
rustc --edition 2021 "${libs[@]}" --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$g/oracle/order.rs" -o "$w/order"
cp "$g/oracle/index.rs" "$g/oracle/maps.rs" "$w"
CARGO_PKG_NAME=exact-game-core rustc --test --edition 2021 -C opt-level=1 -C debug-assertions=yes -C overflow-checks=yes \
    "${libs[@]}" --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$w/cases.rs" -o "$w/cases"
"$w/cases" --test-threads=2 > "$w/cases.log"
tail -2 "$w/cases.log"
rustc --edition 2021 "${libs[@]}" --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$w/maps.rs" -o "$w/maps"
rustc --edition 2021 "${libs[@]}" "$w/index.rs" -o "$w/index"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 "${libs[@]}" \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$w/registration.rs" -o "$w/record"
cd "$w"
./record > registration.txt
./order > order.bin
cmp order.bin "$g/oracle/order.bin"
./index > index.bin
./maps > maps.bin
cmp maps.bin "$g/oracle/maps.bin"
node "$g/oracle/wasm.mjs" | tee wasm.log
node "$g/oracle/block_wasm.mjs" | tee block-wasm.log
node "$g/oracle/cell_wasm.mjs" | tee cell-wasm.log
cp "$g/oracle/cell_graph.rs" .
rustc --edition 2021 -Lnative=. -lstatic=graph cell_graph.rs -o graph_test
./graph_test | tee graph-native.log
node "$g/oracle/graph_wasm.mjs" | tee graph-wasm.log
cmp graph-native.log graph-wasm.log
cmp registration.txt "$g/oracle/registration.txt"
cmp index.bin "$g/oracle/index.bin"
python3 "$g/oracle/generate.py" > vectors.lsrk
cmp vectors.lsrk "$g/oracle/vectors.lsrk"
cat pages.lsrk "$g/oracle/replay.lsrk" "$g/oracle/map_replay.lsrk" "$g/oracle/edges.lsrk" "$g/oracle/order.lsrk" "$g/oracle/boundaries.lsrk" vectors.lsrk > tests.lsrk
python3 "$g/oracle/audit.py" tests.lsrk | tee -a audit.log
python3 "$g/oracle/parity.py" tests.lsrk | tee tests.log
( source "$g/oracle/numeric.sh" )
( source "$g/oracle/decode.sh" )
( source "$g/oracle/store.sh" )
python3 "$g/oracle/audit.py" projection.lsrk fixture_store.lsrk | tee -a audit.log
( source "$g/oracle/adapter/check.sh" )
python3 "$g/oracle/mutate.py" "$g" | tee mutations.log
python3 "$g/oracle/evidence.py" "$g"
[[ ! -e integration.failed ]]
