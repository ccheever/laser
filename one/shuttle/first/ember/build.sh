#!/bin/sh
# sh build.sh [FOLDER]: the release build. It puts shuttle.dylib into FOLDER, or here.
set -eu
cd "$(dirname "$0")"
out=${1:-.}
laser=${LASER:-r/laser.py}
LASER_CACHE=${LASER_CACHE:-$PWD/tmp/cache}
LASER_TURNS=1                                               # each loop ships as it is written, and as the prover sees it
export LASER_CACHE LASER_TURNS
mkdir -p "$LASER_CACHE" "$out/parts"
# All checks stay in. `none`: no C, no instructions by hand and nothing random in shuttle.lsr.
python3 -B "$laser" build shuttle.lsr --allow none -o "$out/parts/shuttle.o"
python3 -B "$laser" build shuttle.lsr -o "$out/parts/doors.h"
clang -O3 -Wall -Wextra -Werror -I "$out/parts" -c door.c -o "$out/parts/door.o"
clang -dynamiclib "$out/parts/door.o" "$out/parts/shuttle.o" -o "$out/shuttle.dylib" \
    -install_name @rpath/shuttle.dylib \
    -Wl,-exported_symbol,_ds_set -Wl,-exported_symbol,_ds_pull -Wl,-exported_symbol,_ds_dip
