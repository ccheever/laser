#!/bin/bash
set -eu
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/location}/lane-env.sh"
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
cd "$LANE_ROOT/laser/examples/exact3/location"
while read -r module; do expand -t 2 "$module.lsrk"; echo; done < modules > "$S/location.lsrk"
cat oracle/replay.lsrk >> "$S/location.lsrk"
"$LASER" build "$S/location.lsrk" --target=native64 --release --lean --emit-abi "$S/native" > "$S/build.log"
head -3 "$S/build.log"
clang -std=c11 -ffp-contract=off -O3 -I"$S/native" "$S/native/location.c" oracle/replay.c -o "$S/replay"
