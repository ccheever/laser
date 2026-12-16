# Stage just what another crate would vendor. The client is the only test entry.
set -euo pipefail
source "$(dirname "$0")/env.sh"
mkdir -p "$S/shared"
cp shared/*.lsrk shared/tests/client.lsrk "$S/shared/"
"$LASER" test "$S/shared/client.lsrk" --json > "$S/shared/test.log"
"$LASER" build "$S/shared/client.lsrk" --target=native64 --release --lean --emit-abi "$S/shared/abi" > "$S/shared/native.log"
objects=()
for module in client model_protocol model_session_view; do
  clang -std=c11 -ffp-contract=off -O3 -c "$S/shared/abi/$module.c" -o "$S/shared/$module.o"
  objects+=("$S/shared/$module.o")
done
python3 oracle/link.py "$S/ref-artifacts" oracle/shared.rs "$S/shared/probe" "$S/model.o" "${objects[@]}"
"$S/shared/probe" | tee "$S/shared/native-run.log"
cmp "$S/shared/verdicts.tsv" shared/tests/verdicts.tsv
"$LASER" build "$S/shared/client.lsrk" --target=wasm32 --release --lean -o "$S/shared/client.wasm" > "$S/shared/wasm.log"
node oracle/shared.js "$S/shared/client.wasm" | tee "$S/shared/wasm-run.log"
