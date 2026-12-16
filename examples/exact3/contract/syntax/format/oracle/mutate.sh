#!/usr/bin/env bash
set -eu
cd "$FMT_GROUP"
out=$(mktemp -d "$FMT_WORK/mutations.XXXXXXXX")
while read -r f; do
  export FMT_FILE="$f"
  kmutate "$f" --root . --jobs 1 --seed 41 --max 2 --run 'bash oracle/wasm.sh' --out "$out/$f.tsv" || test -s "$out/$f.tsv"
done <sources.txt
python3 "$FMT_GROUP/oracle/mutations.py" "$out"
