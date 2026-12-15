python3 "$view/oracle/adapter/install.py"
rustc --edition 2024 --crate-name view_ffi --crate-type rlib "$here/abi/joined.rs" -O -L "$here" -l static=view -o "$here/libview_ffi.rlib"
(
  export RUSTFLAGS="-L dependency=$here --extern view_ffi=$here/libview_ffi.rlib"
  export RUSTDOCFLAGS="$RUSTFLAGS"
  cd work
  cargo test --offline --locked -p contract-syntax -p contract-validate
) > integrated.log 2>&1 || { tail -70 integrated.log | cut -c1-240; exit 1; }
grep -E 'Running |test result:' integrated.log
