#!/bin/sh
# The release build: sh build.sh [OUT]. It makes shuttle.dylib if OUT isn't given. verify.sh builds with this too.
set -eu
cd "$(dirname "$0")"
out=${1:-shuttle.dylib}
laser=${LASER:-r/laser.py}
mkdir -p tmp
export LASER_CACHE="${LASER_CACHE:-$PWD/tmp/cache}"
export LASER_TURNS=1                                    # every loop ships as it is written, and none in blocks of turns
work=$(mktemp -d "$PWD/tmp/build.XXXXXX")
trap 'rm -rf "$work"' EXIT
# --allow none: no C, no instructions by hand, no other file. All checks stay in.
python3 -B "$laser" build shuttle.lsr --allow none -o "$work/laser.o"
python3 -B "$laser" build shuttle.lsr -o "$work/doors.h"
# Laser's functions get the names door_..., so that boundary.c can have those of SPEC.md.
ld -r -x -arch arm64 "$work/laser.o" -o "$work/doors.o" \
    -alias _ds_set _door_set -alias _ds_pull _door_pull -alias _ds_dip _door_dip \
    -exported_symbol _door_set -exported_symbol _door_pull -exported_symbol _door_dip
clang -O3 -arch arm64 -Wall -Wextra -Werror -I "$work" -dynamiclib boundary.c "$work/doors.o" -o "$work/out.dylib" \
    -Wl,-install_name,@rpath/shuttle.dylib \
    -Wl,-exported_symbol,_ds_set -Wl,-exported_symbol,_ds_pull -Wl,-exported_symbol,_ds_dip
mv "$work/out.dylib" "$out"
