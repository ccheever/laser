bash "$here/build.sh" "$O"
cd "$O"
"$LASER" build expand.lsrk --lean --release --target=wasm32 -o expand.wasm
node "$here/shaders/build.mjs"
cmp definitions.lsrk "$here/shaders/definitions.lsrk"
cd "$here"
cat "$O/core.lsrk" oracle/probe.lsrk > "$O/math.lsrk"
cat "$O/math.lsrk" tests/{lib,ends,bits}.lsrk oracle/{replay,small,shader,audit}.lsrk > "$O/suite.lsrk"
cd "$O"
