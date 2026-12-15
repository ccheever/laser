(
  cd "$RUST_TREE/game"
  cargo build --release --offline --locked -p libm@0.2.16
  rustc --edition 2021 -O -C overflow-checks=yes --extern "libm=$CARGO_TARGET_DIR/release/liblibm.rlib" "$here/oracle/sqrt.rs" -L "native=$dir" -l static=spatial -o "$dir/sqrt"
  "$dir/sqrt" | tee "$dir/sqrt.log"
)
