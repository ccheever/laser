#!/usr/bin/env bash
set -euo pipefail
# Resolve relative overrides before changing directories or entering Cargo.
# kmutate copies this whole directory. Keep a default target outside it.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
for key in CARGO_TARGET_DIR LASER_CACHE_DIR RUST_TREE; do
    if [[ ${!key} != /* ]]; then export "$key=$PWD/${!key}"; fi
done
cd -P "$(dirname "$0")"
export EC_COMPILER_PIN="${K_PIN:?}" PYTHONDONTWRITEBYTECODE=1
export EC_DIR="$CARGO_TARGET_DIR/ec-audit"
if [[ ${1:-} == bench ]]; then export EC_DIR="$CARGO_TARGET_DIR/ec-bench"; fi
python3 "${EC_BASE:-../../base}/refresh.py" vendor/base
export TMPDIR="$EC_DIR" EC_WORK="$EC_DIR/reference"
mkdir -p "$EC_DIR/abi"
grep -hv '^from ' $(cat modules) > "$EC_DIR/cost.lsrk"
"$LASER" build "$EC_DIR/cost.lsrk" --lean --release --emit-abi "$EC_DIR/abi" > "$EC_DIR/build.log"
grep 'CheckIr sites' "$EC_DIR/build.log"
# Resolve and compile the actual emitted ABI before running any Rust probe.
clang -std=c11 -ffp-contract=off -O3 -c "$EC_DIR/abi/cost.c" -o "$EC_DIR/cost.o"
if [[ ${1:-} == bench ]]; then
    export EC_WORK="$EC_DIR/benchmark"
    python3 oracle/workspace.py
    source oracle/bench.sh
    exit
fi
"$LASER" verify "$EC_DIR/cost.lsrk" --lean > "$EC_DIR/verify.log"
"$LASER" build "$EC_DIR/cost.lsrk" --target=wasm32 --lean --release -o "$EC_DIR/cost.wasm" | tee "$EC_DIR/wasm.log"
python3 oracle/host.py > "$EC_DIR/host.jsonl"
cmp oracle/host.jsonl "$EC_DIR/host.jsonl"
python3 oracle/replay.py
python3 oracle/audit.py "$EC_DIR/replay.lsrk" | tee "$EC_DIR/audit.log"
"$LASER" build "$EC_DIR/replay.lsrk" --target=wasm32 --release --lean -o "$EC_DIR/test.wasm" | tee "$EC_DIR/wasm-test.log"
node oracle/wasm.js "$EC_DIR/test.wasm" | tee -a "$EC_DIR/wasm-test.log"
sdk_path=
# lld 21 cannot parse the macOS 27 arm64e.x1 text stubs.
if [[ $(uname) == Darwin ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    root=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || root=
    rel=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || rel=
    if [[ -n $rel && -d "${root%/}/$rel" ]]; then sdk_path="${root%/}/$rel"; fi
fi
(
    if [[ -n $sdk_path ]]; then export SDKROOT="$sdk_path"; fi
    "$LASER" test "$EC_DIR/replay.lsrk" --json > "$EC_DIR/test.json"
    python3 oracle/validate.py
)
python3 oracle/profiles.py > "$EC_DIR/profiles.log"
# Record both sides even when the pinned suite itself fails. Each Cargo
# test builds the observer as an example with the same release profile.
suite() {
    local name=$1 code=0
    shift
    echo "Running $name"
    printf 'cargo test --offline --locked %s\n' "$*" > "$EC_DIR/$name.command"
    (cd "$EC_WORK" && cargo test --offline --locked "$@") > "$EC_DIR/$name.log" 2>&1 || code=$?
    echo "$code" > "$EC_DIR/$name.exit"
    grep '^test result:' "$EC_DIR/$name.log" || tail -20 "$EC_DIR/$name.log"
}
observe() {
    suite "$1" --release --no-fail-fast --message-format=json-render-diagnostics -p exact-engine-cost -- --test-threads=1
    python3 oracle/observe.py "$1"
    python3 oracle/compare.py "$1"
    suite "$1-ignored" --release -p exact-engine-cost --lib -- --ignored --test-threads=1
}
python3 oracle/workspace.py
observe reference
source oracle/adapter/stage.sh
observe adapter
suite dependent --no-fail-fast -p exact-core-cost -- --test-threads=1
export EC_WORK="$EC_DIR/challenge"
python3 oracle/workspace.py
python3 oracle/challenge.py
# A failed compile or an extra failed test is never stock parity.
# Use a separate process for the SDK selection needed by native mutants.
(
    if [[ -n $sdk_path ]]; then export SDKROOT="$sdk_path"; fi
    ./oracle/km.sh *.lsrk > "$EC_DIR/automatic.log" 2>&1 || { tail -20 "$EC_DIR/automatic.log"; exit 1; }
    tail -12 "$EC_DIR/automatic.log"
    python3 -u oracle/mutate.py | tee "$EC_DIR/mutations.log"
)
python3 oracle/cache_test.py
python3 oracle/parity_test.py
python3 oracle/evidence.py
