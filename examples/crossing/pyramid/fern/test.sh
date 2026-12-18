#!/bin/sh
set -eu
export TMPDIR=$PWD
d=${1:-native}
clang -O3 -I"$d" test.c "$d"/lib.a -o "$d"/test
otool -tvV "$d"/test > "$d"/linked.s
"$d"/test "${2:-3}"
