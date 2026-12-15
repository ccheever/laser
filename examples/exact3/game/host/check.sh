#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/game-host/lane-env.sh
set -euo pipefail
here="$LANE_ROOT/laser/examples/exact3/game/host"
work="$LANE_ROOT/scratch"
export TMPDIR="$work"
cd "$here"
cat placement.lsrk view.lsrk scale.lsrk anchors.lsrk > "$work/host.lsrk"
cat oracle/*.lsrk tests/*.lsrk >> "$work/host.lsrk"
cd "$work"
"$LASER" test host.lsrk --target=native64
for target in native64 wasm32; do
    "$LASER" verify host.lsrk --target=$target --lean --json > "$target.json"
done
"$LASER" build host.lsrk --lean --target=native64 --release --emit-abi abi --static-lib libhost.a > native.log
head -3 native.log
exports=()
while read -r name; do exports+=(--wasm-export "laser_$name"); done < <(sed -nE 's/^pub fn (test_gh_[^(]+).*/\1/p' host.lsrk)
"$LASER" build host.lsrk --lean --target=wasm32 --release "${exports[@]}" -o host.wasm
node "$here/oracle/run.mjs" "${#exports[@]}"
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked --release -p exact-game-host
deps="$CARGO_TARGET_DIR/release"
gpu=$(find "$deps" -name 'libexact_gpu_device-*.rlib' -print -quit)
GH_BINDINGS="$work/abi/host.rs" rustc --edition 2021 -O -C overflow-checks=yes \
    -L "dependency=$(dirname "$gpu")" --extern "exact_gpu_device=$gpu" \
    --extern "exact_game_host=$deps/libexact_game_host.rlib" -L "native=$work" -l static=host \
    "$here/oracle/check.rs" -o "$work/diff"
"$work/diff"
