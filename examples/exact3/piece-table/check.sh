#!/bin/bash
source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
set -euo pipefail
cd "$(dirname "$0")"
source oracle/env.sh
unset EXACT_BLESS
export LC_ALL=C
export COMPILER_PIN=$(cat "$KPORT/compiler-pin")
export EXACT_PIN=$(cat "$KPORT/exact3-pin")
export BINDINGS="$s/abi/port.rs"
if [ "${1:-}" = bench ]; then
    (cd oracle && bash rust.sh) > "$s/bench-reference.log" 2>&1
    touch "$s/vectors"
    python3 oracle/join.py "$s"
    bash oracle/run.sh bench
    exit
fi
if [ "${1:-}" = loop ]; then
    bash oracle/adapter/run.sh
    exit
fi
rm -f evidence.json
(cd oracle && bash rust.sh) > "$s/reference.log" 2>&1 || { tail -30 "$s/reference.log"; exit 1; }
bash oracle/harvest.sh
python3 oracle/join.py "$s"
"$LASER" test "$s/replay.lsrk" --target=native64 --json | tee "$s/replay.log"
python3 oracle/mutate.py "$s" > "$s/mutation.log" || { cat "$s/mutation.log"; exit 1; }
bash oracle/run.sh | tee "$s/native.log"
for target in native64 wasm32; do
    "$LASER" verify "$s/port.lsrk" --lean --target="$target" --json > "$s/$target.json"
done
"$LASER" build "$s/replay.lsrk" --lean --release --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=2097152 -o "$s/port.wasm" | tee "$s/wasm-build.log"
node oracle/wasm.js "$s/port.wasm" | tee "$s/wasm.log"
adapter=0
bash oracle/adapter/governs.sh stock > "$s/stock.log" 2>&1 || true
bash oracle/adapter/governs.sh > "$s/integrated.log" 2>&1 || adapter=$?
grep -E '^test result:|^error:|^test .*FAILED' "$s/integrated.log" || true
test "$COMPILER_PIN" = "$(cat "$KPORT/compiler-pin")"
python3 oracle/evidence.py "$s" "$adapter"
exit "$adapter"
