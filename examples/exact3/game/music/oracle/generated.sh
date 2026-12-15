(
  cd "$RUST_TREE/game"
  rustc --edition 2021 -O -C overflow-checks=yes "@$dir/release.args" "$here/oracle/generated.rs" -L "native=$dir" -l static=music -o "$dir/generated"
  "$dir/generated" | tee "$dir/generated.log"
)
