#!/bin/bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
d=$(cd "$(dirname "$0")" && pwd -P)
g=$(dirname "$d")
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(realpath "$CARGO_TARGET_DIR") LASER_CACHE_DIR=$(realpath "$LASER_CACHE_DIR")
out=$(mktemp -d "$CARGO_TARGET_DIR/delivery.XXXXXXXX")
export TMPDIR="$out"
echo "Results in $out"
if [[ ${1:-check} != build ]]; then export RUST_TREE=$(realpath "${RUST_TREE:?}"); fi
cd "$out"
if [[ -f ${KPORT:-.}/compiler-pin ]]; then
    cp "$KPORT/compiler-pin" "$KPORT/exact3-pin" .
else
    echo "${COMPILER_PIN:-$(sha256sum "$LASER" | cut -d' ' -f1)}" > compiler-pin
    echo "${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}" > exact3-pin
fi
(cd "$g"; xargs cat < base/join) > base.lsrk
(cd "$d"; xargs cat < join) > delivery.lsrk
cat base.lsrk delivery.lsrk > gc.lsrk
for target in native64 wasm32; do
    "$LASER" verify gc.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build gc.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libgc.a > build.log
"$LASER" build gc.lsrk --lean --release --target=wasm32 -o gc.wasm
if [[ ${1:-check} == build ]]; then exit 0; fi
if [[ ${1:-check} == bench ]]; then exec bash "$d/oracle/bench.sh" "$out"; fi
cd "$RUST_TREE/game"
export CARGO_PROFILE_DEV_DEBUG=0
cargo build --offline --locked -p exact-game-core -p exact-game-store --message-format=json > "$out/libs.jsonl"
cp core/tests/cues.rs core/src/outbox.rs "$out/"
cp "$d/oracle/record.rs" "$out/"
lib="$CARGO_TARGET_DIR/debug"
mapfile -t libs < <(python3 "$d/oracle/libs.py" "$out/libs.jsonl")
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 "${libs[@]}" --extern exact_game_core="$lib/libexact_game_core.rlib" \
    --extern exact_game_store="$lib/libexact_game_store.rlib" "$out/record.rs" -o "$out/record"
rustc --version > "$out/rust-version"
cd "$out"
./record > vectors.lsrk
cat gc.lsrk "$d/oracle/replay.lsrk" "$d/oracle/private.lsrk" vectors.lsrk > replay.lsrk
"$LASER" test replay.lsrk --target=native64 | tee replay.log
python3 "$d/oracle/evidence.py" > receipt
cp receipt "$d/evidence.json"
