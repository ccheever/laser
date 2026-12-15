#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE=${RUST_TREE:-${LANE_ROOT:?}/rust}
export EC_DIR="$CARGO_TARGET_DIR/cost-check"
export EC_WORK="$EC_DIR/workspace" TMPDIR="$EC_DIR"
mkdir -p "$EC_DIR/abi"
cat $(cat modules) > "$EC_DIR/cost.lsrk"
"$LASER" build "$EC_DIR/cost.lsrk" --lean --release --emit-abi "$EC_DIR/abi" | tee "$EC_DIR/build.log"
python3 oracle/workspace.py
if [[ ${1:-} == bench ]]; then source oracle/bench.sh; exit; fi
(cd "$EC_WORK" && cargo run --offline --locked -p exact-engine-cost --example ec_vectors) > "$EC_DIR/out.jsonl"
cmp "$EC_DIR/out.jsonl" oracle/vectors.jsonl
# lld 21 cannot parse the macOS 27 arm64e.x1 text stubs.
for sdk in /Library/Developer/CommandLineTools/SDKs/MacOSX26*.sdk; do
    if [[ -d "$sdk" ]]; then export SDKROOT="$sdk"; break; fi
done
python3 oracle/replay.py
"$LASER" test "$EC_DIR/replay.lsrk" 2>&1 | tee "$EC_DIR/test.log"
"$LASER" build "$EC_DIR/replay.lsrk" --target=wasm32 --release --lean -o "$EC_DIR/test.wasm" | tee "$EC_DIR/wasm.log"
node oracle/wasm.js "$EC_DIR/test.wasm"
sed 's/while end>mid:/while end>mid+1:/' "$EC_DIR/replay.lsrk" > "$EC_DIR/mutant.lsrk"
if "$LASER" test "$EC_DIR/mutant.lsrk" > "$EC_DIR/mutant.log" 2>&1; then exit 1; fi
grep -i 'fail' "$EC_DIR/mutant.log"
python3 oracle/evidence.py
