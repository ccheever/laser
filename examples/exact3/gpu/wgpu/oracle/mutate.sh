#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="$CARGO_TARGET_DIR/wgpu-mutations"
mkdir -p "$out"
if [[ $# == 0 ]]; then
  set -- attachments.lsrk browser.lsrk convert.lsrk diagnostic.lsrk directory.lsrk execute.lsrk lib.lsrk \
         submit.lsrk surfaces.lsrk upload.lsrk window.lsrk platform.lsrk
fi
for file in "$@"; do
  export WG_FILE="$file"
  rm -f "$out/$file.tsv"
  result=0
  kmutate "$file" --root . --seed 1 --jobs 2 --run './check.sh replay' \
    --out "$out/$file.tsv" > "$out/$file.log" 2>&1 || result=$?
  tail -4 "$out/$file.log"
  grep -q '0 timed out' "$out/$file.log" || exit 1
  if [[ $result != 0 ]]; then grep -q '  SURVIVED ' "$out/$file.log" || exit "$result"; fi
  python3 -B oracle/mutations.py "$out" "$file"
done
