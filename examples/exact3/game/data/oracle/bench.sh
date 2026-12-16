#!/bin/bash
set -euo pipefail
here="$PWD"
"$LASER" build "$S/gd.lsrk" --release --lean --target=native64 --emit-abi "$S/abi" --json >"$S/build.json"
clang -std=c11 -O3 -ffp-contract=off -c "$S/abi/gd.c" -o "$S/gd.o"
cd "$RUST_TREE/game"
python3 "$here/oracle/artifacts.py" release exact-game-data > "$S/bench.args"
paths=()
while IFS= read -r flag; do paths+=("$flag"); done < "$S/bench.args"
rustc --edition=2021 -Copt-level=3 -Coverflow-checks=yes "$here/oracle/bench.rs" \
  "${paths[@]}" -Clink-arg="$S/gd.o" -o "$S/digest"
if [[ $(uname) == Darwin ]]; then
    command time -l "$S/digest" 2>&1 | tee "$S/measurements.txt"
else
    "$S/digest" | tee "$S/measurements.txt"
fi
