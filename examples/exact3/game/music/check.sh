#!/bin/bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
cd "$(dirname "$0")"
export here="$PWD" dir="$LANE_ROOT/scratch/music-run"
mkdir -p "$dir/bin"
ln -sf "$(command -v llvm-ar)" "$dir/bin/ar"
export TMPDIR="$dir" PATH="$PWD/oracle:$dir/bin:$PATH" LASER_WASM_CC="$PWD/oracle/clang"
export K_BINDINGS="$dir/abi/music.rs"
source oracle/rust.sh >"$dir/harvest.log"
cat "$dir/harvest.log"
src="$dir/music.lsrk"
cat types.lsrk tick.lsrk exm1.lsrk stream.lsrk schedule.lsrk track.lsrk layers.lsrk session.lsrk sine.lsrk clock_tests.lsrk >"$src"
cp "$src" "$dir/replay.lsrk"
python3 oracle/replay.py "$dir/vectors" >>"$dir/replay.lsrk"
cp "$dir/replay.lsrk" "$dir/portable.lsrk"
cat owned.lsrk >>"$dir/replay.lsrk"
cat music_tests.lsrk owned.lsrk >>"$src"
if [[ ${1:-} != bench ]]; then
  "$LASER" test "$dir/replay.lsrk" --target=native64 2>&1 | tee "$dir/replay.log"
  python3 oracle/mutate.py "$dir" "$dir/replay.lsrk" | tee "$dir/mutations.log"
fi
"$LASER" verify "$src" --lean --target=native64 --json >"$dir/verification.json"
"$LASER" build "$src" --lean --release --target=native64 --emit-abi "$dir/abi" --static-lib "$dir/libmusic.a" --json >"$dir/native.json"
driver=main
if [[ ${1:-} == bench ]]; then driver=bench; fi
(cd "$LANE_ROOT/rust/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$here/oracle/$driver.rs" -L "native=$dir" -l static=music -o "$dir/$driver")
if [[ $driver == bench ]]; then /usr/bin/time -l "$dir/bench"; exit; fi
"$dir/main" | tee "$dir/oracle.log"
"$LASER" build "$dir/portable.lsrk" --lean --release --target=wasm32 -o "$dir/music.wasm" --json >"$dir/wasm.json"
node oracle/wasm.mjs "$dir/music.wasm" | tee "$dir/wasm.log"
bash -eu -o pipefail oracle/integrate.sh 2>&1 | tee "$dir/integration.log"
python3 oracle/evidence.py "$dir"
