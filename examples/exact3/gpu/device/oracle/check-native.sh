#!/bin/bash
source /home/ccheever/k-port/lanes/gpu-device/lane-env.sh
set -euo pipefail
"$LASER" verify "$S/device.lsrk" --lean --target=native64 >"$S/verify.log" 2>&1
"$LASER" build "$S/device.lsrk" --release --lean --target=native64 --emit-abi "$S/abi" --static-lib "$S/libgd.a" >"$S/build.log" 2>&1
head -3 "$S/build.log"
