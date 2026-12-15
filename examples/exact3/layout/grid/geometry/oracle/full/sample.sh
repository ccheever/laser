#!/bin/bash
set -eu
cd "$(dirname "$0")/../.."
export GD_GRID="$(cd .. && pwd)" TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1
sample="$CARGO_TARGET_DIR/geometry-sample"
mkdir -p "$sample"
while read -r file; do
    kmutate "$file" --root . --max 4 --jobs 1 --seed 1 --out "$sample/$file.tsv" --run 'python3 oracle/full/fault.py'
done < SOURCES
awk 'FNR==1 && NR!=1 {next} {print}' "$sample"/*.lsrk.tsv > oracle/full/kmutate.tsv
