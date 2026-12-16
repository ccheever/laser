# Run from the root of a fresh kmutate copy.
set -eu
export S="${TRIAL_DIR:-$PWD/trial}"
bash oracle/join.sh
cat oracle/loans.lsrk oracle/guards.lsrk oracle/bounds.lsrk oracle/ledger.lsrk oracle/adapter/encode.lsrk >>"$S/model.lsrk"
gzip -dc oracle/vectors.json.gz >"$S/vectors.json"
cp oracle/carrier.txt "$S/reference-cap.log"
"$LASER" build "$S/model.lsrk" --dev --target=wasm32 --lean -o "$S/model.wasm" >"$S/build.log"
node oracle/wasm.js
node oracle/guard.js "$S/model.wasm"
