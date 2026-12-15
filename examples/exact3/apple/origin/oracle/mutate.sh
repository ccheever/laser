#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/apple_origin_mutate"
mkdir -p "$TMPDIR"
table="$TMPDIR/sweep.tsv"
for file in attempt begin clock collection directory lib location owner presentation queue; do
  case "$file" in
    begin|directory|collection) mode="$file" ;;
    clock) mode=clock ;;
    location) mode=url ;;
    owner) mode=owner ;;
    presentation) mode=view ;;
    queue) mode=fifo ;;
    *) mode=replay ;;
  esac
  kmutate "$file.lsrk" --root . --run "CARGO_TARGET_DIR=\$KMUTATE_ROOT/target ./check.sh $mode" --out "$TMPDIR/$file.tsv"
  if [ "$file" = attempt ]; then head -n 1 "$TMPDIR/$file.tsv" > "$table"; fi
  tail -n +2 "$TMPDIR/$file.tsv" >> "$table"
done
if grep -q SURVIVED "$table"; then exit 1; fi
cp "$table" mutation-sweep.tsv
