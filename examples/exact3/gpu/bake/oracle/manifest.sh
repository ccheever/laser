#!/usr/bin/env bash
set -euo pipefail
for f in vendor/manifest/order vendor/manifest/oracle/adapter/*; do
    cmp "$f" "../${f#vendor/}"
done
while read -r file; do
    case "$file" in
        vendor/base/*) cat vendor/base/*/text.lsrk ;;
        vendor/device/*) cat "$file.lsrk" ;;
        *) cat "vendor/manifest/$file.lsrk" ;;
    esac
    echo
done < vendor/manifest/order >"$S/gm.lsrk"
"$LASER" build "$S/gm.lsrk" --target=native64 --release --lean --emit-abi "$S/abi" --static-lib "$S/libgm.a" >"$S/gm-build.log"
head -1 "$S/gm-build.log"
