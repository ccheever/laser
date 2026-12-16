set -euo pipefail
cp stage.lsrk vendor/base/{fields,number}.lsrk "$W/"
"$LASER" build "$W/stage.lsrk" --release --lean --emit-abi "$W/stage" --static-lib "$W/libstage.a" --json >"$W/stage.json"
"$LASER" build "$W/stage.lsrk" --release --lean --target=wasm32 -o "$W/stage.wasm"
"$LASER" test "$W/stage.lsrk" --json >"$W/stage-test.json"
