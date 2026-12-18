#!/bin/sh
set -eu
. ./env.sh
dir=${1:-native}
clang -std=gnu11 -O3 -I "$dir" test.c "$dir/lib.a" -o "$dir/test"
"$dir/test"
clang -std=gnu11 -O3 -I "$dir" bench.c "$dir/lib.a" -o "$dir/bench"
