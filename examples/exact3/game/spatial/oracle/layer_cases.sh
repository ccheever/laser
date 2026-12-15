mkdir -p "$dir/law/tests" "$dir/law/abi"
python3 oracle/layer_cases.py "$RUST_TREE/game/spatial/tests" "$dir/law/tests"
# Each build gets fresh trace files, including on repeated runs.
(
  cd "$RUST_TREE/game"
  libs=()
  for d in "$CARGO_TARGET_DIR"/debug/build/*/*/out "$CARGO_TARGET_DIR"/debug/deps; do
    if [[ -d $d ]]; then libs+=(-L "dependency=$d"); fi
  done
  for dep in core spatial data math; do libs+=(--extern "exact_game_$dep=$CARGO_TARGET_DIR/debug/libexact_game_$dep.rlib"); done
  for mode in reference integrated; do
    destination=$(mktemp -d "$dir/law/$mode.XXXXXXXX")
    echo "$destination" >"$dir/law/$mode.path"
    flags=(-C overflow-checks=yes)
    if [[ $mode == integrated ]]; then
      export LAW_BINDINGS="$dir/law/abi/laws.rs"
      flags+=(--cfg law_abi -L "native=$dir/law" -l static=laws)
    fi
    CARGO_PKG_NAME=exact-game-spatial rustc --test --edition 2021 -O -C debug-assertions=yes "${libs[@]}" "${flags[@]}" "$dir/law/tests/spatial/main.rs" -o "$dir/law/cases"
    (cd "$destination"; "$dir/law/cases" --test-threads=1 layers:: edges:: batch::) | tee "$dir/law-$mode.log"
    if [[ $mode == reference ]]; then
      "$LASER" build "$here/laws.lsrk" --lean --target=native64 --release --static-lib "$dir/law/liblaws.a" --emit-abi "$dir/law/abi" --json >"$dir/law-build.json"
      cat "$dir/spatial.lsrk" "$here/laws.lsrk" "$here/oracle/law_replay.lsrk" "$here/oracle/layer_cases.lsrk" >"$dir/law_check.lsrk"
      python3 "$here/oracle/law_vectors.py" "$destination" >>"$dir/law_check.lsrk"
      "$LASER" test "$dir/law_check.lsrk" 2>&1 | tee "$dir/law.log"
    fi
  done
  diff -r "$(cat "$dir/law/reference.path")" "$(cat "$dir/law/integrated.path")"
)
for mutant in layer charge hit_order fallback_edge; do
  case "$mutant" in
    layer) change='s/(every and not by_mask)/(every and by_mask)/' ;;
    charge) change='s/if charge and batch>=alone/if charge and batch>alone/' ;;
    hit_order) change='s/if a\[p+j\]!=b\[q+j\]/if a[p+j]==b[q+j]/' ;;
    fallback_edge) change='s/return (cells!=0)==sparse/return (cells==0)==sparse/' ;;
  esac
  sed "$change" "$dir/law_check.lsrk" >"$dir/${mutant}_mutant.lsrk"
  if "$LASER" test "$dir/${mutant}_mutant.lsrk" >"$dir/${mutant}_mutant.log" 2>&1; then exit 1; fi
  grep -m1 'FAIL test_space_law_' "$dir/${mutant}_mutant.log"
done
python3 "$here/oracle/audit.py" "$dir" law_check
