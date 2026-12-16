#!/bin/bash
# The shared modules' check. check.sh runs it with S holding the joined
# crate (gd.lsrk) and fresh Rust vectors (vectors.txt).
set -euo pipefail
cd "$(dirname "$0")/.."
: "${S:?}" "${LASER:?}" "${RUST_TREE:?}"
mkdir -p "$S/shared-gen"
python3 shared/vendor.py "$S/gd.lsrk" "$S/shared-gen"
for f in shared/api/*.lsrk; do cmp "shared/${f##*/}" "$S/shared-gen/${f##*/}"; done
python3 shared/oracle/replay.py
(cd shared && for t in *_test.lsrk; do "$LASER" test "$t" --target=native64; done) | tee "$S/shared-tests.log"
"$LASER" test "$S/shared/suite.lsrk" --target=native64 | tee "$S/shared-replay.log"
./shared/oracle/fuzz.sh
python3 shared/oracle/mutate.py | tee "$S/shared-mutants.log"
for m in shapes migrate values diagnostics sort fields handles; do
  for target in native64 wasm32; do
    (cd shared && "$LASER" verify "$m.lsrk" --target="$target" --lean --json) > "$S/shared-$m-$target.json"
    python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(sys.argv[1].rsplit("/",1)[1],d["lean_approved_sites"],"approved of",d["lean_total_sites"]); assert d["lean_certify_ok"]' "$S/shared-$m-$target.json"
  done
done
"$LASER" build "$S/shared/suite.lsrk" --target=wasm32 --lean --release --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$S/shared-suite.wasm"
node oracle/wasm.mjs "$S/shared-suite.wasm" laser_test_gds_ | tee "$S/shared-wasm.log"
for t in shared/*_test.lsrk; do
  n=$(basename "$t" .lsrk)
  (cd shared && "$LASER" build "$n.lsrk" --target=wasm32 --lean --release -o "$S/shared-$n.wasm")
  node oracle/wasm.mjs "$S/shared-$n.wasm" laser_test_gds_ | tee -a "$S/shared-wasm.log"
done
