#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
if [ "$#" -eq 0 ]; then exec ./check.sh mutate; fi
table="$1"
export TMPDIR="$CARGO_TARGET_DIR/apple_origin_mutate"
mkdir -p "$TMPDIR"
shift
rm -f "$table"
for file in "$@"; do
  case "$file" in
    location) mode="sample url" ;;
    owner) mode=owner ;;
    presentation) mode="sample view" ;;
    queue) mode="sample fifo" ;;
    *) mode="sample $file" ;;
  esac
  result=0
  output="$TMPDIR/$file.tsv"
  rm -f "$output"
  command='if [ -n "$AO_SHELL_ENV" ]; then . "$AO_SHELL_ENV"; fi; CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./check.sh'
  fast="$command $mode"
  case "$mode" in
    owner) verify="$fast" ;;
    *) verify="$fast && $command ${mode#sample }" ;;
  esac
  kmutate "$file.lsrk" --root . --jobs 2 --seed 1 --max 40 --fast "$fast" --run "$verify" --out "$output" || result=$?
  if [ "$result" -ne 0 ] && ! grep -q SURVIVED "$output"; then exit "$result"; fi
  if [ ! -e "$table" ]; then head -n 1 "$output" > "$table"; fi
  tail -n +2 "$output" >> "$table"
done
