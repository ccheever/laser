#!/bin/bash
source /Users/ccheever/k-port/lanes/game-math/lane-env.sh
set -euo pipefail
export O="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch/" PYTHONDONTWRITEBYTECODE=1
here="$LANE_ROOT/laser/examples/exact3/game/math"
mkdir -p "$O"
export GM_PIN="$(cat "$KPORT/compiler-pin")"
if [[ ${1:-} != bench ]]; then
    cd "$LANE_ROOT/rust/game"
    cargo test --offline --locked -p exact-game-math 2>&1 | tee "$O/reference-dev.log"
    cargo test --offline --locked --release -p exact-game-math 2>&1 | tee "$O/reference-release.log"
fi
source "$here/oracle/prepare.sh"
source "$here/oracle/adapter/tokens.sh"
source "$here/oracle/build.sh"
build_native() {
    "$LASER" build math.lsrk --target=native64 --lean --release --emit-abi native > native.log
    clang -O3 -std=c11 -ffp-contract=off -c native/math.c -o math.o
}
if [[ ${1:-} == bench ]]; then
    build_native
    compile_oracle bench -C link-arg="$O/math.o"
    python3 "$here/oracle/bench.py" | tee bench.log
    exit
fi
python3 "$here/oracle/replay.py" | tee replay.log
cat suite.lsrk > legacy.lsrk
python3 "$here/tests/blocks.py" >> legacy.lsrk
"$LASER" test legacy.lsrk --target=native64 --json | tee legacy.log
python3 "$here/oracle/mutate.py" | tee mutations.log
for target in native64 wasm32; do
    "$LASER" verify core.lsrk --lean --target="$target" --json > "core-$target.json"
    "$LASER" verify math.lsrk --lean --target="$target" --json > "$target.json"
done
build_native
"$LASER" build math.lsrk --target=wasm32 --lean --release -o math.wasm
compile_oracle diff -C link-arg="$O/math.o"
./diff | tee differential.log
node "$here/oracle/wasm.mjs" | tee wasm.log
bash "$here/oracle/exhaustive.sh" | tee exhaustive.log
bash "$here/oracle/adapter/run.sh" 2>&1 | tee integrated.log
test "$GM_PIN" = "$(cat "$KPORT/compiler-pin")"
python3 "$here/oracle/evidence.py"
