#!/usr/bin/env bash
# Read the exact answers and replay files from a successful comparison.
set -euo pipefail
group=$(cd "$(dirname "$0")/.." && pwd)
run=$(cd "$1" && pwd)
export group run TMPDIR="$run"
shift
cd "$group"
limit=${LIMIT:-3}
(( limit >= 1 && limit <= 40 )) || exit 2
cmp oracle/names.txt "$run/names.txt"
cmp oracle/hashes.txt "$run/hashes.txt"
fast='
  set -e
  src="$group/.."
  group=$PWD
  sed "1d" oracle/join.sh >local.sh
  . ./local.sh
  cp "$run/names.txt" "$run/queries.bin" .
  "$LASER" build lib.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_lifted --wasm-export laser_cs_hoisted --wasm-export laser_cs_in_query -o lib.wasm >/dev/null
  node oracle/wasm.js
'
full="$fast"'
  cat lib.lsrk "$run/vectors.lsrk" >cases.lsrk
  "$LASER" test cases.lsrk --pilot-fuel 200000000 --json >parity.json
'
for file in "$@"; do
  rc=0
  kmutate "$file" --max "$limit" --jobs 2 --timeout 300 --root . --out "$run/$file.tsv" \
    --fast "$fast" --run "$full" || rc=$?
  test -s "$run/$file.tsv" || exit 1
  if grep -q SURVIVED "$run/$file.tsv"; then pending=1
  elif (( rc != 0 )); then exit "$rc"
  fi
done
exit "${pending:-0}"
