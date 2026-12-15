#!/bin/bash
set -euo pipefail
export E="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-check} != build ]]; then
    export RUST_TREE="$(realpath "${RUST_TREE:?}")"
fi
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/events.XXXXXXXX")"
echo "events scratch $TMPDIR"
cd "$TMPDIR"
( cd "$E/.."; xargs cat < base/join; cd events; xargs cat < join ) > events.lsrk
for target in native64 wasm32; do
    "$LASER" verify events.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build events.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libevents.a >build.log
"$LASER" build events.lsrk --lean --release --target=wasm32 -o events.wasm
[[ ${1:-check} == build ]] && exit 0
export EVENTS_ABI="$TMPDIR/abi/events.rs"
cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-core --message-format=json >"$TMPDIR/cargo.jsonl"
mapfile -t libs < <(python3 -c 'import json,sys,os
for d in sorted({os.path.dirname(f) for j in map(json.loads,sys.stdin) for f in j.get("filenames",[])}):
    print("-Ldependency="+d)' <"$TMPDIR/cargo.jsonl")
compile_oracle() {
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
        "${libs[@]}" "$@"
}
cp "$E/oracle/topics.rs" "$TMPDIR"
sed 's@^//!@//@' core/tests/development_delivery.rs >"$TMPDIR/delivery.rs"
compile_oracle --test "$TMPDIR/topics.rs" -o "$TMPDIR/topics"
cd "$TMPDIR"
./topics --nocapture --test-threads=1 >topics.log
python3 "$E/oracle/check.py"
