#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
base=${1:?pinned source root}
game=${2:?overlaid game directory}
libs=${3:?library directory}
out=${4:?new output directory}
mkdir -p "$out"
rustc --edition 2021 -O -C overflow-checks=yes --crate-name oracle --crate-type rlib "$base/game/data/src/lib.rs" -o "$out/liboracle.rlib"
rustc --edition 2021 -O -C overflow-checks=yes --crate-name game_k --crate-type rlib "$game/game-k/lib.rs" -L native="$libs" -o "$out/libgame_k.rlib"
rustc --edition 2021 -O -C overflow-checks=yes --test "$here/differential.rs" --extern game_k="$out/libgame_k.rlib" --extern oracle="$out/liboracle.rlib" -o "$out/differential"
"$out/differential"
"$LASER" build "$here/check.lsrk" --exe "$out/check" --release --json
python3 - "$out/check" <<'PY'
import subprocess,sys
for raw, expected in [(b"",0x593d86ad4c9212a1),((1).to_bytes(8,'little'),0x3b8da4395d5c264e)]:
    halves=[int(subprocess.check_output([sys.argv[1],str(part)],input=raw)) for part in [0,1]]
    assert halves[0] | halves[1]<<32 == expected
print("Standalone digest matched both engine vectors.")
PY
if [[ -e "$libs/game" ]]; then
  rustc --edition 2021 -O -C overflow-checks=yes --test "$here/edge_test.rs" --extern game_k="$out/libgame_k.rlib" -o "$out/edge_test"
  "$out/edge_test"
fi
