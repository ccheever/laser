#!/bin/bash
set -euo pipefail
python3 oracle/harvest.py
here=$PWD
cd "$RUST_TREE/game"
python3 "$here/oracle/artifacts.py" debug exact-game-data exact-game-core > "$S/vectors.args"
paths=()
while IFS= read -r flag; do paths+=("$flag"); done < "$S/vectors.args"
rustc --edition=2021 -Copt-level=1 -Cdebug-assertions=yes -Coverflow-checks=yes \
  "${paths[@]}" "$here/oracle/vectors.rs" -o "$S/harvest"
"$S/harvest" >"$S/vectors.txt"
cut -d' ' -f1 "$S/vectors.txt" | sort | uniq -c
