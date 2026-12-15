#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(python3 -c 'import tempfile; print(tempfile.mkdtemp(prefix="camera-target."))')
fi
mkdir -p "$CARGO_TARGET_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
LASER_CACHE_DIR=${LASER_CACHE_DIR:-"$CARGO_TARGET_DIR/laser-cache"}
mkdir -p "$LASER_CACHE_DIR"
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
w=$(mktemp -d "$CARGO_TARGET_DIR/camera.XXXXXXXX")
export CARGO_TARGET_DIR LASER_CACHE_DIR TMPDIR="$w"
echo "$w"
# Vendored base files must equal the newest published snapshot (R13).
python3 ../../base/refresh.py vendor/base | tee "$w/base.txt"
bash join.sh > "$w/camera.lsrk"
for target in native64 wasm32; do
    "$LASER" verify "$w/camera.lsrk" --lean --target="$target" --json > "$w/$target.json"
done
"$LASER" build "$w/camera.lsrk" --lean --release --emit-abi "$w/abi" --static-lib "$w/libcamera.a" > "$w/build.log"
"$LASER" build "$w/camera.lsrk" --lean --release --target=wasm32 --wasm-shim oracle/example.c --wasm-ld-arg -zstack-size=1048576 -o "$w/camera.wasm" > "$w/wasm.log"
clang -O3 -ffp-contract=off -I"$w/abi" oracle/example.c "$w/libcamera.a" -lm -o "$w/camera_digest"
if [[ ${1:-} == build ]]; then exit; fi
export CAM_LIB="$w"
: "${RUST_TREE:?}" "${EXACT3_PIN:?}"
export LASER_PIN="${K_PIN:-${LASER_PIN:?}}"
RUST_TREE=$(cd "$RUST_TREE" && pwd -P)
if [[ ${1:-} == bench ]]; then
    python3 oracle/overlay.py "$w"
    python3 oracle/bench.py "$w"
    exit
fi
(cd "${RUST_TREE:?}/game"; cargo build --offline --locked -p exact-game-camera -p exact-game-render-core --message-format=json) > "$w/cargo.jsonl"
python3 oracle/record.py "$w"
(cd "$RUST_TREE/game"; cargo run --offline --locked --quiet -p exact-game-camera --example camera_digest) > "$w/stock.digest"
"$w/camera_digest" > "$w/k.digest"
cmp "$w/stock.digest" "$w/k.digest"
cmp "$w/rect.tsv" oracle/rect.tsv
cmp "$w/rigs.tsv" oracle/rigs.tsv
cmp "$w/rect.errors" oracle/rect.errors
cmp "$w/rigs.errors" oracle/rigs.errors
cmp "$w/rect.typed" oracle/rect.typed
cmp "$w/rigs.typed" oracle/rigs.typed
cmp "$w/text.tsv" oracle/text.tsv
cmp "$w/digest.tsv" oracle/digest.tsv
cat "$w/camera.lsrk" oracle/rect.lsrk oracle/rigs.lsrk oracle/private.lsrk > "$w/tests.lsrk"
python3 oracle/replay.py >> "$w/tests.lsrk"
"$LASER" test "$w/tests.lsrk" | tee "$w/tests.log"
clang -O3 -ffp-contract=off -I"$w/abi" oracle/digest.c "$w/libcamera.a" -lm -o "$w/digest"
"$w/digest" < oracle/digest.tsv > "$w/results"
cmp "$w/results" oracle/digest.tsv
node oracle/wasm.mjs "$w/camera.wasm" | tee "$w/wasm.rows"
python3 oracle/faults.py
bash oracle/integrate.sh "$w"
python3 oracle/observe.py "$w"
cmp "$w/traces.json" oracle/traces.json
if [[ ${1:-} == audit ]]; then bash oracle/mutate.sh "$w" *.lsrk; fi
python3 oracle/evidence.py
echo "Evidence saved to $w/evidence.json"
