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
diff -qr workspace/engine/core/tests "$LANE_ROOT/rust/engine/core/tests"
diff -qr workspace/engine/core-eval "$LANE_ROOT/rust/engine/core-eval"
"$LASER" verify bridge.lsrk --target=native64 --lean --json > bridge.json
"$LASER" build bridge.lsrk --release --lean --owner CoreWindow2D --emit-abi bridge
# Count calls in the generated C without altering the code under test.
clang -std=c11 -O3 -ffp-contract=off -fprofile-instr-generate -c bridge/bridge.c -o instrumented.o
runtime="$(clang -print-resource-dir)/lib/linux/libclang_rt.profile-$(uname -m).a"
ld -r -u __llvm_profile_runtime instrumented.o "$runtime" -o bridge.o
ar rcs libbridge.a bridge.o
"$CORE_RUSTC" --edition 2021 --crate-name core_k --crate-type rlib -C opt-level=3 -L native=. -l static=bridge core_k.rs
export RUSTC="$src/oracle/adapter/rustc.sh"
export RUSTDOCFLAGS="-Ldependency=$BRIDGE --extern core_k=$BRIDGE/libcore_k.rlib"
export CARGO_TARGET_DIR="$TMPDIR/adapter-target"
export CARGO_PROFILE_DEV_DEBUG=0
cd workspace
for package in exact-core exact-core-eval; do
    export LLVM_PROFILE_FILE="$BRIDGE/$package-%p.profraw"
    cargo test --offline --locked --no-fail-fast -p "$package" > "$BRIDGE/$package.log" 2>&1 || {
        tail -65 "$BRIDGE/$package.log"
        exit 1
    }
    llvm-profdata merge "$BRIDGE/$package-"[0-9]*.profraw -o "$BRIDGE/$package.profdata"
    llvm-profdata show --all-functions --counts "$BRIDGE/$package.profdata" > "$BRIDGE/$package.counts"
    grep 'test result:' "$BRIDGE/$package.log"
done
