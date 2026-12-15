#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/engine-core-lead/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch"
src="$LANE_ROOT/laser/examples/exact3/engine/core"
export BRIDGE="$PWD"
CORE_RUSTC=$(cd "$LANE_ROOT/rust" && rustup which rustc)
export CORE_RUSTC
cp -a --reflink=auto "$LANE_ROOT/rust" workspace
python3 "$src/oracle/adapter/setup.py"
for dir in engine/core/tests engine/core-eval engine/core-layout engine/core-plan engine/core-http engine/core-data sdui/host; do
    diff -qr "workspace/$dir" "$LANE_ROOT/rust/$dir"
done
"$LASER" verify bridge.lsrk --target=native64 --lean --json > bridge.json
"$LASER" build bridge.lsrk --release --lean --owner CoreWindow2D --emit-abi bridge
# Count calls in the generated C without altering the code under test.
clang -std=c11 -O3 -ffp-contract=off -fprofile-instr-generate -c bridge/bridge.c -o instrumented.o
runtime="$(clang -print-resource-dir)/lib/linux/libclang_rt.profile-$(uname -m).a"
ld -r -u __llvm_profile_runtime instrumented.o "$runtime" -o bridge.o
ar rcs libbridge.a bridge.o
"$CORE_RUSTC" --edition 2021 --crate-name core_k --crate-type rlib -C opt-level=3 -L native=. -l static=bridge core_k.rs
cp "$src/oracle/adapter/probe.rs" probe.rs
"$CORE_RUSTC" --edition 2021 -C panic=abort --extern core_k=libcore_k.rlib \
    --extern exact_core="$CARGO_TARGET_DIR/release/libexact_core.rlib" probe.rs -o probe
LLVM_PROFILE_FILE="$BRIDGE/probe.profraw" ./probe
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
    llvm-profdata merge "$BRIDGE/$package-"[0-9]*.profraw -o "$BRIDGE/$package.profdata"
    llvm-profdata show --all-functions --counts "$BRIDGE/$package.profdata" > "$BRIDGE/$package.counts"
    grep 'test result:' "$BRIDGE/$package.log"
done
# check.py reads every exit status, including supplementary failures.
