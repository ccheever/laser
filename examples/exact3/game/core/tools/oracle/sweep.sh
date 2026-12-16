#!/usr/bin/env bash
set -euo pipefail
export TOOLS_CORE=$(cd .. && pwd -P)
for name in "$@"; do
    export SUBJECT="$name"
    rm -f "mutation-$name.tsv"
    kmutate "$name.lsrk" --root . --jobs 1 --max "${MUTATION_LIMIT:-40}" --out "mutation-$name.tsv" \
      --run 'python3 -B oracle/fixed.py mutation' || grep -q SURVIVED "mutation-$name.tsv"
    python3 -B oracle/fingerprint.py seal "$name"
done
