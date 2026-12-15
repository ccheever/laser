# Verify consumers against the complete producer join, independent of Rust.
python3 -B "$group/../oracle/join.py" "$PWD" lex tree members walk
"$LASER" verify joined.lsrk --lean --target=native64 >joined.verify.log
grep "LEAN " joined.verify.log
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi joined_abi --static-lib libjoined.a >joined.native.log
"$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_walk_collect --wasm-export laser_cs_visit_spans >joined.wasm.log
