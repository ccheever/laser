#!/usr/bin/env bash
set -euo pipefail
: "${S:?prepare the runner with check.sh first}"
mkdir -p "$S/campaign"
gzip -dc oracle/vectors.gz | cmp - "$S/vectors"
while read -r file; do
    name=${file##*/}
    echo "Testing $file"
    kmutate "$file.lsrk" --root . --jobs "${MUTATION_JOBS:-1}" --timeout 45 \
        --run 'bash oracle/mutant.sh' --out "$S/campaign/$name.tsv" >"$S/campaign/$name.log" 2>&1 || test -s "$S/campaign/$name.tsv"
    tail -2 "$S/campaign/$name.log"
done < order
