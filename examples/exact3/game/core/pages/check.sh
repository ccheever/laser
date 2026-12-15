#!/usr/bin/env bash
set -euo pipefail
g=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(realpath "$CARGO_TARGET_DIR") LASER_CACHE_DIR=$(realpath "$LASER_CACHE_DIR")
export LASER=$(command -v "$LASER") LASER_LEAN_CHECK=$(command -v "$LASER_LEAN_CHECK")
export PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-check} != build ]]; then export RUST_TREE=$(realpath "${RUST_TREE:?}"); fi
w=$(mktemp -d "$CARGO_TARGET_DIR/pages.XXXXXXXX")
export TMPDIR="$w"
echo "Results in $w"
cd "$g/.."
mapfile -t base < base/join
cat "${base[@]}" > "$w/pages.lsrk"
cd "$g"
mapfile -t parts < join
cat "${parts[@]}" >> "$w/pages.lsrk"
cd "$w"
for target in native64 wasm32; do
    "$LASER" verify pages.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build pages.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libpages.a > build.log
"$LASER" build pages.lsrk --release --lean --target=wasm32 -o pages.wasm
if [[ ${1:-check} == build ]]; then exit 0; fi
cd "$RUST_TREE/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$w/cargo.jsonl"
mapfile -t libs < <(python3 "$g/oracle/deps.py" "$w/cargo.jsonl")
cd "$w"
python3 "$g/oracle/registration.py" "$RUST_TREE/game/core/tests/paged/registration.rs"
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 "${libs[@]}" \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$w/registration.rs" -o "$w/record"
cd "$w"
./record > registration.txt
python3 "$g/oracle/generate.py" > vectors.lsrk
cat pages.lsrk vectors.lsrk > tests.lsrk
"$LASER" test tests.lsrk | tee tests.log
sed '/gc_pages_has(ids: .*id:):/s/): return i$/): return declared.len/' tests.lsrk > skipped.lsrk
if "$LASER" test skipped.lsrk > mutation.log 2>&1; then exit 1; fi
grep 'test_gc_pages_validation_' mutation.log
python3 "$g/oracle/evidence.py" "$g"
