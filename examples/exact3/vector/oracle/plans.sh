# Use the paths from this Cargo invocation for the dev dependencies.
cargo test --locked --offline --release -p exact-vector --test lowering --no-run --message-format=json > "$work/lower.jsonl"
python3 "$src/oracle/deps.py" "$work/lower.jsonl" contract exact_vector exact_plan exact_svg_parse > "$work/plan-deps"
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < "$work/plan-deps"
rustc --edition 2021 -A dead_code -C opt-level=0 -C lto=fat "${libs[@]}" "$src/oracle/plans.rs" -o "$work/plans"
"$work/plans" >> "$work/vectors.tsv" 2>> "$work/math.log" || { tail -20 "$work/math.log" >&2; exit 1; }
