#!/bin/bash
# Only takes a new path. The export and both project trees stay untouched.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
dest=${1:?new absolute path}
libs=${2:?absolute library directory}
test ! -e "$dest"
test "$(cat "$GAME_ROOT/pin")" = d446a92f8d1c2ada8818030356a47d1a8decef19
cp -cR "$GAME_ROOT/base" "$dest"
cd "$dest/game"
if [[ -e "$libs/shape" ]]; then
  patch -s -p1 < "$here/spatial/spatial.patch"
  python3 "$here/link.py" "$dest/game" "$libs"
  mkdir -p spatial/examples/reference
  cp "$GAME_ROOT/base/game/spatial/src/shape.rs" spatial/examples/reference/
  cp "$here/spatial/"{space_trial,space_diff,space_wasm}.rs spatial/examples/
  printf '\n[[example]]\nname = "space_wasm"\ncrate-type = ["cdylib"]\n' >> spatial/Cargo.toml
  exit 0
fi
if [[ -e "$libs/exm1" ]]; then
  patch -s -p1 < "$here/music/music.patch"
  python3 "$here/link.py" "$dest/game" "$libs"
  mkdir -p music/examples/control
  cp "$GAME_ROOT/base/game/music/src/"{codec,scheduler,stream}.rs music/examples/control/
  cp "$here/music/"{music_trial,music_diff,music_edges,blocks}.rs music/examples/
  exit 0
fi
patch -s -p1 < "$here/canonical.patch"
if [[ -e "$libs/game" || -e "$libs/geometry" ]]; then
  patch -s -p1 < "$here/geometry.patch"
fi
if [[ -e "$libs/game" ]]; then
  patch -s -p1 < "$here/motion.patch"
fi
python3 "$here/link.py" "$dest/game" "$libs"
cp "$here"/{game_trial,geometry_trial,motion_trial,trace,projection}.rs fixtures/drift/examples/
