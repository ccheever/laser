#!/bin/bash
source /Users/ccheever/k-port/lanes/game-math/lane-env.sh
set -euo pipefail
export O="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch/"
here="$LANE_ROOT/laser/examples/exact3/game/math/oracle/adapter"
cd "$LANE_ROOT/rust/game"
rustc --edition 2021 -O "$here/text.rs" -C link-arg="$O/math.o" -o "$O/materialize"
cd "$O"
./materialize
python3 "$here/prepare.py"
llvm-ar rcs "$O/libgmath.a" "$O/math.o"
export RUSTFLAGS="-L native=$O -l static=gmath"
export CARGO_TARGET_DIR="$O/adapter-target"
cd "$O/integrated/game"
cargo test --offline --locked -p exact-game-math -p exact-game-audio
cargo test --offline --locked --release -p exact-game-math
cargo test --offline --locked --release -p exact-game-math --test bits -- --ignored
