#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
source ../oracle/env.sh
export TMPDIR="$CARGO_TARGET_DIR/ce-drawing"
mkdir -p "$TMPDIR" oracle/sweeps
if [[ $# == 6 ]]; then printf "%s\n" "$K_PIN" >oracle/sweeps/compiler.txt; fi
for name in "$@"; do
    export CE_DRAW_MODULE="$name"
    kmutate "$name.lsrk" --root . --run 'python3 -B oracle/mutant.py' --seed 1 --max 40 --jobs 1 --out "oracle/sweeps/${name##*/}.tsv"
done
