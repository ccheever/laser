#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
source oracle/env.sh balance
export PYTHONDONTWRITEBYTECODE=1
if [ "${1:-}" != k-only ]; then
    : "${RUST_TREE:?}"
    rustc -Vv | tee "$d/rustc.log"
    cargo -V | tee "$d/cargo.log"
    bash oracle/workspace.sh balance | tee "$d/reference.log"
    mkdir -p "$d/src/bin"
    cp oracle/record.rs "$d/src/bin/"
    cp oracle/memory.rs "$d/src/"
fi
cp shared/balance.lsrk oracle/client.lsrk "$d/"
cd "$d"
if [ "${1:-}" != bench ]; then
    if [ "${1:-}" != k-only ]; then
        python3 "$src/oracle/harvest.py"
        cargo run --offline --locked --release --bin record
        python3 "$src/oracle/embed.py" BALANCE
        gzip -dc "$src/oracle/vectors.bin.gz" | cmp - vectors.bin
        cmp "$src/oracle/vectors.lsrk" vectors.lsrk
    fi
    cat balance.lsrk "$src/tests.lsrk" "$src/oracle/vectors.lsrk" "$src/oracle/replay.lsrk" > replay.lsrk
    "$LASER" test replay.lsrk client.lsrk --target=native64 --json | tee replay.log
    for target in native64 wasm32; do
        "$LASER" verify balance.lsrk --target="$target" --lean > "$target.verify"
        grep "LEAN CHECKED" "$target.verify"
    done
    for unit in replay client; do
        "$LASER" build "$unit.lsrk" --target=wasm32 --release --lean -o "$unit.wasm" > "$unit.build"
        node "$src/oracle/wasm.cjs" "$unit.wasm"
    done | tee wasm.log
    python3 "$src/oracle/results.py" replay.lsrk client.lsrk
fi
"$LASER" build balance.lsrk --target=native64 --release --lean --emit-abi "$K_ABI" --static-lib "$K_ABI/libbalance.a" > native.log
if [ "${1:-}" = k-only ]; then exit 0; fi
touch src/main.rs
cargo rustc --offline --locked --release --bin balance-oracle -- -Lnative="$K_ABI" -lstatic=balance
"$CARGO_TARGET_DIR/release/balance-oracle" "$@" | tee diff.log
if [ "${1:-}" = bench ]; then
    cargo rustc --offline --locked --release --bin balance-oracle -- --cfg meter -Aunreachable_code -Lnative="$K_ABI" -lstatic=balance
    "$CARGO_TARGET_DIR/release/balance-oracle" bench
    exit
fi
python3 "$src/oracle/sweep.py" | tee mutations.log
bash "$src/oracle/integrate.sh" | tee integration.log
python3 "$src/oracle/reach.py" balance | tee reach.log
python3 "$src/oracle/evidence.py" "$src"
