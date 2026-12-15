#!/bin/bash
source /home/ccheever/k-port/lanes/gpu-device/lane-env.sh
set -euo pipefail
"$LASER" build "$S/device.lsrk" --release --lean --force-all-checks --target=native64 --emit-abi "$S/forced" >"$S/forced.log" 2>&1
clang -std=c11 -O1 -ffp-contract=off -fsanitize=address,undefined -fno-sanitize-recover=all -I "$S/forced" oracle/check.c "$S/forced/device.c" -lm -o "$S/sanitize"
cd "$S"
./sanitize
