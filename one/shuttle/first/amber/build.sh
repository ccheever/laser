#!/bin/sh
# The release build: sh build.sh [LIBRARY]
set -eu
out=${1:-shuttle.dylib}
case $out in /*) ;; *) out=$PWD/$out ;; esac
cd "$(dirname "$0")"
laser=${LASER:-r/laser.py}
[ -f "$laser" ] || laser=../r/laser.py
made=$(mktemp -d "$PWD/.build.XXXXXX")
trap 'rm -rf "$made"' EXIT
export LASER_CACHE="${LASER_CACHE:-$made/cache}"
# Laser to C, with every check, and refused if anything in it is C, assembly or a device.
# LASER_TURNS=1: each loop once, as it is written.
LASER_TURNS=1 python3 -B "$laser" build shuttle.lsr --allow none -o "$made/core.c"
# The flags that laser.py itself builds a library with, but only what door.c names is visible.
clang -target arm64-apple-macos14 -O3 -w -fno-strict-aliasing -ffp-contract=off -fno-stack-protector -fPIC -fvisibility=hidden \
    -I "$made" -dynamiclib -Wl,-dead_strip -install_name @rpath/shuttle.dylib door.c -o "$made/shuttle.dylib"
mv "$made/shuttle.dylib" "$out"
