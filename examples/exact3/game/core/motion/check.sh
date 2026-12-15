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
mapfile -t parts < join
cat "${parts[@]}" > "$TMPDIR/motion.lsrk"
cd "$TMPDIR"
"$LASER" verify motion.lsrk --lean --json > native.json
"$LASER" build motion.lsrk --lean --release --emit-abi abi --static-lib libmotion.a
"$LASER" build motion.lsrk --lean --release --target=wasm32 -o motion.wasm
if [[ ${1:-} == build ]]; then exit 0; fi
cd "${RUST_TREE:?}/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
mapfile -t libs < <(python3 -c 'import json,sys,os; print(*sorted({"-Ldependency="+os.path.dirname(p) for a in map(json.loads,sys.stdin) for p in a.get("filenames",[])}),sep="\n")' < "$TMPDIR/cargo.jsonl")
sed -n '/^use /,/^const PHASES/p' core/tests/sampling.rs > "$TMPDIR/inputs.rs"
cp "$here/oracle/record.rs" "$TMPDIR"
rustc --edition 2021 -Awarnings --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    "${libs[@]}" "$TMPDIR/record.rs" -o "$TMPDIR/record"
cd "$TMPDIR"
./record
python3 "$here/oracle/replay.py"
