#!/bin/bash
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/game-audio}/lane-env.sh"
set -euo pipefail
cd "$(dirname "$0")"
export S="$LANE_ROOT/scratch/audio" R="$LANE_ROOT/rust/game/audio"
export TMPDIR="$S" K_BINDINGS="$S/abi/audio.rs" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$S/bin"
ln -sf "$(command -v llvm-ar)" "$S/bin/ar"
ln -sf "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld/wasm-ld" "$S/bin/wasm-ld"
ln -sf wasm-ld "$S/bin/wasm-ld-21"
export PATH="$PWD/oracle:$S/bin:$PATH"
source oracle/prepare.sh
cat "$S/expand.lsrk" "$S/definitions.lsrk" $(cat modules) >"$S/audio.lsrk"
"$LASER" verify "$S/audio.lsrk" --lean --json > "$S/lean.json"
"$LASER" build "$S/audio.lsrk" --lean --release --target=native64 --emit-abi "$S/abi" --static-lib "$S/libaudio.a" >"$S/build.log"
(cd "$R"; cargo build --offline --locked --release -p exact-game-audio)
deps=()
for d in "$CARGO_TARGET_DIR"/release/build/*/*/out; do deps+=(-L "dependency=$d"); done
for dep in core audio; do
  files=("$CARGO_TARGET_DIR"/release/build/exact-game-"$dep"/*/out/libexact_game_"$dep"-*.rlib)
  deps+=(--extern "exact_game_$dep=${files[0]}")
done
cp oracle/{main,vectors}.rs "$S/"
mkdir -p "$S/adapter"
cp oracle/adapter/reverse.rs "$S/adapter/"
cp "$R/tests/common/stream.rs" "$S/stream.rs"
driver="$S/main.rs"
(cd "$R"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$driver" -L "native=$S" -l static=audio -o "$S/oracle")
if [[ ${1-} == bench ]]; then
  "$S/oracle" bench
  exit
fi
"$S/oracle" > "$S/vectors.lsrk"
cat "$S/audio.lsrk" oracle/replay.lsrk "$S/vectors.lsrk" >"$S/suite.lsrk"
"$LASER" test "$S/suite.lsrk" | tee "$S/test.log"
cat "$S/suite.lsrk" "$S/fixed.lsrk" oracle/digest.lsrk >"$S/examples.lsrk"
"$LASER" build "$S/examples.lsrk" --lean --release --target=wasm32 --wasm-ld-arg -zstack-size=8388608 -o "$S/suite.wasm"
node oracle/wasm.mjs | tee "$S/wasm.log"
bash oracle/adapter/run.sh
bash oracle/harvest.sh
python3 oracle/check.py
