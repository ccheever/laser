#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="$CARGO_TARGET_DIR/wgpu-mutations"
mkdir -p "$out"
for file in "$@"; do
  export WG_FILE="$file"
  kmutate "$file" --root . --run './check.sh replay' --out "$out/$file.tsv" > "$out/$file.log" 2>&1
  tail -4 "$out/$file.log"
done
