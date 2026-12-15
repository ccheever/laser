set -eu
source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/js/admit"
cat report.lsrk predicates.lsrk > "$TMPDIR/slice.lsrk"
cp oracle/predicates.rs "$TMPDIR/"
cd "$TMPDIR"
"$LASER" test slice.lsrk
"$LASER" build slice.lsrk --lean --release --target=native64 --emit-abi thin
"$LASER" build slice.lsrk --lean --release --target=wasm32
node -e 'const e=new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync("slice.wasm"))).exports; if(e.laser_test_ja_unwrapped_trap(1000)||new Uint8Array(e.memory.buffer)[1000]!==1) process.exit(1)'
clang -std=c11 -ffp-contract=off -O3 -c thin/slice.c
"$(cd "$LANE_ROOT/rust" && rustup which rustc)" -C panic=abort -C lto=thin -O --edition 2021 predicates.rs --extern exact_js_admit="$CARGO_TARGET_DIR/release/libexact_js_admit.rlib" -C link-arg=slice.o
./predicates
sed 's/traps == 0/traps <= 1/' slice.lsrk > mutant.lsrk
if "$LASER" test mutant.lsrk > neg.log 2>&1; then exit 1; fi
cat neg.log
