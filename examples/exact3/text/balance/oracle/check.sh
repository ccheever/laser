#!/bin/bash
set -eu
source "${LANE_ROOT:?}/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/text/balance"
source oracle/env.sh balance
src=$PWD
bash oracle/workspace.sh balance
cat layout.lsrk search.lsrk tests.lsrk > "$d/balance.lsrk"
cd "$d"
"$LASER" test balance.lsrk --target=native64 --json
for target in native64 wasm32; do
    "$LASER" verify balance.lsrk --target="$target" --lean > "$target.verify"
    grep "LEAN CHECKED" "$target.verify"
done
"$LASER" build balance.lsrk --target=wasm32 --release --lean -o balance.wasm
node "$src/oracle/wasm.cjs" balance.wasm
"$LASER" build balance.lsrk --target=native64 --release --lean --emit-abi "$K_ABI" --static-lib "$K_ABI/libbalance.a" > native.log
touch src/main.rs
cargo rustc --offline --locked --release --bin balance-oracle -- -Lnative="$K_ABI" -lstatic=balance
"$CARGO_TARGET_DIR/release/balance-oracle" "$@"
if [ "${1:-}" = bench ]; then
    cp "$src/oracle/memory.rs" src/
    cargo rustc --offline --locked --release --bin balance-oracle -- --cfg meter -Aunreachable_code -Lnative="$K_ABI" -lstatic=balance
    "$CARGO_TARGET_DIR/release/balance-oracle" bench
fi
