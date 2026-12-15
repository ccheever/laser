#!/usr/bin/env bash
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/store-reader}/lane-env.sh"
set -euo pipefail
cd "$(dirname "$0")"
source oracle/workspace.sh
if [[ ${1:-} == bench ]]; then exec bash oracle/bench.sh; fi
python3 oracle/evidence.py start
run() { python3 oracle/evidence.py "$@"; }
run 0 cargo test --manifest-path "$W/Cargo.toml" --offline --locked --release -- --test-threads=2
run 0 rustc --edition 2021 -C panic=abort -O -L dependency="$CARGO_TARGET_DIR/release/deps" --extern exact_store_faults="$CARGO_TARGET_DIR/release/libexact_store_faults.rlib" oracle/harvest.rs -o "$S/fvec"
"$S/fvec" >"$S/fvec.txt"
python3 oracle/vectors.py
run 2 "$LASER" test "$S/faultsv.lsrk"
run 2 python3 oracle/mutate.py "$S/faultsv.lsrk" oracle/mutations.tsv
run 1 bash oracle/masks.sh
run 1 bash oracle/wasm.sh "$S/faultsv.lsrk" faultsv
cat masks.lsrk generated.lsrk >"$S/faults.lsrk"
run 1 "$LASER" build "$S/faults.lsrk" --lean --release --target=native64 --emit-abi "$S/faults" --static-lib "$S/libfaults.a"
python3 oracle/evidence.py finish
