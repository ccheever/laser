source /Users/ccheever/k-port/lanes/game-math/lane-env.sh
cd "$here"
cat vendor/game-data/{text,digest,codec}.lsrk types.lsrk shader_fns.lsrk shaders/expand.lsrk > "$O/expand.lsrk"
(cd "$O"
 "$LASER" build expand.lsrk --lean --release --target=wasm32 -o expand.wasm
 node "$here/shaders/build.mjs")
cat "$O/expand.lsrk" "$O/definitions.lsrk" turn.lsrk scalar.lsrk power.lsrk mix.lsrk vector.lsrk array.lsrk data.lsrk > "$O/core.lsrk"
cat "$O/core.lsrk" oracle/probe.lsrk > "$O/math.lsrk"
cat "$O/math.lsrk" tests/{lib,ends,bits}.lsrk oracle/{replay,small,shader}.lsrk > "$O/suite.lsrk"
cd "$O"
