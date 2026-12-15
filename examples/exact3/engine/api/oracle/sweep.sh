#!/usr/bin/env bash
set -euo pipefail
export EA_PILOT="$EA_BUILD/pilot"
out="$EA_BUILD/scan"
mkdir -p "$out"
for src in "$@"; do
    key="${src//\//_}"
    echo "$src"
    rm -f "$out/$key.tsv"
    kmutate "$src" --root . --run 'bash oracle/fault-test.sh' --out "$out/$key.tsv" > "$out/$key.log" 2>&1 || {
        if [[ ! -s "$out/$key.tsv" ]] || ! grep -q '0 timed out,' "$out/$key.log"; then
            cat "$out/$key.log"
            exit 1
        fi
    }
    grep -E "seeded,|no .*faults" "$out/$key.log" || cat "$out/$key.log"
done
