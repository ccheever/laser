#!/usr/bin/env bash
# Run after check.sh. Work from the exact vectors that the full check compared.
set -euo pipefail
export group=$(cd "$(dirname "$0")/.." && pwd)
export run=$(cd "$1" && pwd)
export TMPDIR="$run"
shift
cd "$group"
for file in "$@"; do
  rc=0
  kmutate "$file" --max "${LIMIT:-6}" --timeout 300 --root . --out "$run/$file.tsv" --run '
    set -e
    src="$group/.."
    original=$group
    group=$PWD
    sed "1d" oracle/join.sh >local.sh
    . ./local.sh
    cp "$run/names.txt" "$run/queries.bin" .
    "$LASER" build lib.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_lifted --wasm-export laser_cs_hoisted --wasm-export laser_cs_in_query -o lib.wasm >/dev/null
    node oracle/wasm.js
  ' || rc=$?
  test -s "$run/$file.tsv" || exit "$rc"
  if grep -q SURVIVED "$run/$file.tsv"; then pending=1; fi
done
exit "${pending:-0}"
