#!/usr/bin/env bash
set -eu
source /home/ccheever/k-port/lanes/game-input/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/input"
source oracle/env.sh
cat $(cat modules) > "$W/input.lsrk"
"$LASER" build "$W/input.lsrk" --target=native64 --lean --release --emit-abi "$W/abi" --static-lib "$W/libinput.a" > "$W/build.log"
head -3 "$W/build.log"
