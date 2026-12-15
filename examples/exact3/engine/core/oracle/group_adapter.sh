#!/usr/bin/env bash
set -euo pipefail
export BRIDGE="$PWD"
CORE_RUSTC="$(rustup which rustc)"
export CORE_RUSTC
cp -a "$RUST_TREE" workspace
python3 "$CORE/$1/oracle/adapter/setup.py"
for dir in engine/core/tests engine/core-plan engine/core-layout sdui/host; do
    diff -qr "workspace/$dir" "$RUST_TREE/$dir"
done
printf '#![no_std]\ninclude!("native/unit.rs");\n' > core_k.rs
clang -std=c11 -O3 -ffp-contract=off -fprofile-instr-generate -c native/unit.c -o instrumented.o
clang -r -nostdlib -fprofile-instr-generate instrumented.o -o bridge.o
ar rcs libbridge.a bridge.o
profdata=(llvm-profdata)
if ! command -v llvm-profdata >/dev/null && command -v xcrun >/dev/null; then
    profdata=(xcrun llvm-profdata)
fi
"$CORE_RUSTC" --edition 2021 --crate-name core_k --crate-type rlib -C opt-level=3 -L native=. -l static=bridge core_k.rs
export RUSTC="$CORE/oracle/adapter/rustc.sh"
export RUSTDOCFLAGS="-Ldependency=$BRIDGE --extern core_k=$BRIDGE/libcore_k.rlib"
export CARGO_TARGET_DIR="$TMPDIR/adapter-target"
export CARGO_PROFILE_DEV_DEBUG=0
cd workspace
status=0
packages=(exact-core exact-sdui-host exact-core-plan)
if [[ $1 == style || $1 == geometry || $1 == layout ]]; then packages+=(exact-core-layout); fi
if [[ $1 == fields || $1 == scene || $1 == session ]]; then packages+=(exact-core-engine); fi
# The HTTP matcher is the only caller that applies a move-before edit.
if [[ $1 == keyed ]]; then packages+=(exact-core-regions exact-core-http); fi
# The release sizes check (tests/release_observation) builds only in release.
if [[ $1 == session ]]; then packages+=(exact-core-release); fi
for package in "${packages[@]}"; do
    args=(test --offline --locked --no-fail-fast -p "$package")
    if [[ $package == exact-core-release ]]; then
        args=(test --offline --locked --no-fail-fast --release -p exact-core --lib release_observation)
    fi
    if [[ $package == exact-core-plan ]]; then args+=(--test hello); fi
    # The region forest's grouping and walk run in the plan's region tests
    # and the region crate's own.
    if [[ $package == exact-core-plan && $1 == keyed ]]; then args+=(--test regions --test row_slots); fi
    if [[ $package == exact-core-regions ]]; then args+=(--lib); fi
    # cost_controls' extra_linear_row_work fails on the unmodified tree too
    # (children 4 where it pins 10); the matcher's moves run in streaming.
    if [[ $package == exact-core-http ]]; then args+=(--lib --test streaming); fi
    if [[ $package == exact-core-layout ]]; then args+=(--test fresh); fi
    # The contract target does not compile on the unmodified tree either
    # (a fixture lacks the `clipboard` link); run the library and every other target.
    if [[ $package == exact-core-engine ]]; then
        args+=(--lib)
        for t in "$RUST_TREE"/engine/core-engine/tests/*.rs; do
            t="$(basename "$t" .rs)"
            if [[ $t != contract ]]; then args+=(--test "$t"); fi
        done
    fi
    echo "cargo ${args[*]}" > "$BRIDGE/$package.cmd"
    export LLVM_PROFILE_FILE="$BRIDGE/$package-%p.profraw"
    if [[ $package == exact-core-release ]]; then
        # The pinned ceilings fail on the unmodified tree too (CoreSession
        # 1552 > 1512 bytes): run the check on both, and require that the
        # adapter print the unmodified tree's sizes.
        cargo "${args[@]}" > "$BRIDGE/$package.log" 2>&1 || true
        if ! bash "$CORE/oracle/release_sizes.sh" "${args[@]}"; then
            status=1
            continue
        fi
    elif ! cargo "${args[@]}" > "$BRIDGE/$package.log" 2>&1; then
        tail -65 "$BRIDGE/$package.log" >&2
        status=1
        continue
    fi
    "${profdata[@]}" merge "$BRIDGE/$package-"[0-9]*.profraw -o "$BRIDGE/$package.profdata"
    "${profdata[@]}" show --all-functions --counts "$BRIDGE/$package.profdata" > "$BRIDGE/$package.counts"
done
if [[ $1 == geometry ]]; then
    export LLVM_PROFILE_FILE="$BRIDGE/text-plan-size-%p.profraw"
    cargo run --offline --locked -p exact-core --example text_plan_size > "$BRIDGE/example.log" 2>&1 || { tail -40 "$BRIDGE/example.log" >&2; status=1; }
    if [[ $status == 0 ]]; then
        "${profdata[@]}" merge "$BRIDGE/text-plan-size-"[0-9]*.profraw -o "$BRIDGE/example.profdata"
        "${profdata[@]}" show --all-functions --counts "$BRIDGE/example.profdata" > "$BRIDGE/example.counts"
    fi
fi
exit "$status"
