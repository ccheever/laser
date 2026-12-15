# Sourced by check.sh. Reuse the pinned dev-dependency for metadata.
export CARGO=$(command -v cargo)
python3 "$src/oracle/boundaries.py"
python3 "$src/oracle/deps.py" "$work/lower.jsonl" serde_json > "$work/boundary-deps"
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < "$work/boundary-deps"
rustc --edition 2021 -C opt-level=0 -C lto=fat "${libs[@]}" "$src/oracle/boundaries.rs" -o "$work/boundaries"
"$work/boundaries" > "$work/boundaries.tsv"
cat "$work/boundaries.tsv" >> "$work/vectors.tsv"
