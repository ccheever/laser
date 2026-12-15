python3 oracle/examples.py "$RUST_TREE/game/spatial" "$dir"
cp oracle/examples.rs "$dir/examples/collect.rs"
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$dir/examples/collect.rs" -o "$dir/collect")
cat types.lsrk points.lsrk vendor/data/text.lsrk examples.lsrk >"$dir/examples.lsrk"
"$LASER" verify "$dir/examples.lsrk" --lean --json >"$dir/examples.json"
(cd "$dir"; ./collect; python3 "$here/oracle/example_vectors.py") >>"$dir/examples.lsrk"
"$LASER" test "$dir/examples.lsrk" --target=native64 2>&1 | tee "$dir/example.log"
