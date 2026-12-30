#!/bin/sh
# The release build: sh build.sh [OUT]. Without OUT it writes shuttle.dylib here.
# With MADE=FOLDER the objects that it is linked from stay there, for verify.sh.
set -eu
cd "$(dirname "$0")"
laser=${LASER:-r/laser.py}
work=$(mktemp -d "$PWD/.build.XXXXXX")
trap 'rm -rf "$work"' EXIT
made=${MADE:-$work}
LASER_CACHE=${LASER_CACHE:-$work/cache}
export LASER_CACHE
# `--allow none` refuses C, instructions by hand, devices, and other files that have such things.
python3 -B "$laser" build shuttle.lsr --allow none -o "$made/shuttle.o"
python3 -B "$laser" build shuttle.lsr -o "$made/shuttle.h"
clang -arch arm64 -std=c11 -O3 -Wall -Wextra -Werror -I"$made" -c door.c -o "$made/door.o"
clang -arch arm64 -dynamiclib "$made/door.o" "$made/shuttle.o" -install_name @rpath/shuttle.dylib \
    -Wl,-exported_symbol,_ds_set -Wl,-exported_symbol,_ds_pull -Wl,-exported_symbol,_ds_dip -o "$made/shuttle.dylib"
cp "$made/shuttle.dylib" "${1:-shuttle.dylib}"
