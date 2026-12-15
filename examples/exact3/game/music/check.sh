#!/bin/bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
cd "$(dirname "$0")"
crate=$(basename "$PWD")
dir="$LANE_ROOT/scratch/$crate-run"
mkdir -p "$dir/bin"
ln -sf "$(command -v llvm-ar)" "$dir/bin/ar"
export TMPDIR="$dir" PATH="$PWD/oracle:$dir/bin:$PATH"
src="$dir/$crate.lsrk"
cat types.lsrk tick.lsrk exm1.lsrk stream.lsrk schedule.lsrk track.lsrk layers.lsrk sine.lsrk clock_tests.lsrk music_tests.lsrk >"$src"
"$LASER" test "$src"
"$LASER" verify "$src" --lean --json >"$dir/verification.json"
"$LASER" build "$src" --lean --release --target=native64 --emit-abi "$dir/abi" --static-lib "$dir/lib$crate.a" --json >"$dir/native.json"
export K_BINDINGS="$dir/abi/$crate.rs"
driver="$PWD/oracle/main.rs"
cd "$LANE_ROOT/rust/game"
cargo build --release --locked --offline -p "exact-game-$crate"
deps=()
for d in "$CARGO_TARGET_DIR"/release/build/*/*/out; do deps+=(-L "dependency=$d"); done
for dep in core "$crate"; do
  files=("$CARGO_TARGET_DIR"/release/build/exact-game-"$dep"/*/out/libexact_game_"$dep"-*.rlib)
  deps+=(--extern "exact_game_$dep=${files[0]}")
done
rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$driver" -L "native=$dir" -l "static=$crate" -o "$dir/oracle"
"$dir/oracle"
