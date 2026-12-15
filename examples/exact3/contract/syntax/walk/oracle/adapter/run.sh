python3 -B "$group/oracle/adapter/install.py"
rustc --edition 2024 --crate-name walk_ffi --crate-type rlib "$here/abi/walk.rs" -O -L "$here" -l static=walk -o "$here/libwalk_ffi.rlib"
(
  cd work
  export RUSTFLAGS="-L dependency=$here --extern walk_ffi=$here/libwalk_ffi.rlib"
  export RUSTDOCFLAGS="$RUSTFLAGS" RUST_TEST_THREADS=2
  cargo test --offline --locked -p contract-syntax -p contract-validate
) >integrated.log 2>&1 || { tail -80 integrated.log; exit 1; }
grep -E 'Running |test result:' integrated.log
