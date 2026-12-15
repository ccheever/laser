#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/apple_origin_mutate"
mkdir -p "$TMPDIR"
table="$TMPDIR/sweep.tsv"
for file in attempt begin clock collection diagnostic directory lib location owner presentation queue; do
  case "$file" in
    lib|attempt|begin|diagnostic|directory|collection) mode="$file" ;;
    clock) mode=clock ;;
    location) mode=url ;;
    owner) mode=owner ;;
    presentation) mode=view ;;
    queue) mode=fifo ;;
    *) mode=replay ;;
  esac
  result=0
  kmutate "$file.lsrk" --root . --run "CARGO_TARGET_DIR=\$KMUTATE_ROOT/target ./check.sh $mode" --out "$TMPDIR/$file.tsv" || result=$?
  if [ "$result" -ne 0 ] && ! grep -q SURVIVED "$TMPDIR/$file.tsv"; then exit "$result"; fi
  if [ "$file" = attempt ]; then head -n 1 "$TMPDIR/$file.tsv" > "$table"; fi
  tail -n +2 "$TMPDIR/$file.tsv" >> "$table"
done
python3 -B oracle/seeds.py "$table"
cp "$table" mutation-sweep.tsv
