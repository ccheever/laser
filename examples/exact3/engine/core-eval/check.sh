#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LANE_ROOT:=$(cd ../../../../.. && pwd)}"
export LANE_ROOT
source "$LANE_ROOT/lane-env.sh"
source oracle/env.sh
export CE_PIN="$(cat "$KPORT/compiler-pin")"
if [[ ${1:-} == bench ]]; then
  python3 oracle/harvest.py
  (cd "$S/ref" && cargo build --tests --release --offline --locked)
  source oracle/run.sh bench
  exit
fi
source oracle/collect.sh
(cd "$S/ref" && cargo test --offline --locked --tests > "$S/rust-tests.log" && cargo build --tests --release --offline --locked)
source oracle/run.sh
"$LASER" verify "$S/ce.lsrk" --target=native64 --lean > "$S/verify.log"
"$LASER" build "$S/ce.lsrk" --target=wasm32 --release --lean -o "$S/ce.wasm" | tee "$S/wasm.log"
node oracle/wasm.js "$S/ce.wasm" | tee "$S/wasm-tests.log"
python3 oracle/replay.py text number quadratic rem lists record bounds wire calls routes traps link "fmt-*"
"$LASER" test "$S/replay.lsrk" --target=native64 2>&1 | tee "$S/replay.log"
cp "$S/counts.json" "$S/replayed.json"
python3 -u oracle/mutate.py | tee "$S/fault.log"
source oracle/adapter/run.sh
test "$CE_PIN" = "$(cat "$KPORT/compiler-pin")"
python3 oracle/evidence.py
