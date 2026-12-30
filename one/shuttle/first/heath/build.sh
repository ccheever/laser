#!/bin/sh
# The release build: sh build.sh [OUT.dylib]
# shuttle.lsr becomes an object, with every check left in, and door.c is linked in front of it.
set -eu
cd "$(dirname "$0")"
laser=${LASER:-r/laser.py}
out=${1:-shuttle.dylib}
work=$(mktemp -d "$PWD/.build.XXXXXX")
trap 'rm -rf "$work"' EXIT
LASER_CACHE=${LASER_CACHE:-$work}
LASER_TURNS=1                                           # loops ship as they are written. These are short, and faster so
export LASER_CACHE LASER_TURNS
python3 -B "$laser" build shuttle.lsr -o "$work/shuttle.h"
python3 -B "$laser" build shuttle.lsr --allow none -o "$work/shuttle.o"
clang -O3 -std=c11 -Wall -Wextra -Wconversion -Werror -I "$work" -c door.c -o "$work/door.o"
(cd "$work" && clang -dynamiclib door.o shuttle.o -o shuttle.dylib -install_name @rpath/shuttle.dylib \
	-Wl,-exported_symbol,_ds_set -Wl,-exported_symbol,_ds_pull -Wl,-exported_symbol,_ds_dip)
mv "$work/shuttle.dylib" "$out"
