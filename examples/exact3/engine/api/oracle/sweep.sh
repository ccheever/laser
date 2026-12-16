#!/usr/bin/env bash
set -euo pipefail
export EA_PILOT="$EA_BUILD/pilot"
out="$EA_BUILD/scan"
mkdir -p "$out"
for src in "$@"; do
    key="${src//\//_}"
    echo "$src"
    rm -f "$out/$key.tsv"
    run='bash oracle/fault-test.sh'
    if [[ $src == oracle/matrix.lsrk ]]; then run+=' matrix'; fi
    if [[ $src == wire.lsrk || $src == collections.lsrk ]]; then run+=' bounds'; fi
    fast="bash oracle/fault-test.sh fast $src"
    if [[ $src == oracle/matrix.lsrk ]]; then fast="$run"; fi
    kmutate "$src" --root . --max 40 --jobs 2 --timeout 300 --fast "$fast" --run "$run" --out "$out/$key.tsv" > "$out/$key.log" 2>&1 || {
        if [[ ! -s "$out/$key.tsv" ]] || ! grep -q '0 timed out,' "$out/$key.log"; then
            cat "$out/$key.log"
            exit 1
        fi
    }
    grep -E "seeded,|no .*faults" "$out/$key.log" || cat "$out/$key.log"
done
