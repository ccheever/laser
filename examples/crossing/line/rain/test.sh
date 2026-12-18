#!/bin/sh
set -eu
export PATH=/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH TMPDIR="$PWD"
./build.sh
clang -Wall -Wextra -Werror -O2 -fno-modules -mcpu=native -o test test.c rust.o
./test
