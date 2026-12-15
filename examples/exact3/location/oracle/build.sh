#!/usr/bin/env bash
set -eu
while read -r module; do expand -t 2 "$module.lsrk"; echo; done < modules > "$S/location.lsrk"
cat oracle/replay.lsrk >> "$S/location.lsrk"
"$LASER" build "$S/location.lsrk" --target=native64 --release --lean --emit-abi "$S/native" > "$S/build.log"
head -3 "$S/build.log"
clang -std=c11 -ffp-contract=off -O3 -I"$S/native" "$S/native/location.c" oracle/replay.c -o "$S/replay"
