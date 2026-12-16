#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
replay=$1
shift
export TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1
for file in "$@"; do
    kmutate "keys/$file.lsrk" --root . --max 40 --fast "python3 keys/oracle/mutate.py '$replay' $file.lsrk" --run "python3 keys/oracle/mutate.py '$replay'" --out "$replay/$file.tsv" --jobs 1 || failed=1
done
exit "${failed:-0}"
