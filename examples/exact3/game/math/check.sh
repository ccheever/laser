#!/bin/bash
source /Users/ccheever/k-port/lanes/game-math/lane-env.sh
set -euo pipefail
export O="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch/" PYTHONDONTWRITEBYTECODE=1
here="$LANE_ROOT/laser/examples/exact3/game/math"
source "$here/oracle/prepare.sh"
source "$here/oracle/adapter/tokens.sh"
source "$here/oracle/build.sh"
python3 "$here/oracle/replay.py" | tee replay.log
for target in native64 wasm32; do
    "$LASER" verify math.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build math.lsrk --target=native64 --lean --release --emit-abi native > native.log
"$LASER" build math.lsrk --target=wasm32 --lean --release -o math.wasm
clang -O3 -std=c11 -ffp-contract=off -c native/math.c -o math.o
compile_oracle diff -C link-arg="$O/math.o"
./diff
node "$here/oracle/wasm.mjs"
