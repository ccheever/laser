#!/usr/bin/env bash
set -u
set -o pipefail
cd "$(dirname "$0")/.."
source ../oracle/env.sh
export TMPDIR="$CARGO_TARGET_DIR/ce-drawing"
mkdir -p "$TMPDIR" oracle/sweeps
export CE_DRAW_SHARED="$(cd .. && pwd)"
for name in "$@"; do
    export CE_DRAW_MODULE="$name"
    kmutate "$name.lsrk" --root . --fast 'python3 -B oracle/fast.py' --run 'python3 -B oracle/mutant.py' --seed 1 --max 40 --jobs 2 --out "oracle/sweeps/${name##*/}.tsv"
    result=$?
    if [[ $result -gt 1 ]]; then exit "$result"; fi
    printf "%s\n" "$K_PIN" >"oracle/sweeps/${name##*/}.pin"
    python3 -B oracle/samples.py "$name.lsrk" || exit 1
done
