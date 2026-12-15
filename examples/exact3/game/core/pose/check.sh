#!/bin/bash
set -euo pipefail
export POSE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/pose.XXXXXXXX")" PYTHONDONTWRITEBYTECODE=1
echo "$TMPDIR"
export CARGO_PROFILE_DEV_DEBUG=0
cd "$POSE"
python3 oracle/project.py | cmp math.lsrk -
cat ../types.lsrk ../vendor/game/data/digest.lsrk $(cat join) > "$TMPDIR/pose.lsrk"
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
    python3 "$POSE/oracle/replay.py"
fi
for target in native64 wasm32; do
    "$LASER" verify pose.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build pose.lsrk --target=native64 --release --lean --emit-abi abi --static-lib libpose.a > build.log
"$LASER" build pose.lsrk --target=wasm32 --release --lean -o pose.wasm
if [[ ${1:-check} != build ]]; then python3 "$POSE/oracle/evidence.py"; fi
