#!/bin/bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
d=$(cd "$(dirname "$0")" && pwd -P)
g=$(dirname "$d")
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export LASER="$(command -v "$LASER")" LASER_LEAN_CHECK="$(command -v "$LASER_LEAN_CHECK")"
canonical() { python3 -c 'from pathlib import Path; import sys; print(Path(sys.argv[1]).resolve())' "$1"; }
export LASER=$(canonical "$LASER") LASER_LEAN_CHECK=$(canonical "$LASER_LEAN_CHECK")
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(canonical "$CARGO_TARGET_DIR") LASER_CACHE_DIR=$(canonical "$LASER_CACHE_DIR")
out=$(mktemp -d "$CARGO_TARGET_DIR/delivery.XXXXXXXX")
export TMPDIR="$out"
echo "Results in $out"
case ${1:-check} in
    check|bench)
        : "${RUST_TREE:?point RUST_TREE at Exact3}"
        export RUST_TREE=$(canonical "$RUST_TREE")
        test -f "$RUST_TREE/game/core/src/outbox.rs" ;;
    build) ;;
    *) echo "usage: ./check.sh [build|bench]" >&2; exit 2 ;;
esac
cd "$out"
if [[ ${1:-check} != build ]]; then
    printf '%s\n' "${K_PIN:-${LASER_PIN:-${COMPILER_PIN:?set COMPILER_PIN to the Laser commit}}}" > compiler-pin
    printf '%s\n' "${EXACT3_PIN:-$(git -C "${RUST_TREE:-.}" rev-parse HEAD)}" > exact3-pin
fi
(cd "$g"; xargs cat < base/join) > base.lsrk
(cd "$d"; xargs cat < join) > delivery.lsrk
cat base.lsrk delivery.lsrk > gc.lsrk
for target in native64 wasm32; do
    "$LASER" verify gc.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build gc.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libgc.a > build.log
"$LASER" build gc.lsrk --lean --release --target=wasm32 -o gc.wasm
python3 "$d/oracle/owner.py" "$out"
python3 "$d/oracle/detached.py" "$out"
python3 "$d/oracle/registered.py" "$out"
cp "$d/oracle/"{detached_cases.lsrk,detached_test.sh,fault.mjs} "$out/detached/"
(cd detached; bash detached_test.sh native) | tee detached-native.log
(cd detached; bash detached_test.sh wasm) | tee detached-wasm.log
if [[ ${1:-check} == build ]]; then exit 0; fi
if [[ ${1:-check} == bench ]]; then exec bash "$d/oracle/bench.sh" "$out"; fi
source "$d/oracle/bun.sh"
cd "$RUST_TREE/game"
export CARGO_PROFILE_DEV_DEBUG=0
cargo build --offline --locked -p exact-game-core -p exact-game-store --message-format=json > "$out/libs.jsonl"
cp core/tests/cues.rs core/src/outbox.rs core/src/save/lz.rs "$out/"
cp "$d/oracle/deep.rs" "$d/oracle/record.rs" "$d/oracle/adapter/caps.rs" "$out/"
lib="$CARGO_TARGET_DIR/debug"
libs=()
while IFS= read -r libdir; do libs+=("$libdir"); done < <(python3 "$d/oracle/libs.py" "$out/libs.jsonl")
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 "${libs[@]}" --extern exact_game_core="$lib/libexact_game_core.rlib" \
    --extern exact_game_store="$lib/libexact_game_store.rlib" "$out/record.rs" -o "$out/record"
rustc --version > "$out/rust-version"
cd "$out"
./record > vectors.lsrk
cmp vectors.lsrk "$d/oracle/vectors.lsrk"
cmp edges.lsrk "$d/oracle/edges.lsrk"
bash "$d/oracle/registered.sh" "$out"
(cd "$g"; FAULT_NATIVE=1 bash delivery/oracle/fault.sh registered) | tee registered-native.log
(cd "$g"; bash delivery/oracle/fault.sh registered) | tee registered-wasm.log
(cd "$g"; FAULT_NATIVE=1 bash delivery/oracle/fault.sh payload) | tee payload-native.log
(cd "$g"; bash delivery/oracle/fault.sh payload) | tee payload-wasm.log
bash "$d/oracle/grammar.sh" "$out"
bash "$d/oracle/compare.sh" "$out"
(cd "$g"; FAULT_NATIVE=1 bash delivery/oracle/fault.sh pending) | tee pending.log
(cd "$g"; bash delivery/oracle/fault.sh pending) | tee pending-wasm.log
(cd "$g"; bash delivery/oracle/fault.sh garden) | tee garden.log
(cd "$g"; bash delivery/oracle/fault.sh base) | tee blocks.log
cat gc.lsrk "$d/oracle/replay.lsrk" "$d/oracle/private.lsrk" vectors.lsrk > replay.lsrk
"$LASER" test replay.lsrk --target=native64 | tee replay.log
bash "$d/oracle/fixtures.sh" "$out" stock
python3 "$d/oracle/folds.py" | tee folds.log
bash "$d/oracle/wasm.sh"
python3 "$d/oracle/mutate.py" | tee mutations.log
bash "$d/oracle/adapter/test.sh" "$out"
python3 "$d/oracle/evidence.py" > evidence.json
cp evidence.json "$d/evidence.json"
echo "Evidence in $out/evidence.json and $d/evidence.json"
