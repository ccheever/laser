#!/bin/bash
set -euo pipefail
source "${LANE_ROOT:?}/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/text/balance"
source oracle/env.sh balance
src=$PWD
bash oracle/workspace.sh balance | tee "$d/reference.log"
mkdir -p "$d/src/bin"
cp oracle/record.rs "$d/src/bin/"
cp oracle/memory.rs "$d/src/"
cat layout.lsrk search.lsrk > "$d/balance.lsrk"
cd "$d"
if [ "${1:-}" != bench ]; then
    python3 "$src/oracle/harvest.py"
    cargo run --offline --locked --release --bin record
    python3 "$src/oracle/embed.py" BALANCE
    gzip -dc "$src/oracle/vectors.bin.gz" | cmp - vectors.bin
    echo '46 search traces including all 3 test functions, 40 seeded jobs and empty greedy' > counts.txt
    cat balance.lsrk "$src/tests.lsrk" vectors.lsrk "$src/oracle/replay.lsrk" > replay.lsrk
    "$LASER" test replay.lsrk --target=native64 --json | tee replay.log
    for target in native64 wasm32; do
        "$LASER" verify balance.lsrk --target="$target" --lean > "$target.verify"
        grep "LEAN CHECKED" "$target.verify"
    done
    "$LASER" build replay.lsrk --target=wasm32 --release --lean -o replay.wasm
    node "$src/oracle/wasm.cjs" replay.wasm | tee wasm.log
fi
"$LASER" build balance.lsrk --target=native64 --release --lean --emit-abi "$K_ABI" --static-lib "$K_ABI/libbalance.a" > native.log
touch src/main.rs
cargo rustc --offline --locked --release --bin balance-oracle -- -Lnative="$K_ABI" -lstatic=balance
"$CARGO_TARGET_DIR/release/balance-oracle" "$@" | tee diff.log
if [ "${1:-}" = bench ]; then
    cargo rustc --offline --locked --release --bin balance-oracle -- --cfg meter -Aunreachable_code -Lnative="$K_ABI" -lstatic=balance
    "$CARGO_TARGET_DIR/release/balance-oracle" bench
    exit
fi
python3 "$src/oracle/mutate.py" | tee mutations.log
bash "$src/oracle/integrate.sh" | tee integration.log
python3 "$src/oracle/evidence.py" "$src"
