#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/oracle/env.sh"
python3 oracle/identity.py > "$S/start.json"
bash oracle/join.sh
if [[ "${1:-}" == bench ]]; then
    bash oracle/reference.sh
    bash oracle/native.sh bench
    python3 oracle/bench.py | tee "$S/timing.csv"
    exit
fi
python3 oracle/sweeps.py > "$S/sweeps.json"
bash oracle/reference.sh
python3 oracle/harvest.py | tee "$S/harvest.log"
bash oracle/json.sh
bash oracle/slice.sh > "$S/slice.log"
"$LASER" verify "$S/model.lsrk" --lean --target=native64 --json > "$S/verify.json"
mkdir -p "$S/adapter"
bash oracle/native.sh vectors codec loans search cap protocol adapter/growth adapter/methods
bash oracle/shared.sh
"$S/adapter/methods" > "$S/reference-methods.log" 2>"$S/reference-method-events"
"$S/adapter/growth" > "$S/reference-growth.log"
"$S/protocol" > "$S/reference-protocol.log"
bash oracle/generated.sh | tee "$S/generated.log"
"$S/cap" > "$S/reference-cap.log"
bash oracle/echo.sh | tee "$S/echo.log"
"$S/vectors"
"$S/codec" | tee "$S/codec.log"
"$S/loans" | tee "$S/loans.log"
python3 oracle/cases.py turns json codec audit
"$LASER" build "$S/model.lsrk" --release --lean --target=wasm32 -o "$S/model.wasm" > "$S/wasm.log"
node oracle/wasm.js | tee "$S/wasm-run.log"
cat "$S/model.lsrk" oracle/loans.lsrk oracle/guards.lsrk oracle/bounds.lsrk oracle/ledger.lsrk > "$S/loans.lsrk"
"$LASER" test "$S/loans.lsrk" --json | tee "$S/loantest.log"
pids=()
for group in 0 1 2; do
    "$LASER" test "$S/v$group.lsrk" --json >"$S/v$group.log" 2>&1 &
    pids+=($!)
done
# Three Pilot workers plus one sequential oracle/build path.
"$S/search" | tee "$S/search.log"
python3 oracle/mutate.py | tee "$S/seed.log"
failed=0
for pid in "${pids[@]}"; do
    wait "$pid" || failed=1
done
cat "$S"/v[012].log
[[ $failed == 0 ]]
bash oracle/adapter/run.sh
# Compare the unchanged mutation harness with the same committed corpus.
rustc --edition=2024 -O oracle/whitespace.rs -o "$S/whitespace"
"$S/whitespace" > "$S/whitespace.txt"
cmp oracle/whitespace.txt "$S/whitespace.txt"
TRIAL_DIR="$S/control" bash oracle/fast.sh >"$S/fast.log"
TRIAL_DIR="$S/control" bash oracle/fast.sh replay >"$S/control.log"
python3 oracle/typed.py | tee "$S/typed.log"
"$LASER" test repro/closed.lsrk --json > "$S/closed.log"
python3 oracle/identity.py > "$S/end.json"
cmp "$S/start.json" "$S/end.json"
python3 oracle/evidence.py
