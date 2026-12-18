#!/bin/sh
set -eu
for dir do
  clang -O3 -I"$dir" check.c "$dir"/lib.a -o "$dir"/check
  printf '%s ' "$dir"
  "$dir"/check
done
