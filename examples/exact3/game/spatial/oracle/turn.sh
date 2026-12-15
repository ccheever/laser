(
  cd "$RUST_TREE/game"
  cargo tree --offline --locked -p libm@0.2.16 --depth 0 >"$dir/libm-version"
  grep -q '^libm v0\.2\.16' "$dir/libm-version"
  rustc --edition 2021 -O -C overflow-checks=yes "@$dir/release.args" "$here/oracle/turn.rs" -L "native=$dir" -l "static=$1" -o "$dir/turn"
  "$dir/turn" | tee "$dir/turn.log"
)
