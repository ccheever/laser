#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/engine-core-lead/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch"
src="$LANE_ROOT/laser/examples/exact3/engine/core"
out=$(mktemp -d "$TMPDIR/lead.XXXXXX")
echo "$out"
cd "$LANE_ROOT/rust"
cargo build --offline --locked --release -p exact-core
compiler=$(rustup which rustc)
cd "$out"
cat "$src"/{types,lead/types_tests,lead/window2d,lead/window_storage,lead/window2d_tests,oracle/window_trace,oracle/native}.lsrk > core.lsrk
cat "$src"/{types,lead/types_tests,lead/window2d,oracle/window_trace,oracle/wasm}.lsrk |
    sed 's/Arena\[u64\]/Slice[u64]/g' > portable.lsrk
"$LASER" test core.lsrk --target=native64 --json
for target in native64 wasm32; do
    unit=core.lsrk
    if [[ $target == wasm32 ]]; then unit=portable.lsrk; fi
    "$LASER" verify "$unit" --target="$target" --lean --json > "$target.json"
    python3 - "$target" <<'PY'
import json,sys
v=json.load(open(sys.argv[1]+'.json'))
assert v['ok'] and v['lean_certify_ok']
print(sys.argv[1],v['lean_approved_sites'],'of',v['lean_total_sites'],'approved')
PY
done
"$LASER" build core.lsrk --target=native64 --release --lean --emit-abi native > build.log
"$LASER" build portable.lsrk --target=wasm32 --release --lean -o core.wasm
clang -std=c11 -O3 -ffp-contract=off -c native/core.c -o core.o
CORE_BINDINGS="$out/native/core.rs" "$compiler" --edition 2021 -C opt-level=3 -C panic=abort \
    --extern exact_core="$CARGO_TARGET_DIR/release/libexact_core.rlib" \
    -C link-arg="$out/core.o" "$src/oracle/main.rs" -o diff
./diff
node "$src/oracle/wasm.mjs"
sed 's/r0>r1/r0==r1/' core.lsrk > mutant.lsrk
if "$LASER" test mutant.lsrk --target=native64 --json > mutant.log; then
    echo "missed reversed range seed"
    exit 1
fi
grep -E '"failed":[1-9]' mutant.log
