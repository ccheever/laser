#!/usr/bin/env bash
set -eu
cd "$FMT_GROUP"
mkdir -p "$FMT_WORK/mutations"
for f in $(cat sources.txt); do
  export FMT_FILE="$f"
  kmutate "$f" --root . --jobs 1 --seed 41 --max 2 --run 'bash oracle/wasm.sh' --out "$FMT_WORK/mutations/$f.tsv" || test -s "$FMT_WORK/mutations/$f.tsv"
done
