#!/bin/sh
# Makes market.dylib from market.lsr.
set -e
cd "$(dirname "$0")"
export LASER_CACHE="${LASER_CACHE:-$PWD/tmp/laser-cache}"
mkdir -p "$LASER_CACHE"
python3 -B r/laser.py build market.lsr -o market.dylib
