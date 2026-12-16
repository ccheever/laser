# Return the binding's default instead of entering a single K function.
# Require the original case to detect the wrong result with all other K enabled.
: >"$dir/disabled-live.log"
for entry in capability axis contact_order first_offer impact; do
  case_name=answers::every_query_answers_as_a_brute_scan_does
  log="$dir/disabled-$entry.log"
  if PORT_SKIP_ENTRY="game_space_$entry" cargo test --offline --locked -p exact-game-spatial --test spatial "$case_name" -- --exact >"$log" 2>&1; then exit 1; fi
  grep -q "^skipped game_space_$entry$" "$log"
  grep -q "^test $case_name ... FAILED" "$log"
  echo "game_space_$entry $case_name" >>"$dir/disabled-live.log"
done
