#!/usr/bin/env bash
# Build bench.rs over the K adapter: current protocol sources, an uninstrumented bridge,
# exact-core --release through the adapter's rustc wrapper.
set -euo pipefail
source $LANE_ROOT/lane-env.sh
CORE=$LANE_ROOT/laser/examples/exact3/engine/core
D=$LANE_ROOT/scratch/protocol-bench/k
mkdir -p $D && cd $D
python3 - <<PY
import sys; sys.path.insert(0,"$CORE/oracle"); sys.path.insert(0,"$CORE/protocol/oracle")
from join import join, sources
import harvest
from pathlib import Path
Path("unit.lsrk").write_text(join(["types"]+harvest.dependencies+sources("protocol")))
PY
$LASER build unit.lsrk --release --target=native64 --emit-abi native > build.log 2>&1
export BRIDGE=$D CORE_RUSTC="$(rustup which rustc)"
printf '#![no_std]\ninclude!("native/unit.rs");\n' > core_k.rs
clang -std=c11 -O3 -ffp-contract=off -c native/unit.c -o bridge.o
rm -f libbridge.a; ar rcs libbridge.a bridge.o
"$CORE_RUSTC" --edition 2021 --crate-name core_k --crate-type rlib -C opt-level=3 -L native=. -l static=bridge core_k.rs
rm -rf workspace; mkdir workspace
cp -a $LANE_ROOT/rust/. workspace/
python3 $CORE/protocol/oracle/adapter/setup.py
export RUSTC="$CORE/oracle/adapter/rustc.sh" CARGO_TARGET_DIR=$D/target
(cd workspace && cargo build --offline --locked --release -p exact-core --message-format=json > $D/cargo.json)
LIB=$(python3 -c "
import json
for l in open('$D/cargo.json'):
    m=json.loads(l)
    if m.get('reason')=='compiler-artifact' and m['target']['name']=='exact_core':
        print([f for f in m['filenames'] if f.endswith('.rlib')][0])")
"$CORE_RUSTC" --edition 2021 -C opt-level=3 -C panic=abort --extern exact_core=$LIB -L dependency=$D/target/release/deps -L dependency=$D -L native=$D $CORE/protocol/oracle/bench/bench.rs -o kbench
echo built $D/kbench
# The stock build, the same flags over the unmodified crate's release rlib:
#   rustc --edition 2021 -C opt-level=3 -C panic=abort \
#     --extern exact_core=$CARGO_TARGET_DIR/release/libexact_core.rlib \
#     -L dependency=$CARGO_TARGET_DIR/release/deps bench.rs -o stock
# Runs: stock > stock-1.txt; kbench > k-1.txt; stock > stock-2.txt; kbench > k-2.txt
