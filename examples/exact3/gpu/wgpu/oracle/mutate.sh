#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="$CARGO_TARGET_DIR/wgpu-mutations"
mkdir -p "$out"
if [[ $# == 0 ]]; then
  set -- $(python3 -B oracle/mutations.py changed)
fi
for file in "$@"; do
  [[ "$file" =~ ^[a-z]+\.lsrk$ ]] && [[ -f "$file" ]] || exit 2
  if python3 -B oracle/mutations.py current "$file"; then
    echo "$file matches the recorded sweep"
    continue
  fi
  rm -f "$out/$file.tsv" "$out/$file.json"
  result=0
  kmutate "$file" --root . --seed 1 --max 40 --jobs 2 \
    --fast "WG_FILE=$file ./check.sh replay" --run './check.sh replay' \
    --out "$out/$file.tsv" > "$out/$file.log" 2>&1 || result=$?
  tail -5 "$out/$file.log"
  grep -q '0 timed out' "$out/$file.log" || exit 1
  if [[ $result != 0 ]]; then grep -q '  SURVIVED ' "$out/$file.log" || exit "$result"; fi
  python3 -B oracle/mutations.py seal "$out" "$file"
done
