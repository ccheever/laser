python3 oracle/examples.py "$RUST_TREE/game/spatial" "$dir"
cp oracle/examples.rs "$dir/examples/collect.rs"
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$dir/examples/collect.rs" -o "$dir/collect")
cat types.lsrk points.lsrk "$dir/base.lsrk" vendor/data/text.lsrk examples.lsrk readings.lsrk oracle/readings.lsrk >"$dir/examples.lsrk"
"$LASER" verify "$dir/examples.lsrk" --lean --json >"$dir/examples.json"
(cd "$dir"; ./collect; python3 "$here/oracle/example_vectors.py") >>"$dir/examples.lsrk"
"$LASER" test "$dir/examples.lsrk" --target=native64 2>&1 | tee "$dir/example.log"
for mutant in ties slower; do
  case "$mutant" in
    ties) change='s/if rest>half or/if rest>=half or/' ;;
    slower) change='s/if r.slower: at=/if not r.slower: at=/' ;;
  esac
  sed "$change" "$dir/examples.lsrk" >"$dir/${mutant}_mutant.lsrk"
  if "$LASER" test "$dir/${mutant}_mutant.lsrk" >"$dir/${mutant}_mutant.log" 2>&1; then exit 1; fi
  grep -m1 'FAIL test_space_terminal_' "$dir/${mutant}_mutant.log"
done
