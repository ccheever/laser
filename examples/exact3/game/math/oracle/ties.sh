#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
for bit in false true; do
    echo "const GM_RIGHT_TIE: bool=$bit" > "$O/ties_$bit.lsrk"
    cat vendor/game-data/{text,digest,codec}.lsrk types.lsrk shader_fns.lsrk tests/ties.lsrk >> "$O/ties_$bit.lsrk"
done
cd "$O"
"$LASER" test ties_false.lsrk ties_true.lsrk --target=native64 --json | tee ties.log
