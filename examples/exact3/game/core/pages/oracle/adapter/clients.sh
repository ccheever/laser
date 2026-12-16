# Link identical clients to the two cargo builds. The stock client is
# also a real all-Rust substitution with no Pages ABI in the executable.
set -euo pipefail
cd "$w"
for side in stock linked; do
    metadata="$w/stock-release.jsonl"
    if [[ $side == linked ]]; then metadata="$w/linked.jsonl"; fi
    libs=()
    while IFS= read -r flag; do libs+=("$flag"); done < <(python3 "$g/oracle/deps.py" "$metadata")
    core=$(python3 - "$metadata" <<'PY'
import json, sys
paths=[f for r in map(json.loads,open(sys.argv[1])) if r.get('target',{}).get('name')=='exact_game_core' for f in r.get('filenames',[]) if f.endswith('.rlib')]
assert len(paths)==1,paths
print(paths[0])
PY
)
    for client in dispatch retained borrowed; do
        rustc --edition 2021 -O -C overflow-checks=yes "${libs[@]}" -Lnative="$w" --extern "exact_game_core=$core" "$g/oracle/$client.rs" -o "$side-$client"
    done
    if [[ $side == stock ]]; then
        while read -r entry rest; do
            IGNORE_ENTRY="$entry" rustc --edition 2021 --cfg stock_control -C overflow-checks=yes \
                "${libs[@]}" --extern "exact_game_core=$core" "$g/oracle/dispatch.rs" -o "ignore-$entry"
        done < "$g/oracle/adapter/dispatch.txt"
    fi
    PAGES_TRACE=all "./$side-dispatch" >"$side.answers" 2>"$side.calls"
    "./$side-borrowed" > "$side.borrowed"
    "./$side-retained" >"$side.csv"
done
cmp stock.answers linked.answers
cmp stock.borrowed linked.borrowed
python3 "$g/oracle/adapter/causal.py"
