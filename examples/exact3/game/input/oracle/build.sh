#!/usr/bin/env bash
set -eu
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cat $(cat modules) > "$W/input.lsrk"
"$LASER" build "$W/input.lsrk" --target=native64 --lean --release --emit-abi "$W/abi" --static-lib "$W/libinput.a" > "$W/build.log"
head -3 "$W/build.log"
