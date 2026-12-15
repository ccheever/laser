#!/bin/bash
set -euo pipefail
export VIEWS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/views.XXXXXXXX")" PYTHONDONTWRITEBYTECODE=1
echo "$TMPDIR"
if [[ ${1:-check} != build ]]; then export RUST_TREE="$(realpath "${RUST_TREE:?}")"; fi
cd "$VIEWS"
mapfile -t parts < join
cat ../types.lsrk "${parts[@]}" > "$TMPDIR/views.lsrk"
cd "$TMPDIR"
for target in native64 wasm32; do
    "$LASER" verify views.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build views.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libviews.a > build.log
"$LASER" build views.lsrk --lean --release --target=wasm32 -o views.wasm
if [[ ${1:-check} == build ]]; then exit; fi
cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
mapfile -t libs < <(python3 "$VIEWS/oracle/libs.py" "$TMPDIR/cargo.jsonl")
{ echo '{'; sed -nE 's/.*assert_eq!\(pixels\(([^)]*)\),.*/pixels(\1);/p' core/tests/render.rs; echo '}'; } > "$TMPDIR/sizes.rs"
test "$(grep -c ^pixels "$TMPDIR/sizes.rs")" = 3
rustc --edition 2021 -O -C overflow-checks=yes "$VIEWS/oracle/record.rs" \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" -o "$TMPDIR/record"
cd "$TMPDIR"
./record > vectors
if [[ ${1:-check} == record ]]; then cp vectors "$VIEWS/oracle/vectors"; fi
cmp vectors "$VIEWS/oracle/vectors"
cat views.lsrk "$VIEWS/oracle/replay.lsrk" > tests.lsrk
python3 "$VIEWS/oracle/replay.py" vectors >> tests.lsrk
"$LASER" test tests.lsrk | tee tests.log
python3 "$VIEWS/oracle/evidence.py"
