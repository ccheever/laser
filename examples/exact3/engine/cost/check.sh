#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export EC_DIR="${CARGO_TARGET_DIR:?}/ec-audit"
if [[ ${1:-} == bench ]]; then export EC_DIR="$CARGO_TARGET_DIR/ec-bench"; fi
if [[ -n ${KPORT:-} && -f "$KPORT/compiler-pin" ]]; then
    export EC_COMPILER_PIN=$(cat "$KPORT/compiler-pin")
else
    export EC_COMPILER_PIN="${K_PIN:?}"
fi
export TMPDIR="$EC_DIR" EC_WORK="$EC_DIR/reference"
mkdir -p "$EC_DIR/abi"
grep -hv '^from ' $(cat modules) > "$EC_DIR/cost.lsrk"
"$LASER" build "$EC_DIR/cost.lsrk" --lean --release --emit-abi "$EC_DIR/abi" > "$EC_DIR/build.log"
grep 'CheckIr sites' "$EC_DIR/build.log"
export RUST_TREE=${RUST_TREE:-${LANE_ROOT:?}/rust}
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
(
    # lld 21 cannot parse the macOS 27 arm64e.x1 text stubs.
    if [[ $(uname) == Darwin ]]; then
        sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
        root=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || root=
        rel=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || rel=
        if [[ -n $rel && -d "${root%/}/$rel" ]]; then export SDKROOT="${root%/}/$rel"; fi
    fi
    "$LASER" test "$EC_DIR/replay.lsrk" 2>&1 | tee "$EC_DIR/test.log"
    ./oracle/km.sh *.lsrk > "$EC_DIR/automatic.log" 2>&1 &
    km_pid=$!
    python3 -u oracle/mutate.py | tee "$EC_DIR/mutations.log"
    wait "$km_pid" || { tail -20 "$EC_DIR/automatic.log"; exit 1; }
    tail -10 "$EC_DIR/automatic.log"
)

# Record both sides even when the pinned suite itself fails. Each Cargo
# test builds the observer as an example with the same release profile.
failed=0
suite() {
    local name=$1 code=0
    shift
    echo "Running $name"
    printf 'cargo test --offline --locked %s\n' "$*" > "$EC_DIR/$name.command"
    (cd "$EC_WORK" && cargo test --offline --locked "$@") > "$EC_DIR/$name.log" 2>&1 || code=$?
    echo "$code" > "$EC_DIR/$name.exit"
    grep '^test result:' "$EC_DIR/$name.log" || tail -20 "$EC_DIR/$name.log"
    if [[ $code -ne 0 ]]; then failed=1; fi
}
observe() {
    suite "$1" --release --no-fail-fast --message-format=json-render-diagnostics -p exact-engine-cost -- --test-threads=1
    python3 oracle/observe.py "$1"
    cmp oracle/vectors.jsonl "$EC_DIR/$1.jsonl"
    suite "$1-ignored" --release -p exact-engine-cost --lib -- --ignored --test-threads=1
}
python3 oracle/workspace.py
observe reference
source oracle/adapter/stage.sh
observe adapter
suite dependent --no-fail-fast -p exact-core-cost -- --test-threads=1
python3 oracle/evidence.py
exit "$failed"
