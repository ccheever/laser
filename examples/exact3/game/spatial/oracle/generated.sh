(
  cd "$RUST_TREE/game"
  mkdir -p "$dir/readings"
  cp spatial/examples/kept/readings.{rs,txt} "$here/oracle/generated.rs" "$dir/readings/"
  rustc --edition 2021 -O -C overflow-checks=yes "$dir/readings/generated.rs" -L "native=$dir" -l static=spatial -o "$dir/generated"
  "$dir/generated" | tee "$dir/generated.log"
)
