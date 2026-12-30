#!/bin/sh
# The release build: sh build.sh [OUT], with OUT = shuttle.dylib if nothing is said.
set -eu
cd "$(dirname "$0")"
laser=${LASER:-r/laser.py}
out=${1:-shuttle.dylib}
parts=$(mktemp -d "$PWD/.build.XXXXXX")
trap 'rm -rf "$parts"' EXIT
LASER_CACHE=${LASER_CACHE:-$parts/cache}
export LASER_CACHE
# Every check stays in, and each loop ships turn by turn, as `stops` looks at it. It is refused if there is an `extern` or a `raw` function, or a promise of `ships` is broken.
LASER_TURNS=1 python3 -B "$laser" build shuttle.lsr --allow none -o "$parts/shuttle.o"
python3 -B "$laser" build shuttle.lsr -o "$parts/shuttle.h"
clang -arch arm64 -O3 -Wall -Wextra -Werror -I"$parts" -dynamiclib -install_name @rpath/shuttle.dylib \
    -Wl,-exported_symbol,_ds_set -Wl,-exported_symbol,_ds_pull -Wl,-exported_symbol,_ds_dip \
    door.c "$parts/shuttle.o" -o "$parts/shuttle.dylib"
mv "$parts/shuttle.dylib" "$out"
