# Run from the root of a fresh kmutate copy.
set -eu
export S="$PWD/trial"
bash oracle/join.sh
gzip -dc oracle/vectors.json.gz >"$S/vectors.json"
cp oracle/carrier.txt "$S/reference-cap.log"
"$LASER" build "$S/model.lsrk" --dev --target=wasm32 --lean -o "$S/model.wasm" >"$S/build.log"
node oracle/wasm.js
