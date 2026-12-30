#!/bin/sh
# Makes market.dylib from market.lsr, with `run` as a C function
cd "$(dirname "$0")" || exit 1
export LASER_CACHE="$PWD/cache"
exec python3 -B r/laser.py build --whole market.lsr -o market.dylib
