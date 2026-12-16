# Return the binding's default instead of entering a single K function.
# Require the original case to detect the wrong result with all other K enabled.
: >"$dir/disabled-live.log"
for entry in project capability axis contact_order first_offer impact; do
  case_name=answers::every_query_answers_as_a_brute_scan_does
  log="$dir/disabled-$entry.log"
  if PORT_SKIP_ENTRY="game_space_$entry" cargo test --offline --locked -p exact-game-spatial --test spatial "$case_name" -- --exact >"$log" 2>&1; then exit 1; fi
  grep -q "^skipped game_space_$entry$" "$log"
  grep -q "^test $case_name ... FAILED" "$log"
  echo "game_space_$entry $case_name" >>"$dir/disabled-live.log"
done

# Seed an actual correct-answer replacement. The untouched case still
# passes, but this adapter must fail the very same disabled-entry gate.
(
  cp spatial/src/query.rs "$dir/query.saved"
  trap 'cp "$dir/query.saved" spatial/src/query.rs' EXIT
  python3 - "$RUST_TREE/game/spatial/src/query.rs" <<'PY'
from pathlib import Path
import sys
stock=next(line.strip() for line in Path(sys.argv[1]).read_text().splitlines() if 'hits.sort_unstable_by' in line)
for v in 'ab':
    stock=stock.replace(v+'.0','f64::from_bits('+v+'.bits)').replace(v+'.1',v+'.id')
p=Path('spatial/src/query.rs')
s=p.read_text()
start=s.index('let n = hits.len().try_into().unwrap();')
end=s.index('for &contact in hits.iter()',start)
assert 'k::game_space_contact_order(hits, n)' in s[start:end]
p.write_text(s[:start]+stock+'\n            '+s[end:])
PY
  PORT_SKIP_ENTRY=game_space_contact_order cargo test --offline --locked -p exact-game-spatial --test spatial "$case_name" -- --exact >"$dir/rust-answer.log" 2>&1 || { tail -50 "$dir/rust-answer.log"; exit 1; }
  grep -q "^test $case_name ... ok" "$dir/rust-answer.log"
  if grep -q '^skipped game_space_contact_order' "$dir/rust-answer.log"; then exit 1; fi
)
