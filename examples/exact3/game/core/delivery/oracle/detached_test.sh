#!/bin/bash
# Work inside the staged graph, or its isolated kmutate copy.
set -euo pipefail
cat detached.lsrk > trial.lsrk
# Reuse the actual method bodies with two exhausted slots and a stale
# private ticket. Force each failure without exhausting the host.
sed -n '/^owner GcDetached:/,$p' detached.lsrk |
    sed 's/owner GcDetached:/owner GcFailedMail:/; s/loans.push(loan)/(history!=11 and loans.push(loan))/; s/cuts.push(part)/(history!=12 and cuts.push(part))/; /var loan=loans.at(0)/a\
        if history==13: loan.active=false
' | sed $'s/^        if history/\t\tif history/' >> trial.lsrk
cat detached_cases.lsrk >> trial.lsrk
if [[ $1 == native ]]; then
    "$LASER" test trial.lsrk --target=native64
else
    awk '/^pub fn test_gc_/ {print "@export_abi"} {print}' trial.lsrk > exported.lsrk
    "$LASER" build exported.lsrk --lean --dev --target=wasm32 -o trial.wasm
    (ulimit -t 5; exec node fault.mjs)
fi
