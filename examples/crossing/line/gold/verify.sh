#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PATH=/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH
dir=$(mktemp -d ./verify.XXXXXX)
trap 'rm -f "$dir/replay.o" "$dir/test" && rmdir "$dir"' EXIT
clang -c asm.S -o "$dir/replay.o"
cmp asm.o "$dir/replay.o"
clang -Wall -Wextra -O3 -mcpu=native test.c asm.o -o "$dir/test"
"$dir/test" "$@"
