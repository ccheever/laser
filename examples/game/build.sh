#!/bin/bash
# Build verified libraries with no Exact3 or Rust inputs.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?absolute destination directory}
test ! -e "$out"
mkdir -p "$out"
stage=${2:-motion}
case "$stage" in
  canonical) modules="digest codec";;
  geometry) modules="digest codec geometry";;
  spatial)
    modules=shape
    here="$here/spatial"
    cat "$here/shape.lsrk" "$here/roots.lsrk.in" > "$out/roots.lsrk"
    "$LASER" verify "$out/roots.lsrk" --lean --json > "$out/roots-check.json"
    "$LASER" build "$out/roots.lsrk" --release --exe "$out/roots" --json > "$out/roots.json"
    test "$("$out/roots" </dev/null)" = 0
    ;;
  music)
    modules="exm1 stream schedule"
    here="$here/music"
    cat "$here/"{exm1,stream,schedule}.lsrk "$here/acceptance.lsrk.in" > "$out/acceptance.lsrk"
    "$LASER" verify "$out/acceptance.lsrk" --lean --json > "$out/acceptance-check.json"
    "$LASER" build "$out/acceptance.lsrk" --release --exe "$out/acceptance" --json > "$out/acceptance.json"
    test "$("$out/acceptance" </dev/null)" = 0
    cat "$here/exm1.lsrk" "$here/block.lsrk.in" > "$out/block.lsrk"
    "$LASER" verify "$out/block.lsrk" --lean --json > "$out/block-check.json"
    "$LASER" build "$out/block.lsrk" --release --exe "$out/block" --json > "$out/block.json"
    ;;
  motion)
    modules=game
    cat "$here"/{digest,codec,geometry,turn}.lsrk "$here/motion.lsrk.in" > "$out/game.lsrk"
    cp "$here/drift.lsrk.in" "$out/drift.lsrk"
    "$LASER" build "$out/drift.lsrk" --release --exe "$out/drift" --json >"$out/drift.json"
    ;;
  *) echo "Expected canonical, geometry, motion, music or spatial" >&2; exit 2;;
esac
for module in $modules; do
  src="$here/$module.lsrk"
  if [[ "$module" == game ]]; then src="$out/game.lsrk"; fi
  "$LASER" verify "$src" --lean --json >"$out/$module.verify.json"
  "$LASER" build "$src" --lean --release --emit-abi "$out/$module" \
    --static-lib "$out/libgame_${module}_arm.a" --json >"$out/$module.build.json"
  c="$out/$module/$module.c"
  clang -O3 -ffp-contract=off -std=c11 --target=x86_64-apple-darwin -isysroot "$(xcrun --show-sdk-path)" -c "$c" -o "$out/$module.x86.o"
  llvm-ar rcs "$out/libgame_${module}_x86.a" "$out/$module.x86.o"
  clang -O3 -ffp-contract=off -std=c11 --target=wasm32-unknown-unknown -ffreestanding -DLASER_FREESTANDING -c "$c" -o "$out/$module.wasm.o"
  llvm-ar rcs "$out/libgame_${module}_wasm.a" "$out/$module.wasm.o"
done
