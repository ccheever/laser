#!/usr/bin/env bash
set -euo pipefail
export Q="$(cd "$(dirname "$0")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/queue.XXXXXXXX")" PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-check} != build ]]; then export RUST_TREE="$(realpath "${RUST_TREE:?}")"; fi
echo "Queue scratch $TMPDIR"
cd "$TMPDIR"
(cd "$Q"; xargs cat <join) >queue.lsrk
for target in native64 wasm32; do
    "$LASER" verify queue.lsrk --lean --target="$target" --json >"$target.json"
done
"$LASER" build queue.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libqueue.a >build.log
"$LASER" build queue.lsrk --lean --release --target=wasm32 -o queue.wasm
[[ ${1:-check} != build ]] || exit 0
cd "$RUST_TREE/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/libs"
mapfile -t libs < <(python3 -c 'import json,sys,os
for d in sorted({os.path.dirname(f) for j in map(json.loads,sys.stdin) for f in j.get("filenames",[])}):
    print("-Ldependency="+d)' < "$TMPDIR/libs")
rustc --edition 2021 "$Q/oracle/guards.rs" "${libs[@]}" \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" -o "$TMPDIR/guards"
cd "$TMPDIR"
./guards >guards.txt
cmp guards.txt "$Q/oracle/guards.txt"
cp queue.lsrk tests.lsrk
python3 "$Q/oracle/replay.py" | sed -E 's@^  @\t\t@;s@^ @\t@' >>tests.lsrk
"$LASER" test tests.lsrk | tee tests.log
python3 "$Q/oracle/evidence.py"
