#!/usr/bin/env bash
set -eu
source /home/ccheever/k-port/lanes/game-input/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/input"
source oracle/env.sh
cat $(cat modules) tests/*.lsrk oracle/replay.lsrk "$W/${1:-vectors}.lsrk" > "$W/replay.lsrk"
"$LASER" test "$W/replay.lsrk" --target=native64
