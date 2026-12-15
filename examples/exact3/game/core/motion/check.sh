#!/usr/bin/env bash
set -euo pipefail
export here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(realpath "$CARGO_TARGET_DIR") LASER_CACHE_DIR=$(realpath "$LASER_CACHE_DIR")
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/motion.XXXXXXXX") PYTHONDONTWRITEBYTECODE=1
echo "Results in $TMPDIR"
export compiler_pin=${COMPILER_PIN:-$(cat "$KPORT/compiler-pin")}
cd "$here"
cat ../vendor/game/data/text.lsrk vendor/math/{types,shader_fns,shaders/expand}.lsrk oracle/expand.lsrk > "$TMPDIR/expand.lsrk"
(cd "$TMPDIR"
 "$LASER" build expand.lsrk --lean --release --target=wasm32 -o expand.wasm
 node "$here/oracle/expand.mjs"
 cmp sampling.lsrk "$here/sampling.lsrk")
mapfile -t parts < join
cat "${parts[@]}" > "$TMPDIR/motion.lsrk"
cd "$TMPDIR"
for t in native64 wasm32; do
    "$LASER" verify motion.lsrk --lean --target="$t" --json > "$t.json"
done
"$LASER" build motion.lsrk --lean --release --emit-abi abi --static-lib libmotion.a
"$LASER" build motion.lsrk --lean --release --target=wasm32 -o motion.wasm
if [[ ${1:-} == build ]]; then exit 0; fi
cd "${RUST_TREE:?}/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
mapfile -t libs < <(python3 -c 'import json,sys,os; print(*sorted({"-Ldependency="+os.path.dirname(p) for a in map(json.loads,sys.stdin) for p in a.get("filenames",[])}),sep="\n")' < "$TMPDIR/cargo.jsonl")
sed -n '/^use /,/^fn track_at_gives/{ /^#\[test\]/d; /^fn track_at_gives/d; p; }' core/tests/sampling.rs > "$TMPDIR/inputs.rs"
cp "$here/oracle/record.rs" "$TMPDIR"
rustc --edition 2021 -Awarnings --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    "${libs[@]}" "$TMPDIR/record.rs" -o "$TMPDIR/record"
cd "$TMPDIR"
./record
if [[ ${1:-} == bench ]]; then
    cd "$RUST_TREE/game"
    cargo build --offline --locked --release -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
    mapfile -t libs < <(python3 -c 'import json,sys,os; print(*sorted({"-Ldependency="+os.path.dirname(p) for a in map(json.loads,sys.stdin) for p in a.get("filenames",[])}),sep="\n")' < "$TMPDIR/cargo.jsonl")
    MOTION_ABI="$TMPDIR/abi/motion.rs" rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" "${libs[@]}" \
        -Lnative="$TMPDIR" -lstatic=motion "$here/oracle/bench.rs" -o "$TMPDIR/bench"
    cd "$TMPDIR"
    exec python3 "$here/oracle/bench.py"
fi
python3 "$here/oracle/replay.py" | tee replay.log
node "$here/oracle/wasm.mjs" | tee wasm.log
python3 "$here/oracle/mutate.py" | tee mutations.log
python3 "$here/oracle/evidence.py"
