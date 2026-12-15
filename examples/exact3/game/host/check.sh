#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/game-host/lane-env.sh
set -euo pipefail
here="$LANE_ROOT/laser/examples/exact3/game/host"
work="$LANE_ROOT/scratch"
export TMPDIR="$work"
cd "$here"
cat vendor/base/text.lsrk types.lsrk placement.lsrk view.lsrk scale.lsrk anchors.lsrk bytes.lsrk queue.lsrk record.lsrk interface.lsrk > "$work/api.lsrk"
cp "$work/api.lsrk" "$work/host.lsrk"
cat tests/*.lsrk >> "$work/host.lsrk"
cat "$work/api.lsrk" oracle/{geometry,queue,record}.lsrk > "$work/comparison.lsrk"
cat "$work/api.lsrk" oracle/{ledger,replay,player}.lsrk > "$work/replay.lsrk"
cd "$work"
bash "$here/oracle/harvest.sh"
bash "$here/oracle/answer.sh" | tee answers.log
python3 "$here/oracle/pack.py" | tee pack.log
cat replay.lsrk embedded.lsrk > vectors.lsrk
"$LASER" test vectors.lsrk --target=native64 | tee vectors.log
cat vectors.lsrk "$here"/tests/*.lsrk > suite.lsrk
"$LASER" test host.lsrk --target=native64
for target in native64 wasm32; do
    "$LASER" verify suite.lsrk --target=$target --lean --json > "$target.json"
done
"$LASER" build suite.lsrk --lean --target=native64 --release --emit-abi abi --static-lib libtests.a > native.log
head -3 native.log
exports=()
while read -r name; do exports+=(--wasm-export "laser_$name"); done < <(sed -nE 's/^pub fn (test_[^(]+).*/\1/p' suite.lsrk)
"$LASER" build suite.lsrk --lean --target=wasm32 --release --wasm-ld-arg -z --wasm-ld-arg stack-size=4194304 "${exports[@]}" -o host.wasm
node "$here/oracle/run.mjs" "${#exports[@]}"
"$LASER" build api.lsrk --release --lean --target=native64 --emit-abi kapi --static-lib libapi.a > apilog
"$LASER" build comparison.lsrk --lean --target=native64 --release --emit-abi compare --static-lib libhost.a > compare.log
head -3 compare.log
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked --release -p exact-game-host
deps="$CARGO_TARGET_DIR/release"
gpu=$(find "$deps" -name 'libexact_gpu_device-*.rlib' -print -quit)
GH_BINDINGS="$work/compare/comparison.rs" rustc --edition 2021 -O -C overflow-checks=yes \
    -L "dependency=$(dirname "$gpu")" --extern "exact_gpu_device=$gpu" \
    --extern "exact_game_host=$deps/libexact_game_host.rlib" -L "native=$work" -l static=host \
    "$here/oracle/check.rs" -o "$work/diff"
"$work/diff"
