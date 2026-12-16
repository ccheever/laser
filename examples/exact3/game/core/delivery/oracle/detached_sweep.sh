#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
mkdir -p "$1"
out=$(cd "$1" && pwd -P)
export TMPDIR="$out" PYTHONDONTWRITEBYTECODE=1
cd "$out"
python3 "$here/detached.py" "$out"
mkdir inputs
cp detached/{detached,mail,data_shape,mail_ops}.lsrk "$here"/{detached_cases.lsrk,detached_test.sh,fault.mjs} inputs/
cd inputs
kmutate detached.lsrk --root . --max 40 --jobs 2 --timeout 120 \
    --fast 'bash detached_test.sh wasm' --run 'bash detached_test.sh wasm && bash detached_test.sh native' \
    --out "$out/detached.tsv" > "$out/detached.log" 2>&1 || {
        grep -q ' seeded, ' "$out/detached.log" && test -s "$out/detached.tsv" || { tail "$out/detached.log"; exit 1; }
    }
grep ' seeded, ' "$out/detached.log"
grep -q ', 0 timed out,' "$out/detached.log"
