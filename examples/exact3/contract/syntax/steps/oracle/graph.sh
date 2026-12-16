"$LASER" verify graph.lsrk --lean --target=native64 >graph-verify.log
grep "LEAN CHECKED" graph-verify.log
"$LASER" build graph.lsrk --release --lean --target=native64 --emit-abi "$here/graph-abi" --static-lib "$here/libgraph.a" > graph-native.log
"$LASER" build graph.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_steps_parse --wasm-export laser_cs_is_launch --wasm-export laser_cs_same_launch >graph-wasm.log
