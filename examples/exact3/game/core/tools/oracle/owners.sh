#!/usr/bin/env bash
set -euo pipefail
export TOOLS_CORE=$(cd .. && pwd -P)
for name in "$@"; do
    export SUBJECT="$name"
    result="mutation-$name.tsv"
    rm -f "$result"
    kmutate "$name.lsrk" --root . --jobs 2 --max "${MUTATION_LIMIT:-40}" --out "$result" \
      --fast 'python3 -B oracle/extended.py fast "$SUBJECT"' \
      --run 'python3 -B oracle/extended.py native "$SUBJECT"' || grep -q SURVIVED "$result"
    python3 -B oracle/extended.py seal "$name"
done
