(
  cd "$RUST_TREE/game"
  rustc --edition 2021 -O -C overflow-checks=yes "@$dir/release.args" "$here/oracle/sqrt.rs" -L "native=$dir" -l static=spatial -o "$dir/sqrt"
  "$dir/sqrt" | tee "$dir/sqrt.log"
)
