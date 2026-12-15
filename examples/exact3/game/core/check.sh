#!/bin/bash
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/game-core-lead}/lane-env.sh"
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" PATH="$HOME/.bun-1.4.5/bin:$PATH"
g="$LANE_ROOT/laser/examples/exact3/game/core"
out=$(mktemp -d "$TMPDIR/core.XXXXXXXX")
echo "Results in $out"
cd "$g"
cat "$KPORT/exact3-pin" > "$out/exact3-pin"
mapfile -t parts < base/join
cat "${parts[@]}" oracle/base/growth.lsrk > "$out/gc.lsrk"

build_native() {
    cd "$out"
    "$LASER" build gc.lsrk --lean --release --target=native64 \
        --emit-abi abi --static-lib libgc.a > build.log
    head -3 build.log
    cd "$LANE_ROOT/rust/game"
    mapfile -t libs < "$out/libs"
    GC_ABI="$out/abi/gc.rs" rustc --edition 2021 -O -C overflow-checks=yes \
        -C codegen-units=1 --cfg with_k \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
        "${libs[@]}" -Lnative="$out" -lstatic=gc "$g/oracle/base/reference.rs" -o "$out/oracle"
    cd "$out"
}

case ${1:-check} in
    bench)
        bash "$g/oracle/base/record.sh" "$out" bench
        build_native
        python3 "$g/oracle/base/measure.py" roll
        cat roll.csv
        exit 0 ;;
    check) ;;
    *) echo "usage: ./check.sh [bench]" >&2; exit 2 ;;
esac

bash oracle/base/harvest.sh "$out"
bash oracle/base/record.sh "$out"
cat "$KPORT/compiler-pin" > "$out/compiler-pin"
cat "$out/gc.lsrk" base/{roll_at,shared_tests,chance_tests,section_tests}.lsrk \
    oracle/base/blocks.lsrk > "$out/tests.lsrk"
cd "$out"
python3 "$g/oracle/base/replay.py" | tee replay.log
python3 "$g/oracle/base/small.py"
"$LASER" test tests.lsrk --target=native64 | tee tests.log
python3 "$g/oracle/base/mutate.py" | tee mutations.log
for target in native64 wasm32; do
    "$LASER" verify gc.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" verify tests.lsrk --lean --target=native64 --json > tests.json
build_native
./oracle > native.txt
cmp reference.txt native.txt
bash "$g/oracle/adapter/test.sh" "$out"
"$LASER" build gc.lsrk --lean --release --target=wasm32 -o gc.wasm
node "$g/oracle/base/wasm.mjs" | tee wasm.log
cmp compiler-pin "$KPORT/compiler-pin"
cmp exact3-pin "$KPORT/exact3-pin"
python3 "$g/oracle/base/evidence.py"
