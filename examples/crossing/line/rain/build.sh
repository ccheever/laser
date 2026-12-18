#!/bin/sh
set -eu
export PATH=/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH TMPDIR="$PWD"
rustc -O -C target-cpu=native -C panic=abort --edition=2024 --crate-type=lib --emit=obj -o rust.o rust.rs
undefined=$(nm -u rust.o)
if [ -n "$undefined" ]; then
  printf '%s\n' "$undefined" >&2
  exit 1
fi
