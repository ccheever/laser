#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/text-tables/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" CLANG_MODULE_CACHE_PATH="$LANE_ROOT/scratch/clang"
src="$LANE_ROOT/laser/examples/exact3/text/tables/oracle"
cd "$TMPDIR"
cat tables.lsrk "$src/bench.lsrk" > bench.lsrk
"$LASER" build bench.lsrk --release --target=native64 --lean --emit-abi timed > bench.log
clang -std=c11 -O3 -ffp-contract=off -c timed/bench.c -o bench.o
flags=(-O --edition=2021 -C panic=abort -C lto=thin -C codegen-units=1 -C strip=symbols)
rustc "${flags[@]}" "$src/bench.rs" --cfg k -C link-arg=bench.o -o timing-k
rustc "${flags[@]}" "$src/bench.rs" \
    --extern exact_text_tables="$CARGO_TARGET_DIR/release/libexact_text_tables.rlib" -o timing-rust
uname -msr
rustc --version
clang --version
uptime
python3 "$src/bench.py"
uptime
