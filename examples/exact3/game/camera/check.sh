#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/camera.XXXXXXXX")"
w="$TMPDIR"
echo "$w"
bash join.sh > "$w/camera.lsrk"
for target in native64 wasm32; do
    "$LASER" verify "$w/camera.lsrk" --lean --target="$target" --json > "$w/$target.json"
done
"$LASER" build "$w/camera.lsrk" --lean --release --emit-abi "$w/abi" --static-lib "$w/libcamera.a" > "$w/build.log"
"$LASER" build "$w/camera.lsrk" --lean --release --target=wasm32 -o "$w/camera.wasm" > "$w/wasm.log"
if [[ ${1:-} == build ]]; then exit; fi
(cd "${RUST_TREE:?}/game"; cargo build --offline --locked -p exact-game-camera --message-format=json) > "$w/cargo.jsonl"
python3 oracle/record.py "$w"
cmp "$w/rect.tsv" oracle/rect.tsv
cmp "$w/rigs.tsv" oracle/rigs.tsv
cat "$w/camera.lsrk" oracle/rect.lsrk oracle/rigs.lsrk > "$w/tests.lsrk"
python3 oracle/replay.py >> "$w/tests.lsrk"
"$LASER" test "$w/tests.lsrk" | tee "$w/tests.log"
sed 's/s.width-i.left-i.right/s.width-i.left+i.right/' "$w/tests.lsrk" > "$w/fault.lsrk"
if "$LASER" test "$w/fault.lsrk" > "$w/fault.log" 2>&1; then exit 1; fi
grep -q test_cam_rect "$w/fault.log"
sed "s/s.lead_hl, snap:/s.half_life, snap:/" "$w/tests.lsrk" > "$w/lead.lsrk"
if "$LASER" test "$w/lead.lsrk" > "$w/lead.log" 2>&1; then exit 1; fi
grep -q "FAIL test_cam_rigs" "$w/lead.log"
python3 oracle/evidence.py
