#!/usr/bin/env bash
set -euo pipefail
src="$CORE"
export BRIDGE="$PWD"
CORE_RUSTC=$(cd "$RUST_TREE" && rustup which rustc)
export CORE_RUSTC
cp -a "$RUST_TREE" workspace
python3 "$src/oracle/adapter/setup.py"
for dir in engine/core/tests engine/core-eval engine/core-layout engine/core-plan engine/core-http engine/core-data sdui/host; do
    diff -qr "workspace/$dir" "$RUST_TREE/$dir"
done
"$LASER" verify bridge.lsrk --target=native64 --lean --json > bridge.json
"$LASER" build bridge.lsrk --release --lean --owner CoreWindow2D --emit-abi bridge
cat index.lsrk "$src/oracle/adapter/index_tests.lsrk" > index_tests.lsrk
"$LASER" test index_tests.lsrk --target=native64 --json > index_tests.json
"$LASER" verify index.lsrk --target=native64 --lean --json > index.json
"$LASER" build index.lsrk --release --lean --owner CoreIndexBridge --emit-abi index
# Count calls in the generated C without altering the code under test.
clang -std=c11 -O3 -ffp-contract=off -fprofile-instr-generate -c bridge/bridge.c -o instrumented.o
clang -std=c11 -O3 -ffp-contract=off -fprofile-instr-generate -c index/index.c -o instrumented-index.o
# The driver selects the profiling archive for its target. Resolve it
# before rustc supplies the system libraries to the final executable.
clang -r -nostdlib -fprofile-instr-generate instrumented.o instrumented-index.o -o bridge.o
profdata=(llvm-profdata)
if ! command -v llvm-profdata >/dev/null && command -v xcrun >/dev/null; then
    profdata=(xcrun llvm-profdata)
fi
ar rcs libbridge.a bridge.o
"$CORE_RUSTC" --edition 2021 --crate-name core_k --crate-type rlib -C opt-level=3 -L native=. -l static=bridge core_k.rs
cp "$src/oracle/adapter/probe.rs" probe.rs
cat workspace/engine/core/src/window2d.rs "$src/oracle/adapter/seed.rs" > window_probe.rs
"$CORE_RUSTC" --edition 2021 -C panic=abort --extern core_k=libcore_k.rlib \
    --extern exact_core="$CARGO_TARGET_DIR/release/libexact_core.rlib" probe.rs -o probe
LLVM_PROFILE_FILE="$BRIDGE/probe.profraw" ./probe
cp "$src/oracle/adapter/index_probe.rs" index_probe.rs
"$CORE_RUSTC" --edition 2021 -C debug-assertions=yes -C opt-level=2 -C panic=abort \
    --extern core_k=libcore_k.rlib --extern exact_core="$CARGO_TARGET_DIR/debug/libexact_core.rlib" \
    index_probe.rs -o index_probe
LLVM_PROFILE_FILE="$BRIDGE/index_probe.profraw" ./index_probe > index_probe.log
export RUSTC="$src/oracle/adapter/rustc.sh"
export RUSTDOCFLAGS="-Ldependency=$BRIDGE --extern core_k=$BRIDGE/libcore_k.rlib"
export CARGO_TARGET_DIR="$TMPDIR/adapter-target"
export CARGO_PROFILE_DEV_DEBUG=0
cd workspace
export EXACT_CORE_PLAN_CENSUS_OUTPUT="$BRIDGE/adapter.tsv"
for package in exact-core exact-sdui-host exact-core-eval exact-core-data exact-core-http exact-core-layout exact-core-plan; do
    export LLVM_PROFILE_FILE="$BRIDGE/$package-%p.profraw"
    status=0
    cargo test --offline --locked --no-fail-fast -p "$package" > "$BRIDGE/$package.log" 2>&1 || status=$?
    echo "$status" > "$BRIDGE/$package.exit"
    "${profdata[@]}" merge "$BRIDGE/$package-"[0-9]*.profraw -o "$BRIDGE/$package.profdata"
    "${profdata[@]}" show --all-functions --counts "$BRIDGE/$package.profdata" > "$BRIDGE/$package.counts"
    grep 'test result:' "$BRIDGE/$package.log"
done
# check.py reads every exit status, including supplementary failures.
