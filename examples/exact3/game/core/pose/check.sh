#!/bin/bash
set -euo pipefail
export POSE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ ${1:-check} != build ]]; then export RUST_TREE="$(realpath "${RUST_TREE:?}")"; fi
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/pose.XXXXXXXX")" PYTHONDONTWRITEBYTECODE=1
echo "$TMPDIR"
export CARGO_PROFILE_DEV_DEBUG=0
cd "$POSE"
python3 oracle/project.py | cmp math.lsrk -
mapfile -t parts < join
cat ../types.lsrk ../vendor/game/data/digest.lsrk "${parts[@]}" > "$TMPDIR/pose.lsrk"
cd "$TMPDIR"
if [[ -f ${KPORT:-}/compiler-pin ]]; then cat "$KPORT/compiler-pin" > compiler-pin
else echo "${COMPILER_PIN:-$(sha256sum "$LASER" | cut -d' ' -f1)}" > compiler-pin; fi
if [[ ${1:-check} != build ]]; then
    cd "${RUST_TREE:?}/game"
    cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
    mapfile -t libs < <(python3 "$POSE/oracle/libs.py" "$TMPDIR/cargo.jsonl")
    sed -n '/^fn bits(/,/^}/p; /^fn cases(/,/^}/p' core/tests/fallback_contract.rs > "$TMPDIR/cases.rs"
    cp "$POSE/oracle/roots.rs" "$TMPDIR"
    rustc --edition 2021 "$TMPDIR/roots.rs" --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "${libs[@]}" -o "$TMPDIR/roots"
    cd "$TMPDIR"
    ./roots > roots.bin
    if [[ ${1:-check} == check ]]; then
        bash "$POSE/oracle/harvest.sh"
        python3 "$POSE/oracle/replay.py"
        "$LASER" build replay.lsrk --lean --release --target=native64 --emit-abi full --static-lib libreplay.a > full.log
        (cd "$RUST_TREE/game" && POSE_REPLAY_ABI="$TMPDIR/full/replay.rs" rustc --edition 2021 -O "$POSE/oracle/complete.rs" -Lnative="$TMPDIR" -lstatic=replay -o "$TMPDIR/compare")
        ./compare | tee complete.log
    fi
fi
for target in native64 wasm32; do
    "$LASER" verify pose.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build pose.lsrk --target=native64 --release --lean --emit-abi abi --static-lib libpose.a > build.log
"$LASER" build pose.lsrk --target=wasm32 --release --lean -o pose.wasm
case ${1:-check} in
    build) exit 0 ;;
    bench) exec bash "$POSE/oracle/bench.sh" ;;
    check) ;;
    *) echo 'usage: ./check.sh [build|bench]' >&2; exit 2 ;;
esac
"$LASER" build replay.lsrk --lean --release --target=wasm32 -o replay.wasm
node "$POSE/oracle/wasm.mjs" | tee wasm.log
bash "$POSE/oracle/world.sh"
python3 "$POSE/oracle/mutate.py" | tee mutations.log
bash "$POSE/oracle/adapter/check.sh"
if [[ -f ${KPORT:-}/compiler-pin ]]; then cmp compiler-pin "$KPORT/compiler-pin"; fi
python3 "$POSE/oracle/evidence.py"
