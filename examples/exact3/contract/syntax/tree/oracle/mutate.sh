#!/usr/bin/env bash
set -euo pipefail
# kmutate copies this directory. Read the joined prerequisites once.
if [[ -n ${KMUTATE_ROOT:-} ]]; then
  cat "$TREE_BASE" $(cat sources.txt) tests.lsrk oracle/vectors.lsrk > checks.lsrk
  python3 -B -c 'import sys
sys.path.insert(0,"oracle")
import mutations as m
open("trial.lsrk","w").write(m.select(m.source,".*"))'
  "$LASER" test trial.lsrk
  exit
fi
export TREE_BASE="$PWD/syntax.lsrk"
cd "$group_src"
while read -r file; do
  kmutate "$file" --root . --run 'source "$LANE_ROOT/lane-env.sh" && bash oracle/mutate.sh' --out "$here/$file.tsv" "$@"
done <sources.txt
