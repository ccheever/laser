#!/bin/sh
# The release build: `sh build.sh [FOLDER]` makes shuttle.dylib in FOLDER, or here. verify.sh runs this one too.
set -eu
cd "$(dirname "$0")"
to=${1:-.}
if [ -z "${LASER:-}" ]; then
    if [ -f r/laser.py ]; then LASER=r/laser.py; else LASER=../r/laser.py; fi
fi
work=$(mktemp -d "$PWD/.build.XXXXXX")
trap 'rm -rf "$work"' EXIT
LASER_CACHE=${LASER_CACHE:-$work}
export LASER_CACHE
# `--allow none` refuses C, instructions and devices in the source, and ships no body but the one that is proved.
python3 -B "$LASER" build shuttle.lsr --allow none -o "$work/shuttle.o"
python3 -B "$LASER" build shuttle.lsr -o "$work/shuttle.h"
clang -std=c11 -O3 -Wall -Wextra -Werror -I"$work" -dynamiclib boundary.c "$work/shuttle.o" \
    -Wl,-exported_symbol,_ds_set -Wl,-exported_symbol,_ds_pull -Wl,-exported_symbol,_ds_dip \
    -install_name @rpath/shuttle.dylib -o "$work/shuttle.dylib"
if [ "$to" != . ]; then mv "$work/shuttle.h" "$to/shuttle.h"; fi
mv "$work/shuttle.dylib" "$to/shuttle.dylib"
