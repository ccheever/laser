source /home/ccheever/k-port/lanes/api-small/lane-env.sh
set -eu
d="$LANE_ROOT/scratch/sv"
export TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$d"
cat json.lsrk writer.lsrk evidence.lsrk names.lsrk walk.lsrk receipt.lsrk game.lsrk session.lsrk >"$d/sv.lsrk"
cat "$d/sv.lsrk" expect.lsrk codec_tests.lsrk receipt_tests.lsrk receipt_more.lsrk quadrants.lsrk scope_tests.lsrk >"$d/tests.lsrk"
cp oracle/seeds.json "$d/"
cp oracle/{Cargo.toml,Cargo.lock,*.rs,*.py,wasm.js} "$d/"
cd "$d"
src=sv.lsrk
python3 cases.py >cases.jsonl
for target in native64 wasm32; do
    "$LASER" verify "$src" --target="$target" --lean >"verify-$target.log"
    grep 'LEAN CHECKED' "verify-$target.log"
done
"$LASER" build "$src" --release --lean --target=native64 --emit-abi . --static-lib libsv.a > build.log
grep 'CheckIr sites approved' build.log
cargo rustc --release --offline --locked -- -L "$d" -l static=sv
"$CARGO_TARGET_DIR/release/sv-oracle" <cases.jsonl >answers.jsonl
"$LASER" build "$src" --release --lean --target=wasm32 -o sv.wasm
node wasm.js
"$LASER" test tests.lsrk --target=native64
