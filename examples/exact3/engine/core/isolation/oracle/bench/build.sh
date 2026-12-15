#!/usr/bin/env bash
# Build bench.rs twice as an example of exact-core in scratch copies of the
# Rust tree, so both builds take the workspace's release profile (thin LTO,
# one codegen unit, panic=abort) and its layout driver: `stock` over the
# unmodified crate, `kbench` over the K adapter with an uninstrumented
# bridge of the current isolation sources.
set -euo pipefail
source $LANE_ROOT/lane-env.sh
CORE=$LANE_ROOT/laser/examples/exact3/engine/core
D=$LANE_ROOT/scratch/isolation-bench
mkdir -p $D/k
cd $D/k
python3 - <<PY
import sys; sys.path.insert(0,"$CORE/oracle")
from join import join, sources
from pathlib import Path
Path("unit.lsrk").write_text(join(["types"]+sources("isolation")))
PY
$LASER build unit.lsrk --release --target=native64 --emit-abi native > build.log 2>&1
export BRIDGE=$D/k CORE_RUSTC="$(rustup which rustc)"
printf '#![no_std]\ninclude!("native/unit.rs");\n' > core_k.rs
clang -std=c11 -O3 -ffp-contract=off -c native/unit.c -o bridge.o
rm -f libbridge.a; ar rcs libbridge.a bridge.o
"$CORE_RUSTC" --edition 2021 --crate-name core_k --crate-type rlib -C opt-level=3 -L native=. -l static=bridge core_k.rs
for build in stock k; do
    rm -rf $D/$build-ws; mkdir $D/$build-ws
    rsync -a --exclude target $LANE_ROOT/rust/ $D/$build-ws/
    cp $CORE/isolation/oracle/bench/bench.rs $D/$build-ws/engine/core/examples/isolation_bench.rs
done
(cd $D/k-ws/.. && mkdir -p kroot && cd kroot && rm -rf workspace && ln -s $D/k-ws workspace && python3 $CORE/isolation/oracle/adapter/setup.py)
(cd $D/stock-ws && CARGO_TARGET_DIR=$D/stock-target cargo build --offline --locked --release -p exact-core --example isolation_bench)
(cd $D/k-ws && RUSTC="$CORE/oracle/adapter/rustc.sh" CARGO_TARGET_DIR=$D/k-target cargo build --offline --locked --release -p exact-core --example isolation_bench)
cp $D/stock-target/release/examples/isolation_bench $D/stock
cp $D/k-target/release/examples/isolation_bench $D/kbench
echo built $D/stock $D/kbench
