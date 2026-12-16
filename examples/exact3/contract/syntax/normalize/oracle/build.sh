python3 -B "$group/../../../base/refresh.py" "$group/../vendor/base"
python3 -B "$group/../oracle/join.py" . lex tree members walk normalize
"$LASER" verify graph.lsrk --lean > verify.log
grep "LEAN CHECKED" verify.log
"$LASER" build graph.lsrk --release --lean >graph.log
"$LASER" build graph.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_normalize_merged -o norm.wasm >wasm.log
python3 -B "$group/oracle/focus.py" "$group"
"$LASER" build norm.lsrk --release --lean --emit-abi "$here/abi" --static-lib "$here/libnorm.a" >native.log
rustc --edition 2024 --crate-name norm_ffi --crate-type rlib abi/norm.rs -O -L "$here" -l static=norm -o libnorm_ffi.rlib
