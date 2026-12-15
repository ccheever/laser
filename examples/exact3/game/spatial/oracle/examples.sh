source "$LANE_ROOT/lane-env.sh"
python3 oracle/examples.py "$LANE_ROOT/rust/game/spatial" "$dir"
cp oracle/examples.rs "$dir/examples/collect.rs"
(cd "$LANE_ROOT/rust/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$dir/examples/collect.rs" -o "$dir/collect")
cat types.lsrk points.lsrk vendor/data/text.lsrk examples.lsrk >"$dir/examples.lsrk"
"$LASER" verify "$dir/examples.lsrk" --lean --json >"$dir/examples.json"
(cd "$dir"; ./collect; python3 "$here/oracle/example_vectors.py") >>"$dir/examples.lsrk"
"$LASER" test "$dir/examples.lsrk" --target=native64 2>&1 | tee "$dir/example.log"
