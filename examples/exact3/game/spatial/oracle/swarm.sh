mkdir -p "$dir/swarm"
python3 oracle/swarm.py "$dir/swarm"
(
  cd "$RUST_TREE/game"
  libs=()
  for d in "$CARGO_TARGET_DIR"/debug/build/*/*/out "$CARGO_TARGET_DIR"/debug/deps; do
    if [[ -d $d ]]; then libs+=(-L "dependency=$d"); fi
  done
  for dep in core spatial data math; do libs+=(--extern "exact_game_$dep=$CARGO_TARGET_DIR/debug/libexact_game_$dep.rlib"); done
  rustc --edition 2021 -O -C debug-assertions=yes -C overflow-checks=yes "${libs[@]}" "$dir/swarm/capture.rs" -o "$dir/swarm/trace"
  cd "$dir/swarm"
  for name in move spawn chase; do : >"$name"; done
  ./trace
) | tee "$dir/swarm-hash.log"
cat types.lsrk points.lsrk vendor/math/types.lsrk vendor/math/turn.lsrk vendor/data/text.lsrk vendor/data/digest.lsrk digest.lsrk swarm.lsrk oracle/swarm.lsrk >"$dir/swarm_check.lsrk"
python3 oracle/swarm_vectors.py "$dir/swarm" >>"$dir/swarm_check.lsrk"
python3 oracle/script_vectors.py "$dir/vectors" survey >>"$dir/swarm_check.lsrk"
"$LASER" test "$dir/swarm_check.lsrk" 2>&1 | tee "$dir/swarm.log"
for mutant in size_roll chase_rate surveyed hex; do
  case "$mutant" in
    size_roll) change='s/if i==2: size=2.0/if i==2: size=4.0/' ;;
    chase_rate) change='s/let speed: f32=1.5/let speed: f32=1.0/' ;;
    surveyed) change='s/if op==0: q.distance=7.5/if op==0: q.distance=7.0/' ;;
    hex) change='s/if nybble>=10: code=87/if nybble>=10: code=55/' ;;
  esac
  sed "$change" "$dir/swarm_check.lsrk" >"$dir/${mutant}_mutant.lsrk"
  if "$LASER" test "$dir/${mutant}_mutant.lsrk" >"$dir/${mutant}_mutant.log" 2>&1; then exit 1; fi
  grep -m1 'FAIL test_space_swarm_' "$dir/${mutant}_mutant.log"
done
