#!/bin/bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
src=$(mktemp -d .owner.XXXXXXXX)
trap 'rm -f "$src/payload.lsrk" "$src/sealed_owner.lsrk"; rmdir "$src"' EXIT
ln ../../shared/payload.lsrk sealed_owner.lsrk "$src/"
out=$(mktemp -d "$CARGO_TARGET_DIR/content-owner.XXXXXXXX")
"$LASER" build "$src/sealed_owner.lsrk" --owner GcSealedRoot --release --lean --emit-abi "$out/abi" --static-lib "$out/libseal.a"
