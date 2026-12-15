#!/bin/bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
export GROUP="$PWD"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
w=$(mktemp -d "$CARGO_TARGET_DIR/content.XXXXXXXX")
export TMPDIR="$(realpath "$w")"
echo "$TMPDIR"
(cd ..; mapfile -t files < base/join; cat "${files[@]}") > "$w/content.lsrk"
mapfile -t files < join
cat "${files[@]}" >> "$w/content.lsrk"
cd "$TMPDIR"
for target in native64 wasm32; do
    "$LASER" verify content.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build content.lsrk --lean --target=native64 --release --emit-abi abi --static-lib libcontent.a > build.log
"$LASER" build content.lsrk --lean --target=wasm32 --release -o content.wasm
if [[ ${1:-} == build ]]; then exit; fi
cd "${RUST_TREE:?}/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/artifacts"
mapfile -t libs < <(python3 -c 'import sys,json,os;print(*sorted({"-Ldependency="+os.path.dirname(f) for l in sys.stdin for f in json.loads(l).get("filenames",[])}),sep="\n")' < "$TMPDIR/artifacts")
rustc --edition 2021 "${libs[@]}" --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$GROUP/oracle/reference.rs" -o "$TMPDIR/reference"
cd "$TMPDIR"
./reference > vectors
python3 "$GROUP/oracle/replay.py"
